//! Optional, declarative HTTPS feeds for text widgets. No requests are made by the script engine.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::date::{Date, DAY};

pub const PREFIX: &str = "/*smooth-online";
pub const LIMIT: usize = 10;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Item {
    pub key: String,
    pub title: String,
    #[serde(default)]
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<u32>,
}
impl Item {
    pub fn valid(&self) -> bool {
        (1..=16).contains(&self.key.len()) && self.key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            && !self.title.trim().is_empty() && self.title.len() <= 512 && !self.title.contains(char::is_control)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub title: String,
    pub hint: String,
    pub interval: u64,
    /// Daily request window in the feed's UTC offset. The end hour is exclusive.
    pub hours: Option<[u8; 2]>,
    pub calendar: Option<Calendar>,
    pub initial: Item,
    pub search: String,
    pub results: String,
    pub key: String,
    pub name: String,
    pub image: String,
    pub images: String,
    pub sources: Vec<String>,
    pub value: String,
    pub base: String,
    pub timestamp: String,
    pub offset: i32,
    pub unit: String,
    #[serde(default)]
    pub price_fields: Vec<PriceField>,
    pub fields: Vec<(String, String, usize)>,
}

/// Local weekday sessions shared by all venues in a feed. Column zero is the fallback.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    search_market: String,
    quote_market: String,
    markets: Vec<(u32, String)>,
    periods: Vec<(u16, u16, Vec<String>)>,
    holidays: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase<'a> {
    Open(&'a str, u16, u16),
    Break(u16, u16),
    Before,
    Closed,
    Weekend,
    Holiday,
}

impl Calendar {
    fn valid(&self) -> bool {
        let valid_time = |t: u16| t < 2400 && t % 100 < 60;
        let label = |s: &str| !s.trim().is_empty() && s.len() <= 48 && !s.contains(char::is_control);
        !self.periods.is_empty()
            && self.periods.windows(2).all(|p| p[0].1 <= p[1].0)
            && self.periods.iter().all(|(a, b, names)| {
                a < b && valid_time(*a) && valid_time(*b) && names.len() == self.markets.len() + 1 && names.iter().all(|n| label(n))
            })
            && self.markets.iter().enumerate().all(|(i, (id, name))| label(name) && !self.markets[..i].iter().any(|m| m.0 == *id))
            && self.holidays.iter().all(|s| Date::parse(s).is_some_and(|d| d.key() == *s))
    }
    fn column(&self, market: Option<u32>) -> usize {
        self.markets.iter().position(|m| Some(m.0) == market).map_or(0, |n| n + 1)
    }
    pub fn venue(&self, market: Option<u32>) -> Option<&str> {
        self.markets.iter().find(|m| Some(m.0) == market).map(|m| m.1.as_str())
    }
    fn holiday(&self, date: Date) -> bool {
        self.holidays.contains(&date.key())
    }
    pub fn phase(&self, local: i64, market: Option<u32>) -> Phase<'_> {
        let date = Date::of(local);
        if date.weekday() >= 5 { return Phase::Weekend; }
        if self.holiday(date) { return Phase::Holiday; }
        let minutes = (local.rem_euclid(DAY) / 60) as u16;
        let time = minutes / 60 * 100 + minutes % 60;
        let col = self.column(market);
        let mut previous = None;
        for (i, (start, end, names)) in self.periods.iter().enumerate() {
            if time < *start { return previous.map_or(Phase::Before, |t| Phase::Break(t, *start)); }
            if time < *end {
                // A continuous session need not split when another venue changes phase.
                let mut first = *start;
                let mut last = *end;
                for (a, b, n) in self.periods[..i].iter().rev() {
                    if *b != first || n[col] != names[col] { break; }
                    first = *a;
                }
                for (a, b, n) in &self.periods[i+1..] {
                    if *a != last || n[col] != names[col] { break; }
                    last = *b;
                }
                return Phase::Open(&names[col], first, last);
            }
            previous = Some(*end);
        }
        Phase::Closed
    }
    pub fn sessions(&self, market: Option<u32>) -> Vec<(&str, u16, u16)> {
        let col = self.column(market);
        let mut rows: Vec<(&str, u16, u16)> = vec![];
        for (start, end, names) in &self.periods {
            if let Some((name, _, last)) = rows.last_mut() {
                if *name == names[col] && *last == *start {
                    *last = *end;
                    continue;
                }
            }
            rows.push((&names[col], *start, *end));
        }
        rows
    }
    /// First opening strictly after the supplied local timestamp.
    pub fn next_open(&self, local: i64) -> i64 {
        let mut date = Date::of(local);
        loop {
            if date.weekday() < 5 && !self.holiday(date) {
                for (start, _, _) in &self.periods {
                    let at = date.at(i64::from(start / 100 * 60 + start % 100));
                    if at > local { return at; }
                }
            }
            date = date.add(1);
        }
    }
}

