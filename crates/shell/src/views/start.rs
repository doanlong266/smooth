//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::apps::UserFolder;

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
const FOLDER_ROW: f32 = 54.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> &[String] {
    st.cfg.bar.start_pins.as_deref().unwrap_or_else(|| st.pins())
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if st.folder.is_some() {
        return (640.0f32.min(ctx.w - 24.0), 640.0f32.min(ctx.h - 24.0));
    }
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let pins = pinned(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    // Pins, folders, recent files and the beginning of all apps.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = above_apps(st, pins) + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if let Some(folder) = &st.folder {
        return browser(ui, a, folder);
    }
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let pins = pinned(st).len().div_ceil(COLS).max(1) as f32;
    let list = above_apps(st, pins) + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = Some(st.cfg.general.name.trim()).filter(|n| !n.is_empty()).unwrap_or(&st.user);
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn above_apps(st: &State, pin_rows: f32) -> f32 {
    let rows = recent(st).div_ceil(2);
    30.0 + pin_rows * TILE + FOLDER_ROW + if rows > 0 { 34.0 + rows as f32 * 48.0 } else { 0.0 }
}

fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str, name: &str) {
    let q = r.inset(4.0, 3.0);
    ui.spot(q, name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    ui.picture(&IconRef::App(id.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if let Some(folder) = &st.folder {
        return files(ui, a, folder);
    }
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, id, &st.app_name(id));
        }
    }
    let folders = [(UserFolder::Desktop, g::SCREEN, tr("Desktop")), (UserFolder::Downloads, g::DOWNLOAD, tr("Downloads"))];
    for ((folder, glyph, label), mut r) in folders.into_iter().zip(a.cut_top(FOLDER_ROW).inset(2.0, 6.0).columns(2, 10.0)) {
        ui.p.fill(r, 13.0, c.card);
        ui.spot(r, label, 13.0, Act::OpenFolder(folder)).detail = tr("Open folder").into();
        r = r.inset(14.0, 0.0);
        ui.p.icon(glyph, r.cut_left(20.0), 17.0, c.text);
        r.cut_left(10.0);
        ui.p.icon(g::RIGHT, r.cut_right(14.0), 11.0, c.dim);
        ui.text(label, r, 13.0, 600, c.text);
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, &app.id, &app.name);
        }
    }
}

fn browser(ui: &mut Ui, mut a: Rect, folder: &crate::browse::Folder) {
    let c = ui.c;
    let mut header = a.cut_top(40.0);
    ui.icon_button(header.cut_left(40.0), g::BACK, tr("Back"), Act::FolderBack).tip = Some(format!("{} (Esc)", tr("Back")));
    ui.icon_button(header.cut_right(40.0), g::REFRESH, tr("Refresh"), Act::RefreshFolder).tip = Some(format!("{} (F5)", tr("Refresh")));
    let (label, glyph) = match folder.root {
        UserFolder::Desktop => (tr("Desktop"), g::SCREEN),
        UserFolder::Downloads => (tr("Downloads"), g::DOWNLOAD),
    };
    header.cut_left(8.0);
    ui.p.icon(glyph, header.cut_left(24.0), 18.0, c.accent);
    header.cut_left(8.0);
    let title = header.cut_left(ui.p.measure(label, 17.0, 600) + 6.0);
    ui.text(label, title, 17.0, 600, c.text);
    if let Some(path) = folder.trail.last() {
        ui.spot(title, label, 8.0, Act::OpenFolder(folder.root)).tip = Some(label.into());
        ui.p.icon(g::RIGHT, header.cut_left(24.0), 12.0, c.dim);
        let name = std::path::Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or(path);
        ui.text(name, header, 16.0, 600, c.text);
    }
    a.cut_top(12.0);
    ui.field(a.cut_top(44.0), Field::Folder, tr("Search"), Some(g::SEARCH), 14.0);
    a.cut_top(6.0);
    match &folder.entries {
        None => return ui.empty(a, g::REFRESH, tr("Refreshing…"), ""),
        Some(Err(error)) => return ui.empty(a, g::FOLDER, tr("That did not work"), &error.to_string()),
        Some(Ok(items)) if items.is_empty() => return ui.empty(a, g::FOLDER, tr("Nothing here yet"), ""),
        _ if folder.count() == 0 => return ui.empty(a, g::SEARCH, tr("Nothing found"), ui.st.draft(Field::Folder)),
        _ => {}
    }
    let mut line = a.cut_top(40.0).inset(8.0, 0.0);
    if folder.pages() > 1 {
        let next = line.cut_right(34.0).center(32.0, 32.0);
        if folder.page + 1 < folder.pages() {
            ui.icon_button(next, g::RIGHT, tr("Next"), Act::FolderPage(folder.page + 1));
        }
        ui.center(&format!("{} / {}", folder.page + 1, folder.pages()), line.cut_right(88.0), 12.0, 600, c.dim);
        let prev = line.cut_right(34.0).center(32.0, 32.0);
        if folder.page > 0 {
            ui.icon_button(prev, g::LEFT, tr("Previous"), Act::FolderPage(folder.page - 1));
        }
    }
    ui.text(&format!("{}  ·  {}", tr("All"), folder.count()), line, 13.0, 600, c.dim);
    ui.out.body = Some((a, folder.rows().count() as f32 * ROW));
}

