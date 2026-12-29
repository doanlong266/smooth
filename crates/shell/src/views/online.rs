//! One selected item per online widget, with its saved list and remote search.
use crate::online::Feed;
use crate::state::{Act, Field, Page, State, What};
use crate::ui::{g, Ui};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::date::Date;
use smooth_core::i18n::{language_code, tr};
use smooth_core::online::{Item, Phase, Tone, LIMIT};
use smooth_core::Rect;

const ROW: f32 = 54.0;

fn label(vi: &'static str, en: &'static str) -> &'static str {
    if language_code() == "vi" { vi } else { en }
}

fn tone_ink(tone: Tone, c: &Palette) -> Color {
    match tone {
        Tone::Ceiling => rgb(if c.dark { 0xff88fb } else { 0xab009e }),
        Tone::Floor => rgb(if c.dark { 0x64ccff } else { 0x006bb5 }),
        Tone::Reference => c.warn,
        Tone::Up => c.good,
        Tone::Down => c.bad,
        Tone::Plain => c.text,
    }
}

pub fn ink(f: &Feed, c: &Palette) -> Color {
    f.data.as_ref().map_or(if f.failed { c.warn } else { c.text }, |d| tone_ink(d.tone, c))
}

fn period(start: u16, end: u16) -> String {
    format!("{:02}:{:02}–{:02}:{:02}", start / 100, start % 100, end / 100, end % 100)
}

fn phase_label(p: Phase<'_>) -> &str {
    match p {
        Phase::Open(name, ..) => name,
        Phase::Break(..) => label("Nghỉ trưa", "Lunch break"),
        Phase::Before => label("Chưa mở cửa", "Before open"),
        Phase::Closed => label("Đã đóng cửa", "Closed"),
        Phase::Weekend => label("Nghỉ cuối tuần", "Weekend"),
        Phase::Holiday => label("Nghỉ lễ", "Holiday"),
    }
}

pub fn badge(f: &Feed) -> Option<&str> {
    let phase = f.spec.calendar.as_ref()?.phase(f.local_time(), f.market());
    let name = phase_label(phase);
    if matches!(phase, Phase::Open(..)) && !name.bytes().all(|b| b.is_ascii_uppercase()) { return None; }
    Some(name)
}

fn session(f: &Feed) -> Option<String> {
    let cal = f.spec.calendar.as_ref()?;
    let market = f.market();
    let phase = cal.phase(f.local_time(), market);
    let venue = cal.venue(market).map_or(String::new(), |v| format!("{v} · "));
    let mut text = format!("{venue}{}", phase_label(phase));
    if let Phase::Open(_, a, b) | Phase::Break(a, b) = phase {
        text.push_str(&format!(" · {}", period(a, b)));
    }
    Some(text)
}

fn resume(f: &Feed) -> String {
    let Some(cal) = &f.spec.calendar else {
        return label("Ngoài giờ cập nhật · Đã dừng kết nối", "Outside update hours · Requests paused").into();
    };
    let now = f.local_time();
    let next = cal.next_open(now);
    let date = Date::of(next);
    let day = if date == Date::of(now) { String::new() } else { format!(" · {:02}/{:02}/{}", date.d, date.m, date.y) };
    format!("{} {:02}:{:02}{day}  (UTC{:+})", label("Cập nhật lại lúc", "Resumes at"), next / 3600 % 24, next / 60 % 60, f.spec.offset)
}

pub fn notice(f: &Feed) -> Option<String> {
    if f.paused {
        Some(session(f).map_or_else(|| resume(f), |phase| format!("{phase} · {}", resume(f))))
    } else if f.failed {
        Some(label("Không tải được dữ liệu mới", "Could not refresh data").into())
    } else if f.stale() {
        Some(label("Dữ liệu cũ hơn 15 phút", "Data is over 15 minutes old").into())
    } else {
        session(f)
    }
}

pub fn logo(ui: &Ui, f: &Feed, item: &Item, r: Rect) {
    if let Some(b) = f.logos.get(&item.image) {
        ui.p.fill(r, r.w * 0.26, Color::WHITE);
        ui.p.image_fit(b, r.inset(r.w * 0.09, r.w * 0.09), 1.0);
    } else {
        ui.p.fill(r, r.w * 0.26, ui.c.track);
        ui.center(&item.key[..1], r, r.w * 0.48, 600, ui.c.text);
    }
}

