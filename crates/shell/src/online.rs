//! Network access belongs to explicitly approved manifests, never to a Rhai function.
use crate::app::{App, Tick};
use crate::jobs::{Link, Msg};
use crate::state::{Field, State, What};
use crate::views::topic;
use smooth_compose::Bitmap;
use smooth_core::config::Island;
use smooth_core::online::{Item, Reading, Spec};
use smooth_core::widgets::Script;
use smooth_platform::{image, util, web};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

static GENERATION: AtomicU64 = AtomicU64::new(0);
static SEARCH: AtomicU64 = AtomicU64::new(0);

fn permissions() -> std::path::PathBuf {
    util::data_dir().join("online-widgets.json")
}
type Permissions = HashMap<String, String>;

fn authorized(script: &Script, allowed: &Permissions) -> Option<Spec> {
    let id = allowed.get(&script.name)?;
    if !script.enabled || id.is_empty() || *id != util::sha256(script.code.as_bytes()) { return None; }
    Spec::parse(&script.code).ok().flatten()
}

/// Approval lives on this PC. Loading a settings backup must not silently authorize new hosts.
pub fn approve(script: &Script) -> Result<bool, String> {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let Some(spec) = Spec::parse(&script.code)? else { return Ok(true) };
    smooth_core::widgets::Runtime::default().run(script, Default::default())?;
    let hosts = spec.hosts().ok_or("Invalid HTTPS URL")?.join("\n");
    let question = if smooth_core::i18n::language_code() == "vi" {
        "Cho phép tiện ích tải dữ liệu, ảnh và gửi từ khóa tìm kiếm đến các tên miền sau?"
    } else {
        "Allow this widget to download data and images and send search terms to these hosts?"
    };
    let message = HSTRING::from(format!("{}\n\n{question}\n\n{hosts}", script.name));
    if unsafe { MessageBoxW(None, &message, &HSTRING::from("Smooth · HTTPS"), MB_OKCANCEL | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND) } != IDOK {
        return Ok(false);
    }
    let id = util::sha256(script.code.as_bytes());
    if id.is_empty() { return Err("Cannot verify widget".into()); }
    let mut allowed: Permissions = smooth_core::store::load(&permissions());
    allowed.insert(script.name.clone(), id);
    smooth_core::store::save(&permissions(), &allowed).map_err(|e| e.to_string())?;
    Ok(true)
}

pub struct Feed {
    pub name: String,
    pub spec: Spec,
    pub saved: Vec<Item>,
    pub data: Option<Reading>,
    pub failed: bool,
    pub busy: bool,
    pub paused: bool,
    pub logos: HashMap<String, Rc<Bitmap>>,
    previous: HashMap<String, Reading>,
    next: Instant,
}
impl Feed {
    fn new(s: &Script, spec: Spec) -> Self {
        Self { name: s.name.clone(), paused: !spec.allows(util::now()), spec, saved: s.saved.clone(), data: None, failed: false, busy: false, logos: HashMap::new(), previous: HashMap::new(), next: Instant::now() }
    }
    pub fn market(&self) -> Option<u32> {
        let item = self.saved.first()?;
        self.data.as_ref().and_then(|d| d.market).or(item.market)
            .or_else(|| (item.key == self.spec.initial.key).then_some(self.spec.initial.market).flatten())
    }
    pub fn local_time(&self) -> i64 {
        util::now() + i64::from(self.spec.offset) * 3600
    }
    fn reserve(&mut self, now: Instant) -> Option<Item> {
        if self.paused || self.busy || now < self.next { return None; }
        let item = self.saved.first()?.clone();
        self.busy = true;
        self.next = now + Duration::from_secs(self.spec.interval);
        Some(item)
    }
    fn finish(&mut self, now: Instant, data: Option<Reading>) {
        self.busy = false;
        self.failed = data.is_none() && !self.paused;
        if data.is_some() { self.data = data; }
        if self.failed {
            self.next = now + Duration::from_secs(self.spec.interval.max(30));
        } else if self.next < now {
            // Skip missed ticks instead of sending a burst after a slow response.
            let period = self.spec.interval;
            let missed = now.duration_since(self.next).as_secs() / period + 1;
            self.next += Duration::from_secs(missed * period);
        }
    }
    fn load_logos(&self, link: &Link, index: usize) {
        let missing = self.saved.iter().filter(|i| !self.logos.contains_key(&i.image)).cloned().collect();
        fetch_logos(link.clone(), index, self.spec.clone(), missing, None);
    }
    pub fn stale(&self) -> bool {
        !self.paused && (self.failed || self.data.as_ref().is_some_and(|r| util::now() - r.at > 900))
    }
    fn logo(&mut self, file: String, pixels: image::Pixels) {
        if self.logos.len() >= 32 {
            self.logos.retain(|k, _| self.saved.iter().any(|s| &s.image == k));
        }
        self.logos.insert(file, Bitmap::new(pixels.w, pixels.h, pixels.bgra));
    }
}

