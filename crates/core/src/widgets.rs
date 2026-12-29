//! Small text widgets. Scripts receive a fresh scope of numbers and flags, with no system bindings.
use crate::config::{Bar, Island, Zone};
use crate::online::{Item, Reading, Spec, LIMIT, PREFIX};
use rhai::{Dynamic, Engine, Scope, AST};
use serde::{Deserialize, Serialize};
use std::cell::{OnceCell, RefCell};
use std::io::Read;
use std::path::Path;

const MAX_BYTES: usize = 4096;
const MAX_WIDGETS: usize = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Script {
    pub name: String,
    pub code: String,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saved: Vec<Item>,
}

impl Script {
    pub fn read(path: &Path) -> Result<Self, String> {
        if !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("rhai")) {
            return Err("Expected a .rhai file".into());
        }
        let mut code = String::new();
        std::fs::File::open(path).and_then(|f| f.take(MAX_BYTES as u64 + 1).read_to_string(&mut code)).map_err(|e| e.to_string())?;
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
        let mut script = Self { name, code: code.trim_start_matches('\u{feff}').trim().into(), enabled: true, saved: vec![] };
        if !script.valid() || code.len() > MAX_BYTES {
            return Err("Use 1–4096 bytes of UTF-8 code and a name of 1–64 characters".into());
        }
        if let Some(spec) = Spec::parse(&script.code)? {
            script.saved.push(spec.initial);
        }
        Ok(script)
    }
    pub fn online(&self) -> bool {
        self.code.starts_with(PREFIX)
    }
    pub fn select(&mut self, item: Item) -> bool {
        if !item.valid() || (self.saved.len() >= LIMIT && !self.saved.iter().any(|x| x.key == item.key)) {
            return false;
        }
        self.saved.retain(|x| x.key != item.key);
        self.saved.insert(0, item);
        true
    }
    fn valid(&self) -> bool {
        !self.name.trim().is_empty() && self.name.chars().count() <= 64 && !self.name.contains(char::is_control) && !self.code.trim().is_empty() && self.code.len() <= MAX_BYTES
    }
}