fn files(ui: &mut Ui, mut a: Rect, folder: &crate::browse::Folder) {
    let c = ui.c;
    for item in folder.rows() {
        let row = a.cut_top(ROW).inset(2.0, 2.0);
        let spot = ui.spot(row, &item.name, 12.0, item.action());
        spot.tip = Some(item.path.clone());
        spot.detail = if item.directory { tr("Folder") } else { tr("File") }.into();
        let mut line = row.inset(14.0, 0.0);
        let icon = line.cut_left(28.0).center(26.0, 26.0);
        line.cut_left(12.0);
        if item.directory {
            ui.p.fill(row, 12.0, c.card);
            ui.p.icon(g::FOLDER, icon, 21.0, c.warn);
            ui.p.icon(g::RIGHT, line.cut_right(16.0), 12.0, c.dim);
        } else {
            spot.alt = Act::Open(What::Menu(Menu::File(item.path.clone())));
            if ui.p.sees(icon) {
                if let Some(bitmap) = ui.st.icon(&item.path) {
                    ui.p.image_fit(&bitmap, icon, 1.0);
                } else {
                    ui.p.icon(g::FILE, icon, 20.0, c.dim);
                }
            }
            let size = if item.size < 1024 { format!("{} B", item.size) } else { bytes(item.size) };
            ui.right(&size, line.cut_right(90.0), 12.0, 400, c.dim);
        }
        line.cut_right(8.0);
        ui.text(&item.name, line, 13.5, if item.directory { 600 } else { 400 }, c.text);
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};

    #[test]
    fn folders_follow_pins_even_when_recent_files_are_hidden() {
        let easel = Easel::new();
        let mut st = state();
        st.cfg.search.all_apps = false;
        st.recent = vec![("Example".into(), "example.txt".into())];
        for (pins, recent, height) in [(0, false, 1080.0), (8, true, 1080.0), (24, true, 600.0)] {
            st.cfg.bar.start_pins = Some((0..pins).map(|i| format!("app{i}")).collect());
            st.cfg.search.recent = recent;
            let ctx = screen(height);
            let panel = size(&st, ctx);
            assert!(panel.1 <= height - 24.0);
            let (view, h) = easel.draw(&st, ctx, panel, draw).body.unwrap();
            let out = easel.draw(&st, ctx, (view.w, h), body);
            let shortcuts: Vec<_> = out.spots.iter().filter_map(|s| match s.act {
                Act::OpenFolder(folder) => Some((folder, s.r)),
                _ => None,
            }).collect();
            let [(UserFolder::Desktop, left), (UserFolder::Downloads, right)] = shortcuts.as_slice() else { panic!("missing folder buttons") };
            assert_eq!(left.y, right.y);
            assert!(left.right() < right.x && right.right() <= view.w);
            assert!(out.spots.iter().filter(|s| matches!(s.act, Act::Launch(_))).all(|s| s.r.bottom() < left.y));
            let file = out.spots.iter().find(|s| matches!(s.act, Act::Url(_)));
            assert_eq!(file.is_some(), recent);
            assert!(file.is_none_or(|s| s.r.y > left.bottom() && s.r.bottom() <= h));
            assert!(left.bottom() <= h);
        }
    }

    #[test]
    fn browsing_replaces_pins_with_local_files_and_keeps_back_available() {
        use crate::browse::{Entry, Folder};
        let easel = Easel::new();
        let mut st = state();
        let ctx = screen(600.0);
        for root in [UserFolder::Desktop, UserFolder::Downloads] {
            st.folder = Some(Folder::new(root));
            let panel = size(&st, ctx);
            assert!(panel.1 <= ctx.h - 24.0);
            for result in [None, Some(Ok(vec![])), Some(Err(std::io::ErrorKind::PermissionDenied.into()))] {
                st.folder.as_mut().unwrap().entries = result;
                let out = easel.draw(&st, ctx, panel, draw);
                assert!(out.body.is_none());
                assert!(out.spots.iter().any(|s| matches!(s.act, Act::FolderBack)));
                assert!(out.spots.iter().any(|s| matches!(s.act, Act::RefreshFolder)));
            }
            let folder = st.folder.as_mut().unwrap();
            folder.trail.push(r"C:\Sample".into());
            folder.loaded(Ok(["Music", "hello.txt"].into_iter().map(|name| Entry {
                name: name.into(), path: format!(r"C:\Sample\{name}"), directory: name == "Music", size: 168, modified: 0,
            }).collect()), "");
            let chrome = easel.draw(&st, ctx, panel, draw);
            assert!(chrome.spots.iter().any(|s| matches!(s.act, Act::OpenFolder(r) if r == root)));
            let (viewport, h) = chrome.body.unwrap();
            let out = easel.draw(&st, ctx, (viewport.w, h), body);
            assert_eq!(out.spots.len(), 2);
            assert!(matches!(&out.spots[0].act, Act::EnterFolder(p) if p.ends_with("Music")));
            assert!(matches!(&out.spots[1].act, Act::Url(p) if p.ends_with("hello.txt")));
        }
    }

    #[test]
    fn folder_targets_are_windows_locations() {
        for (folder, fallback) in [(UserFolder::Desktop, "shell:Desktop"), (UserFolder::Downloads, "shell:Downloads")] {
            let path = folder.target();
            assert!(path == fallback || std::path::Path::new(&path).is_absolute());
        }
    }
}