#[derive(Default)]
pub struct Book {
    pub feeds: Vec<Feed>,
    pub active: usize,
    pub results: Option<Result<Vec<Item>, ()>>,
}
impl Book {
    pub fn current(&self) -> Option<&Feed> {
        self.feeds.get(self.active)
    }
    pub fn find(&self, name: &str) -> Option<&Feed> {
        self.feeds.iter().find(|f| f.name == name)
    }
}

pub enum Event {
    Data(u64, usize, Option<Reading>),
    Results(u64, Option<Vec<Item>>),
    Logo(u64, usize, String, image::Pixels),
}

fn json(spec: &Spec, url: &str) -> Option<serde_json::Value> {
    let bytes = web::widget(spec, url, 256 * 1024).ok()?;
    let data: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    Some(data)
}
fn read(spec: &Spec, item: &Item) -> Option<Reading> {
    if !item.valid() { return None; }
    let mut docs = vec![];
    for url in &spec.sources {
        let doc = json(spec, &url.replace("{id}", &item.key.to_ascii_lowercase()));
        if docs.is_empty() && doc.is_none() { return None; }
        docs.push(doc.unwrap_or_default());
    }
    spec.reading(&docs)
}
fn logo(spec: &Spec, item: &Item) -> Option<image::Pixels> {
    let bytes = web::widget(spec, &spec.image_url(&item.image)?, 1024 * 1024).ok()?;
    image::decode(&bytes, 96).ok()
}
fn fetch_logos(link: Link, index: usize, spec: Spec, items: Vec<Item>, turn: Option<u64>) {
    if items.is_empty() || !spec.allows(util::now()) { return; }
    let gen = GENERATION.load(Relaxed);
    util::thread("widget images", move || {
        for item in items {
            if gen != GENERATION.load(Relaxed) || turn.is_some_and(|t| t != SEARCH.load(Relaxed)) { return; }
            if let Some(pixels) = logo(&spec, &item) {
                link.send(Msg::Online(Event::Logo(gen, index, item.image, pixels)));
            }
        }
    });
}