impl Bar {
    pub fn add_script(&mut self, mut script: Script) -> Result<(), String> {
        if let Some(old) = self.scripts.iter_mut().find(|s| s.name.to_lowercase() == script.name.to_lowercase()) {
            if old.online() && script.online() && !old.saved.is_empty() {
                script.saved.clone_from(&old.saved);
            }
            *old = script;
        } else if self.scripts.len() < MAX_WIDGETS {
            self.scripts.push(script);
        } else {
            return Err("Maximum 6 widgets".into());
        }
        self.show_scripts();
        Ok(())
    }
    pub fn show_scripts(&mut self) {
        if self.zone(Island::Scripts).is_none() {
            self.put(Island::Scripts, Some(Zone::Right));
        }
    }
    pub(crate) fn repair_scripts(&mut self) {
        let mut names = std::collections::HashSet::new();
        self.scripts.retain(|s| names.len() < MAX_WIDGETS && s.valid() && names.insert(s.name.to_lowercase()));
        for s in &mut self.scripts {
            let mut keys = std::collections::HashSet::new();
            s.saved.retain(|i| keys.len() < LIMIT && i.valid() && keys.insert(i.key.clone()));
        }
        if !self.scripts.iter().any(|s| s.enabled) {
            self.put(Island::Scripts, None);
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Inputs {
    pub cpu: i64,
    pub ram: i64,
    pub battery: i64,
    pub charging: bool,
    pub down: i64,
    pub up: i64,
    pub hour: i64,
    pub minute: i64,
}
impl Inputs {
    fn scope(self) -> Scope<'static> {
        let mut scope = Scope::new();
        for (k, n) in [
            ("cpu", self.cpu), ("ram", self.ram), ("battery", self.battery), ("down", self.down),
            ("up", self.up), ("hour", self.hour), ("minute", self.minute),
        ] {
            scope.push_constant(k, n);
        }
        scope.push_constant("charging", self.charging);
        scope
    }
}

fn engine() -> Engine {
    let mut e = Engine::new_raw();
    e.set_max_operations(512)
        .set_max_variables(24)
        .set_max_expr_depths(16)
        .set_optimization_level(rhai::OptimizationLevel::None)
        .set_max_string_size(256)
        .set_allow_looping(false)
        .set_strict_variables(true)
        .disable_symbol("eval")
        .disable_symbol("print")
        .disable_symbol("debug")
        .register_fn("str", |n: i64| n.to_string())
        .register_fn("pad", |n: i64| format!("{n:02}"));
    e
}

type Output = Result<String, String>;
fn evaluate(engine: &Engine, ast: &AST, mut scope: Scope<'static>) -> Output {
    let v = engine.eval_ast_with_scope::<Dynamic>(&mut scope, ast).map_err(|e| e.to_string())?;
    let text = if v.is_int() { v.to_string() } else { v.into_string().map_err(|_| "Return text or an integer".to_owned())? };
    if text.trim().is_empty() || text.chars().count() > 48 || text.contains(char::is_control) {
        return Err("Return a single line of 1–48 characters".into());
    }
    Ok(text.trim().into())
}

struct Cached {
    code: String,
    ast: Result<AST, String>,
    last: Option<(Inputs, Output)>,
}

/// Measurement and painting share results. Only recompile a widget when its code changes.
#[derive(Default)]
pub struct Runtime {
    engine: OnceCell<Engine>,
    cache: RefCell<Vec<Cached>>,
}
impl Runtime {
    pub fn run(&self, script: &Script, inputs: Inputs) -> Output {
        self.with_reading(script, inputs, None)
    }
    pub fn with_reading(&self, script: &Script, inputs: Inputs, reading: Option<&Reading>) -> Output {
        if !script.valid() {
            return Err("Invalid widget".into());
        }
        let engine = self.engine.get_or_init(engine);
        let scope = || {
            let mut s = inputs.scope();
            if script.online() {
                s.push_constant("symbol", script.saved.first().map_or_else(|| script.name.clone(), |i| i.key.clone()));
                s.push_constant("value", reading.map_or_else(|| "…".to_owned(), |r| r.value.clone()));
                s.push_constant("change", reading.map_or_else(String::new, |r| r.change.clone()));
                s.push_constant("percent", reading.map_or_else(String::new, |r| r.percent.clone()));
            }
            s
        };
        let mut cache = self.cache.borrow_mut();
        let index = cache.iter().position(|c| c.code == script.code).unwrap_or_else(|| {
            if cache.len() >= MAX_WIDGETS + 1 {
                cache.remove(0);
            }
            let ast = engine.compile_with_scope(&scope(), &script.code).map_err(|e| e.to_string());
            cache.push(Cached { code: script.code.clone(), ast, last: None });
            cache.len() - 1
        });
        let entry = &mut cache[index];
        if script.online() {
            return evaluate(engine, entry.ast.as_ref().map_err(Clone::clone)?, scope());
        }
        if let Some((prev, result)) = &entry.last {
            if *prev == inputs {
                return result.clone();
            }
        }
        let output = evaluate(engine, entry.ast.as_ref().map_err(Clone::clone)?, scope());
        entry.last = Some((inputs, output.clone()));
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    fn script(code: &str) -> Script {
        Script { name: "Load".into(), code: code.into(), enabled: true, saved: vec![] }
    }
    #[test]
    fn online_file_is_optional_and_saves_selections() {
        let mut c = Config::default();
        assert!(c.bar.scripts.is_empty());
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/online/CafeF.rhai");
        let mut s = Script::read(&file).unwrap();
        let rt = Runtime::default();
        assert_eq!(rt.run(&s, Inputs::default()).unwrap(), "HPG  …");
        assert!(s.select(Item { key: "SBA".into(), title: "Sông Ba".into(), image: "SBA.png".into(), market: None }));
        assert_eq!(rt.run(&s, Inputs::default()).unwrap(), "SBA  …");
        c.bar.add_script(s).unwrap();
        c.bar.add_script(Script::read(&file).unwrap()).unwrap();
        assert_eq!(c.bar.scripts[0].saved.len(), 2);
        assert_eq!(Config::parse(&c.text().unwrap()), c);
    }
    #[test]
    fn bundled_files_run() {
        let rt = Runtime::default();
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/widgets");
        for (file, text) in [("CPU-RAM.rhai", "CPU 0%  ·  RAM 0%"), ("Clock.rhai", "00:00"), ("Battery.rhai", "Pin 0%"), ("Network.rhai", "↓ 0  ↑ 0 KiB/s")] {
            let script = Script::read(&examples.join(file)).unwrap();
            assert_eq!(rt.run(&script, Inputs::default()).unwrap(), text);
        }
    }
    #[test]
    fn values_change_between_paints() {
        let rt = Runtime::default();
        let s = script(r#"let load = cpu + 1; if load > 80 { "Busy" } else { "CPU " + str(cpu) + "%" }"#);
        assert_eq!(rt.run(&s, Inputs::default()).unwrap(), "CPU 0%");
        assert_eq!(rt.run(&s, Inputs { cpu: 99, ..Default::default() }).unwrap(), "Busy");
    }
    #[test]
    fn invalid_scripts_cannot_break_the_next_one() {
        let rt = Runtime::default();
        for bad in ["while true {}", "eval(\"1\")", "read_file(\"x\")", "1 / 0", "cpu =", "unknown", "\"\"", &format!("\"{}\"", "x".repeat(49))] {
            assert!(rt.run(&script(bad), Inputs::default()).is_err(), "{bad}");
        }
        assert_eq!(rt.run(&script("42"), Inputs::default()).unwrap(), "42");
    }
    #[test]
    fn import_update_round_trip_and_removal() {
        let mut c = Config::default();
        c.bar.add_script(script("1")).unwrap();
        c.bar.add_script(script("2")).unwrap();
        assert_eq!(c.bar.scripts, [script("2")]);
        assert_eq!(c.bar.zone(Island::Scripts), Some(Zone::Right));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.scripts.clear();
        c.repair();
        assert_eq!(c.bar.zone(Island::Scripts), None);
    }
}