fn rows<'a>(st: &'a State, f: &'a Feed) -> (&'a [Item], Option<&'static str>) {
    if st.draft(Field::Lookup).trim().is_empty() {
        return (&f.saved, f.saved.is_empty().then(|| label("Tìm và chọn một mục để theo dõi", "Search for an item to follow")));
    }
    match &st.online.results {
        None => (&[], Some(label("Đang tìm…", "Searching…"))),
        Some(Err(_)) => (&[], Some(label("Không tải được kết quả. Hãy thử lại.", "Search failed. Please try again."))),
        Some(Ok(v)) => (v, v.is_empty().then(|| tr("Nothing found"))),
    }
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut header = a.cut_top(32.0);
    ui.icon_button(header.cut_right(32.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Islands)));
    let Some(f) = st.online.current() else {
        ui.text(tr("Add from file…"), header, 15.0, 600, c.text);
        return;
    };
    if !f.saved.is_empty() && !f.paused {
        ui.icon_button(header.cut_right(32.0), g::REFRESH, tr("Refresh"), Act::RefreshOnline);
    }
    if st.online.feeds.len() > 1 {
        ui.icon_button(header.cut_right(32.0), g::RIGHT, tr("Next"), Act::NextOnline);
    }
    if let Some(text) = session(f) {
        let width = (ui.p.measure(&text, 12.0, 600) + 8.0).min(header.w - 84.0);
        ui.right(&text, header.cut_right(width), 12.0, 600, if f.paused { c.warn } else { c.good });
    } else if let Some([start, end]) = f.spec.hours {
        let hours = format!("{start:02}:00–{end:02}:00  ·  UTC{:+}", f.spec.offset);
        ui.right(&hours, header.cut_right(160.0), 12.0, 400, c.dim);
    }
    ui.text(&f.spec.title, header, 18.0, 600, c.text);
    a.cut_top(10.0);
    let search = !st.draft(Field::Lookup).trim().is_empty();
    if let Some(item) = f.saved.first().filter(|_| a.h >= 250.0) {
        let data = f.data.as_ref();
        let color = ink(f, &c);
        let mut r = a.cut_top(54.0);
        logo(ui, f, item, r.cut_left(48.0).center(46.0, 46.0));
        r.cut_left(10.0);
        let mut price = r.cut_right(143.0);
        ui.text(&item.key, r.cut_top(30.0), 22.0, 600, c.text);
        ui.text(&item.title, r, 12.0, 400, c.dim);
        ui.right(data.map_or("—", |d| &d.value), price.cut_top(30.0), 23.0, 600, color);
        if let Some(d) = data {
            ui.right(&format!("{}  ({})", d.change, d.percent), price, 13.0, 600, color);
        }
        a.cut_top(5.0);
        let mut line = a.cut_top(24.0);
        ui.right(&f.spec.unit, line.cut_right(104.0), 11.5, 400, c.dim);
        let status = if f.paused && data.is_some() {
            label("Giá gần nhất", "Last quote")
        } else if f.paused {
            label("Tạm dừng", "Paused")
        } else if f.failed {
            label("Lỗi kết nối", "Offline")
        } else if f.stale() {
            label("Dữ liệu cũ", "Delayed")
        } else if f.busy && data.is_none() {
            tr("Refreshing…")
        } else { "" };
        let mut time = status.to_owned();
        if let Some(d) = data {
            let t = d.at + i64::from(f.spec.offset) * 3600;
            let date = Date::of(t);
            if !time.is_empty() { time.push_str("  ·  "); }
            time.push_str(&format!("{:02}:{:02}:{:02}  ·  {:02}/{:02}/{}", t / 3600 % 24, t / 60 % 60, t % 60, date.d, date.m, date.y));
        }
        ui.text(&time, line, 11.5, 400, if f.stale() { c.warn } else { c.dim });
        a.cut_top(10.0);
        let h = f.spec.fields.len().div_ceil(3) as f32 * 48.0 + 16.0;
        if let Some(cal) = f.spec.calendar.as_ref().filter(|_| f.paused && data.is_none() && a.h >= 310.0) {
            let sessions = cal.sessions(f.market());
            let mut schedule = a.cut_top(40.0 + sessions.len().min(6) as f32 * 22.0);
            ui.card(schedule);
            schedule = schedule.inset(15.0, 8.0);
            let mut line = schedule.cut_top(24.0);
            ui.right(&format!("UTC{:+}", f.spec.offset), line.cut_right(70.0), 11.5, 400, c.dim);
            ui.text(label("Giờ giao dịch", "Trading hours"), line, 13.0, 600, c.text);
            for (name, start, end) in sessions.into_iter().take(6) {
                let mut row = schedule.cut_top(22.0);
                ui.text(&period(start, end), row.cut_left(128.0), 12.5, 600, c.text);
                ui.text(name, row, 12.5, 400, c.dim);
            }
            a.cut_top(14.0);
        } else if !search && !f.spec.fields.is_empty() && a.h >= h + 150.0 {
            let card = a.cut_top(h);
            ui.card(card);
            let mut grid = card.inset(15.0, 8.0);
            for (row, group) in f.spec.fields.chunks(3).enumerate() {
                let cells = grid.cut_top(48.0).columns(3, 10.0);
                for (i, (mut cell, (name, _, _))) in cells.into_iter().zip(group).enumerate() {
                    let (value, tone) = data.and_then(|d| d.fields.get(3 * row + i)).map_or(("—", Tone::Plain), |(s, t)| (s.as_str(), *t));
                    cell.cut_top(4.0);
                    ui.text(name, cell.cut_top(17.0), 11.5, 400, c.dim);
                    ui.text(value, cell, 14.0, 600, tone_ink(tone, &c));
                }
            }
            a.cut_top(14.0);
        }
    }
    let mut field = a.cut_top(40.0);
    if f.paused {
        ui.p.fill(field, 14.0, c.well);
        ui.center(&resume(f), field, 13.0, 600, c.text);
    } else {
        if !st.draft(Field::Lookup).is_empty() {
            ui.icon_button(field.cut_right(38.0), g::CLOSE, tr("Close"), Act::ClearLookup);
        }
        ui.field(field, Field::Lookup, &f.spec.hint, Some(g::SEARCH), 13.5);
    }
    a.cut_top(6.0);
    let mut title = a.cut_top(32.0);
    let (items, message) = rows(st, f);
    let count = if search { items.len().to_string() } else { format!("{} / {LIMIT}", items.len()) };
    ui.right(&count, title.cut_right(72.0), 12.0, 400, c.dim);
    ui.text(if search { label("Kết quả", "Results") } else { label("Đang theo dõi", "Following") }, title, 13.0, 600, c.text);
    if let Some(message) = message {
        ui.center(message, a.cut_top(54.0), 13.0, 400, c.dim);
    } else {
        ui.out.body = Some((a, items.len() as f32 * ROW));
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(f) = st.online.current() else { return };
    let mut a = ui.p.area();
    let search = !st.draft(Field::Lookup).trim().is_empty();
    for item in rows(st, f).0 {
        let mut row = a.cut_top(ROW).inset(0.0, 2.0);
        let selected = f.saved.first().is_some_and(|i| i.key == item.key);
        if selected { ui.p.fill(row, 12.0, c.track); }
        let end = row.cut_right(38.0).center(32.0, 32.0);
        if search {
            let saved = f.saved.iter().any(|i| i.key == item.key);
            ui.p.icon(if saved { g::CHECK } else { g::ADD }, end, 14.0, c.accent);
            row.w += 38.0;
        } else {
            ui.icon_button(end, g::CLOSE, tr("Remove"), Act::OnlineItem(item.clone(), true));
        }
        ui.spot(row, &format!("{} · {}", item.key, item.title), 12.0, Act::OnlineItem(item.clone(), false));
        if search { row.cut_right(38.0); }
        row.cut_left(10.0);
        logo(ui, f, item, row.cut_left(32.0).center(32.0, 32.0));
        row.cut_left(12.0);
        ui.text(&item.key, row.cut_left(62.0), 14.0, 600, c.text);
        ui.text(&item.title, row, 12.5, 400, c.dim);
    }
}