impl App {
    pub fn load_online(&mut self) {
        GENERATION.fetch_add(1, Relaxed);
        self.clear_lookup();
        self.cancel(Tick::Online);
        let old = std::mem::take(&mut self.st.online);
        if self.st.cfg.bar.zone(Island::Scripts).is_none() { return; }
        let scripts = self.st.cfg.bar.scripts.iter().filter(|s| s.enabled && s.online());
        let mut scripts = scripts.peekable();
        if scripts.peek().is_none() { return; }
        let approved: Permissions = smooth_core::store::load(&permissions());
        for s in scripts {
            let Some(spec) = authorized(s, &approved) else { continue };
            let mut f = Feed::new(s, spec);
            let index = self.st.online.feeds.len();
            if old.current().is_some_and(|prev| prev.name == s.name) { self.st.online.active = index; }
            if let Some(prev) = old.find(&s.name).filter(|p| p.spec.images == f.spec.images) {
                f.logos.clone_from(&prev.logos);
                if prev.spec == f.spec {
                    // Keep the last reading per saved symbol across a break without any requests.
                    f.previous.clone_from(&prev.previous);
                    if let (Some(item), Some(data)) = (prev.saved.first(), &prev.data) {
                        f.previous.insert(item.key.clone(), data.clone());
                    }
                    f.previous.retain(|key, _| f.saved.iter().any(|i| &i.key == key));
                    f.data = f.saved.first().and_then(|i| f.previous.remove(&i.key));
                    if prev.saved.first() == f.saved.first() && prev.paused == f.paused {
                        f.failed = prev.failed;
                        f.next = prev.next;
                    }
                }
            }
            if !f.paused { f.load_logos(&self.link, index); }
            self.st.online.feeds.push(f);
        }
        if !self.st.online.feeds.is_empty() { self.later(Tick::Online, 0); }
    }
    pub fn request_refresh(&mut self) {
        if let Some(f) = self.st.online.feeds.get_mut(self.st.online.active) {
            if f.paused || f.busy { return; }
            f.next = Instant::now();
            self.refresh_online();
        }
    }
    // The minute tick also runs on resume and keeps the closed period free of polling timers.
    pub fn check_online_hours(&mut self) {
        let utc = util::now();
        if self.st.online.feeds.iter().any(|f| f.paused == f.spec.allows(utc)) {
            self.refresh_online();
        }
    }
    pub fn refresh_online(&mut self) {
        let gen = GENERATION.load(Relaxed);
        let mut next: Option<Instant> = None;
        let utc = util::now();
        let mut clear = false;
        for (index, f) in self.st.online.feeds.iter_mut().enumerate() {
            let paused = !f.spec.allows(utc);
            if paused != f.paused {
                f.paused = paused;
                f.failed = false;
                if paused {
                    clear |= index == self.st.online.active;
                } else {
                    f.next = Instant::now();
                    f.load_logos(&self.link, index);
                }
            }
            let Some(item) = f.reserve(Instant::now()) else {
                if !f.paused && !f.busy && !f.saved.is_empty() { next = Some(next.map_or(f.next, |n| n.min(f.next))); }
                continue;
            };
            let (spec, link) = (f.spec.clone(), self.link.clone());
            util::thread("widget data", move || {
                if gen == GENERATION.load(Relaxed) {
                    link.send(Msg::Online(Event::Data(gen, index, read(&spec, &item))));
                }
            });
        }
        if clear {
            if self.st.field == Some(Field::Lookup) { self.set_field(None); }
            self.clear_lookup();
        }
        if let Some(t) = next { self.at(Tick::Online, t); }
        self.dirty |= topic::ONLINE;
    }
    pub fn clear_lookup(&mut self) {
        self.cancel(Tick::Lookup);
        SEARCH.fetch_add(1, Relaxed);
        self.st.online.results = None;
        self.st.drafts.remove(&Field::Lookup);
    }
    pub fn lookup_changed(&mut self) {
        SEARCH.fetch_add(1, Relaxed);
        self.st.online.results = None;
        self.later(Tick::Lookup, 400);
        self.dirty |= topic::ONLINE;
    }
    pub fn lookup(&mut self) {
        if self.panel() != Some(&What::Widget(Island::Scripts)) { return; }
        let query = self.st.draft(Field::Lookup).trim();
        if query.is_empty() { return; }
        let Some(f) = self.st.online.current() else { return };
        if f.paused { return; }
        let query = query.chars().take(80).collect::<String>();
        let (spec, link, turn) = (f.spec.clone(), self.link.clone(), SEARCH.load(Relaxed));
        util::thread("widget search", move || {
            if turn != SEARCH.load(Relaxed) { return; }
            let result = json(&spec, &spec.search_url(&query)).and_then(|doc| spec.items(&doc));
            link.send(Msg::Online(Event::Results(turn, result)));
        });
    }
    pub fn online_event(&mut self, e: Event) {
        let book = &mut self.st.online;
        let gen = GENERATION.load(Relaxed);
        match e {
            Event::Data(g, index, data) if g == gen => {
                let Some(f) = book.feeds.get_mut(index) else { return };
                f.finish(Instant::now(), data);
                if f.paused { return; }
                let next = f.next;
                self.at(Tick::Online, next);
            }
            Event::Results(turn, hits) if turn == SEARCH.load(Relaxed) => {
                if let (Some(f), Some(items)) = (book.current(), &hits) {
                    let missing = items.iter().filter(|i| !f.logos.contains_key(&i.image)).cloned().collect();
                    fetch_logos(self.link.clone(), book.active, f.spec.clone(), missing, Some(turn));
                }
                book.results = Some(hits.ok_or(()));
            }
            Event::Logo(g, index, file, pixels) if g == gen => {
                if let Some(f) = book.feeds.get_mut(index) { f.logo(file, pixels); }
            }
            _ => return,
        }
        self.dirty |= topic::ONLINE;
    }
    pub fn choose_online(&mut self, item: Item, remove: bool) {
        let Some(f) = self.st.online.current() else { return };
        let name = f.name.clone();
        let Some(mut script) = self.st.cfg.bar.scripts.iter().find(|s| s.name == name).cloned() else { return };
        if remove {
            script.saved.retain(|s| s.key != item.key);
        } else if !script.select(item) {
            self.say(&name, if smooth_core::i18n::language_code() == "vi" { "Tối đa 10 mục. Hãy xóa một mục trước." } else { "Remove one of the 10 items first." });
            return;
        }
        self.set_field(None);
        self.clear_lookup();
        self.set(move |c| {
            if let Some(old) = c.bar.scripts.iter_mut().find(|s| s.name == name) { *old = script; }
        });
        self.dirty |= topic::ONLINE | topic::EDIT;
    }
}