fn market_id(doc: &Value, path: &str) -> Option<u32> {
    let v = doc.pointer(path)?;
    v.as_u64().and_then(|id| id.try_into().ok()).or_else(|| v.as_str()?.parse().ok())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PriceField {
    Price,
    Ceiling,
    Floor,
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Up,
    Down,
    Reference,
    Ceiling,
    Floor,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub market: Option<u32>,
    pub value: String,
    pub change: String,
    pub percent: String,
    pub tone: Tone,
    pub at: i64,
    pub fields: Vec<(String, Tone)>,
}

fn host(url: &str) -> Option<&str> {
    let (domain, _) = url.strip_prefix("https://")?.split_once('/')?;
    let (_, suffix) = domain.rsplit_once('.')?;
    if url.len() > 1024 || url.contains(['\\', '#']) || !url.bytes().all(|b| b.is_ascii_graphic()) || domain.len() > 253
        || domain.split('.').any(|s| s.is_empty() || s.len() > 63 || s.starts_with('-') || s.ends_with('-') || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        || !suffix.bytes().all(|b| b.is_ascii_alphabetic()) || matches!(suffix.to_ascii_lowercase().as_str(), "localhost" | "local" | "internal" | "lan" | "home") {
        return None;
    }
    Some(domain)
}

impl Spec {
    pub fn parse(code: &str) -> Result<Option<Self>, String> {
        let Some(rest) = code.strip_prefix(PREFIX) else { return Ok(None) };
        let (header, _) = rest.split_once("*/").ok_or("Incomplete online widget")?;
        let spec: Self = toml::from_str(header).map_err(|e| e.to_string())?;
        if spec.hosts().is_none() || !(1..=3600).contains(&spec.interval) || !spec.initial.valid()
            || spec.hours.is_some_and(|[start, end]| start >= end || end > 24)
            || spec.calendar.as_ref().is_some_and(|cal| spec.hours.is_some() || !cal.valid())
            || spec.price_fields.len() > spec.fields.len()
            || !(1..=2).contains(&spec.sources.len()) || !spec.search.contains("{query}") || !spec.images.ends_with('/')
            || !spec.sources.iter().all(|s| s.contains("{id}")) || !(-12..=14).contains(&spec.offset)
            || spec.fields.len() > 9 || spec.fields.iter().any(|(_, _, n)| *n > 6)
            || spec.title.is_empty() || spec.title.len() > 80 || spec.title.contains(char::is_control) {
            return Err("Invalid online widget settings".into());
        }
        Ok(Some(spec))
    }
    pub fn allows(&self, utc: i64) -> bool {
        if let Some(cal) = &self.calendar {
            return matches!(cal.phase(utc + i64::from(self.offset) * 3600, None), Phase::Open(..));
        }
        self.hours.is_none_or(|[start, end]| {
            let hour = (utc.div_euclid(3600) + i64::from(self.offset)).rem_euclid(24) as u8;
            (start..end).contains(&hour)
        })
    }
    pub fn hosts(&self) -> Option<Vec<&str>> {
        let mut hosts = Vec::new();
        for url in self.sources.iter().chain([&self.search, &self.images]) {
            let h = host(url)?;
            if !hosts.contains(&h) {
                hosts.push(h);
            }
        }
        Some(hosts)
    }
    pub fn search_url(&self, query: &str) -> String {
        self.search.replace("{query}", &crate::search::encode(query.trim()))
    }
    pub fn image_url(&self, file: &str) -> Option<String> {
        let ext = file.rsplit_once('.')?.1.to_ascii_lowercase();
        (file.len() <= 160 && !file.contains("..") && file.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
            && matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp")).then(|| format!("{}{file}", self.images))
    }
    pub fn items(&self, doc: &Value) -> Option<Vec<Item>> {
        let mut out = Vec::new();
        for row in doc.pointer(&self.results)?.as_array()?.iter().take(50) {
            let text = |path: &str| row.pointer(path).and_then(Value::as_str).unwrap_or("").trim().to_owned();
            let market = self.calendar.as_ref().and_then(|c| market_id(row, &c.search_market));
            let mut item = Item { key: text(&self.key).to_ascii_uppercase(), title: text(&self.name), image: text(&self.image), market };
            if self.image_url(&item.image).is_none() {
                item.image.clear();
            }
            if item.valid() && !out.iter().any(|i: &Item| i.key == item.key) {
                out.push(item);
                if out.len() == LIMIT { break; }
            }
        }
        Some(out)
    }
    pub fn reading(&self, docs: &[Value]) -> Option<Reading> {
        let all = Value::Array(docs.to_vec());
        let number = |path: &str| {
            let v = all.pointer(path)?;
            v.as_f64().or_else(|| v.as_str()?.parse().ok()).filter(|n| n.is_finite() && n.abs() < 1e16)
        };
        let (v, base) = (number(&self.value)?, number(&self.base)?);
        if v <= 0.0 || base < 0.000001 { return None; }
        let time = all.pointer(&self.timestamp)?;
        let ms = time.as_i64().or_else(|| time.as_str()?.strip_prefix("/Date(")?.strip_suffix(")/")?.parse().ok())?;
        let at = if ms > 100_000_000_000 { ms / 1000 } else { ms };
        if !(1..=253402300799).contains(&at) { return None; }
        let delta = v - base;
        let signed = |x: f64| if x.abs() < 0.005 { "0.00".to_owned() } else { format!("{x:+.2}") };
        let limit = |kind| {
            let index = self.price_fields.iter().position(|&field| field == kind)?;
            number(&self.fields.get(index)?.1).filter(|&x| x > 0.0)
        };
        let ceiling = limit(PriceField::Ceiling);
        let floor = limit(PriceField::Floor);
        let price_tone = |x: f64| match x {
            _ if x <= 0.0 => Tone::Plain,
            _ if x == base => Tone::Reference,
            _ if Some(x) == ceiling => Tone::Ceiling,
            _ if Some(x) == floor => Tone::Floor,
            _ if x > base => Tone::Up,
            _ => Tone::Down,
        };
        let fields = self.fields.iter().enumerate().map(|(index, (_, path, n))| {
            number(path).map(|x| {
                let tone = match self.price_fields.get(index) {
                    Some(PriceField::Ceiling) if x > 0.0 => Tone::Ceiling,
                    Some(PriceField::Floor) if x > 0.0 => Tone::Floor,
                    Some(PriceField::Price) => price_tone(x),
                    _ => Tone::Plain,
                };
                let s = format!("{x:.n$}");
                if *n != 0 { return (s, tone); }
                let mut out = String::new();
                for (i, c) in s.chars().enumerate() {
                    if i > 0 && (s.len() - i).is_multiple_of(3) { out.push(' '); }
                    out.push(c);
                }
                (out, tone)
            }).unwrap_or_else(|| ("—".into(), Tone::Plain))
        }).collect();
        let market = self.calendar.as_ref().and_then(|c| market_id(&all, &c.quote_market));
        Some(Reading { market, value: format!("{v:.2}"), change: signed(delta), percent: format!("{}%", signed(delta / base * 100.0)),
            tone: price_tone(v), at, fields })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const FILE: &str = include_str!("../../../examples/online/CafeF.rhai");
    #[test]
    fn requests_follow_the_feed_clock() {
        let legacy = format!("{}*/\nsymbol", FILE.split_once("[calendar]").unwrap().0);
        let code = legacy.replace("interval = 1", "interval = 1\nhours = [9, 16]");
        let spec = Spec::parse(&code).unwrap().unwrap();
        assert_eq!(spec.interval, 1);
        assert_eq!(spec.offset, 7);
        for day in [0, 1, 20000] {
            let utc = day * 86400 - 7 * 3600;
            for (local, expected) in [(0, false), (9*3600-1, false), (9*3600, true), (16*3600-1, true), (16*3600, false), (86399, false)] {
                assert_eq!(spec.allows(utc + local), expected);
            }
        }
        let old = Spec::parse(&legacy).unwrap().unwrap();
        assert!(old.allows(10*3600));
        for invalid in ["[16, 9]", "[9, 9]", "[9, 25]"] {
            assert!(Spec::parse(&code.replace("[9, 16]", invalid)).is_err());
        }
        assert!(Spec::parse(&FILE.replace("interval = 1", "interval = 0")).is_err());
    }
    #[test]
    fn sessions_use_vietnam_time_and_exchange() {
        use Phase::*;
        let s = Spec::parse(FILE).unwrap().unwrap();
        let c = s.calendar.as_ref().unwrap();
        let day = Date::new(2026, 12, 29);
        let utc = day.at(-420);
        assert_eq!((s.offset, s.interval), (7, 1));
        for m in 0..1440 {
            for sec in [0, 59] {
                assert_eq!(s.allows(utc + 60*m + sec), (540..690).contains(&m) || (780..900).contains(&m));
            }
        }
        let phase = |m, market| c.phase(day.at(m), Some(market));
        assert_eq!(phase(539, 1), Before);
        assert_eq!(phase(540, 1), Open("ATO", 900, 915));
        assert_eq!(phase(540, 2), Open("Liên tục", 900, 1130));
        assert_eq!(phase(555, 1), Open("Liên tục", 915, 1130));
        assert_eq!(phase(690, 1), Break(1130, 1300));
        assert_eq!(c.next_open(day.at(690)), day.at(780));
        assert_eq!(phase(780, 1), Open("Liên tục", 1300, 1430));
        for id in [1, 2] { assert_eq!(phase(870, id), Open("ATC", 1430, 1445)); }
        assert_eq!(phase(885, 1), Open("Thỏa thuận", 1445, 1500));
        assert_eq!(phase(885, 2), Open("PLO", 1445, 1500));
        assert_eq!(phase(870, 9), Open("Liên tục", 1300, 1500));
        assert_eq!(phase(900, 9), Closed);
        assert_eq!(phase(1439, 1), Closed);
        assert_eq!(c.sessions(Some(9)).len(), 2);
        assert_eq!(c.sessions(Some(1)).len(), 5);
        assert_eq!(c.phase(Date::new(2027, 1, 1).at(600), None), Holiday);
        assert_eq!(c.phase(Date::new(2027, 1, 2).at(600), None), Weekend);
        assert_eq!(c.next_open(Date::new(2026, 12, 31).at(900)), Date::new(2027, 1, 4).at(540));
        assert_eq!(c.next_open(Date::new(2027, 2, 3).at(900)), Date::new(2027, 2, 11).at(540));
        assert!(!s.allows(Date::new(2027, 7, 27).at(180)));
        assert!(Spec::parse(&FILE.replace("915, 1130", "914, 1130")).is_err());
        assert!(Spec::parse(&FILE.replace("1130,", "1160,")).is_err());
    }
    #[test]
    fn search_and_logos() {
        let s = Spec::parse(FILE).unwrap().unwrap();
        assert!(s.search_url("ba &").contains("ba%20%26&pageIndex=1"));
        let row = json!({"document":{"symbol":"SBA","title":"Sông Ba","avatarUrl":"SBA_20240108104208.png","centerId":1}});
        let v = s.items(&json!({"value":{"documents":[row,row]}})).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].market, Some(1));
        assert_eq!(s.image_url(&v[0].image).unwrap(), "https://cafefnew.mediacdn.vn/LOGO/SBA_20240108104208.png");
        assert!(s.image_url(&s.initial.image).unwrap().ends_with(".jpg"));
        for f in ["../a.png", "http://a/b.jpg", "a.svg"] { assert!(s.image_url(f).is_none()); }
        for url in ["http://host.com/", "https://127.0.0.1/", "https://localhost/", "https://a.com@b.com/"] {
            assert!(host(url).is_none());
        }
    }
    #[test]
    fn quote_colors_follow_the_limits_and_reference() {
        use Tone::*;
        let mut s = Spec::parse(FILE).unwrap().unwrap();
        let details = json!({"Data":{"GiaTran":19,"GiaSan":16.6,"GiaMoCua":17.55,"GiaCaoNhat":18.15,"GiaThapNhat":16.6}});
        for (price, expected) in [(19.0, Ceiling), (16.6, Floor), (17.80, Reference), (17.55, Down), (18.05, Up)] {
            let quote = json!({"Data":{"Gia":price,"GiaThamChieu":17.8,"ThoiGian":1798517614344i64,"KhoiLuong":1805000}});
            let reading = s.reading(&[quote, details.clone()]).unwrap();
            assert_eq!(reading.tone, expected);
            assert_eq!(reading.fields.iter().map(|f| f.1).collect::<Vec<_>>(), [Reference, Ceiling, Floor, Down, Up, Floor, Plain, Plain, Plain]);
        }
        s.price_fields.clear();
        let quote = json!({"Data":{"Gia":19,"GiaThamChieu":17.8,"ThoiGian":1798517614344i64}});
        let plain = s.reading(&[quote, details]).unwrap();
        assert_eq!(plain.tone, Up);
        assert!(plain.fields.iter().all(|f| f.1 == Plain));
    }
    #[test]
    fn reading_requires_timestamp_and_positive_reference() {
        let s = Spec::parse(FILE).unwrap().unwrap();
        let mut h = json!({"Data":{"Gia":17.9,"GiaThamChieu":17.8,"ThoiGian":"/Date(1798517614344)/","KhoiLuong":9061600}});
        let q = s.reading(&[h.clone(),json!({"Data":{"GiaTran":19}})]).unwrap();
        assert_eq!((q.percent.as_str(), q.change.as_str(), q.at), ("+0.56%", "+0.10", 1798517614));
        assert_eq!((q.fields[1].0.as_str(), q.fields[6].0.as_str()), ("19.00", "9 061 600"));
        h["Data"]["Gia"] = json!(17.7);
        assert_eq!(s.reading(&[h.clone()]).unwrap().tone, Tone::Down);
        h["Data"]["GiaThamChieu"] = json!(0);
        assert!(s.reading(&[h]).is_none());
        assert!(s.reading(&[Value::Null]).is_none());
    }
}