/// Only the explicit CLI preview with the online flag may contact the supplied manifest's hosts.
pub fn preview(st: &mut State, query: Option<&str>) -> Result<(), String> {
    for s in &st.cfg.bar.scripts {
        let Some(spec) = Spec::parse(&s.code)? else { continue };
        let mut f = Feed::new(s, spec);
        if f.paused {
            st.online.feeds.push(f);
            continue;
        }
        let item = f.saved.first().ok_or("No item")?;
        f.data = Some(read(&f.spec, item).ok_or("No reading")?);
        if let Some(q) = query {
            let hits = json(&f.spec, &f.spec.search_url(q)).and_then(|doc| f.spec.items(&doc)).ok_or("No search response")?;
            st.drafts.insert(Field::Lookup, smooth_core::edit::TextBox::new(q));
            st.online.results = Some(Ok(hits));
        }
        let items = st.online.results.as_ref().and_then(|r| r.as_ref().ok()).into_iter().flatten().chain(f.saved.iter()).cloned().collect::<Vec<_>>();
        for item in items {
            if let Some(p) = logo(&f.spec, &item) { f.logo(item.image, p); }
        }
        st.online.feeds.push(f);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::edit::TextBox;
    use crate::views;

    #[test]
    fn scheduled_requests_skip_busy_ticks_and_pause_at_close() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/online/CafeF.rhai");
        let script = Script::read(&path).unwrap();
        let spec = Spec::parse(&script.code).unwrap().unwrap();
        let mut f = Feed::new(&script, spec);
        let t = Instant::now();
        let sec = Duration::from_secs(1);
        let data = f.spec.reading(&[serde_json::json!({"Data":{"Gia":17.9,"GiaThamChieu":17.8,"ThoiGian":1798517614344i64}})]);
        assert!(data.is_some());
        f.paused = false;
        assert!(f.reserve(t).is_some());
        f.finish(t + Duration::from_millis(320), data.clone());
        assert!(f.reserve(t + Duration::from_millis(999)).is_none());
        assert!(f.reserve(t + sec).is_some());
        assert!(f.reserve(t + sec * 2).is_none());
        f.finish(t + Duration::from_millis(2250), data);
        assert_eq!(f.next, t + sec * 3);
        f.paused = true;
        assert!(f.reserve(t + sec * 3).is_none());
        assert!(f.data.is_some());
        f.paused = false;
        assert!(f.reserve(t + sec * 4).is_some());
        f.finish(t + sec * 4, None);
        assert!(f.reserve(t + sec * 5).is_none());
        assert!(f.reserve(t + sec * 34).is_some());
        // Invalid URLs would fail validation if they reached the HTTP client.
        let hour = (util::now().div_euclid(3600) + i64::from(f.spec.offset) + 12).rem_euclid(24) as u8;
        f.spec.calendar = None;
        f.spec.hours = Some([hour, hour + 1]);
        assert_eq!(web::widget(&f.spec, "", 1024).unwrap_err().code(), windows::Win32::Foundation::E_ACCESSDENIED);
    }

    #[test]
    fn online_requires_local_approval_and_tracks_one_selection() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/online/CafeF.rhai");
        let mut s = Script::read(&path).unwrap();
        let look = util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "vi", accent: None };
        let mut st = State::new(Default::default(), look);
        assert!(st.online.current().is_none());
        assert!(authorized(&s, &Permissions::default()).is_none());
        let allowed = Permissions::from([(s.name.clone(), util::sha256(s.code.as_bytes()))]);
        let spec = authorized(&s, &allowed).unwrap();
        s.enabled = false;
        assert!(authorized(&s, &allowed).is_none());
        s.enabled = true;
        let mut changed = s.clone();
        changed.code.push_str("\n// updated");
        assert!(authorized(&changed, &allowed).is_none());
        let mut f = Feed::new(&s, spec);
        f.data = f.spec.reading(&[serde_json::json!({"Data":{"Gia":17.9,"GiaThamChieu":17.8,"ThoiGian":1798517614344i64}})]);
        st.online.feeds.push(f);
        assert_eq!(st.widget_text(&s).unwrap(), "HPG  17.90  +0.56%");
        let panel = What::Widget(Island::Scripts);
        let list = views::key(&st, &panel);
        st.drafts.insert(Field::Lookup, TextBox::new("ba"));
        assert_eq!(views::change(&list, &views::key(&st, &panel)), views::Change::Content);
        assert_ne!(views::topics(&panel) & topic::ONLINE, 0);
    }
}
