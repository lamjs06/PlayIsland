//! What answers a question. First this PC: the weather, the time, a place and a reminder need no AI and no key. Then the AI chosen in Settings.
//! An AI never writes the figures of the weather or of a clock itself: it names a card, and the figures come from here.
use crate::{events::*, lang::{self, tr}, util::*};
use serde_json::{json, Value};
/// a day of the forecast; `date` counts from 1970
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day { pub date: i64, pub code: u32, pub hi: f32, pub lo: f32, pub rain: f32 }
#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    Weather { place: String, here: bool, day: Day }, /// `off`: seconds to add to UTC
    Time { place: String, off: i64 }, /// the squares of the map: where each lies in `MAP`, and its picture
    Place { name: String, sub: String, lat: f64, lon: f64, tiles: Vec<(f32, f32, Vec<u8>)> },
    Remind { text: String, at: i64 },
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reply { pub text: String, pub cards: Vec<Card> }
/// what a card needs before it is looked up; an empty place is yours
#[derive(Clone, Debug, PartialEq)]
pub enum Look { Weather(String, usize), Time(String), Place(String), /// in the time of this PC
    Remind(String, i64) }
/// nobody can answer yet: the card shows a button to Settings
pub const NOBODY: &str = "Choose an AI in Settings"; const NO_CITY: &str = "Choose your city in Settings first"; const NO_NET: &str = "No connection"; const LOST: &str = "This place was not found";
/// the map of a place, in px of the map
pub const MAP: (f32, f32) = (512.0, 240.0);

// ---- plain questions, understood on this PC ----
fn is_han(c: char) -> bool { (0x3400..0xA000).contains(&(c as u32)) }
/// the days from today to a weekday, 0 = Monday
fn ahead(now: i64, d: i64) -> usize { (d - (now.div_euclid(86400) + 3)).rem_euclid(7) as usize }
/// anything that is not completely clear is for the AI, so this knows few words and no exceptions. `now`: local seconds
pub fn plain(q: &str, now: i64) -> Option<Look> {
    let q = q.trim().trim_end_matches(['?', '？', '.', '。', '!', '！', ' ']); if q.chars().any(is_han) { return chinese(q, now); }
    let low = q.to_ascii_lowercase().replace('’', "'"); let after = |s: &str| low.strip_prefix(s).map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    if let Some(r) = after("remind me ") { return crate::needs::remind(&r, now).map(|(t, at)| Look::Remind(t.strip_prefix("to ").unwrap_or(&t).to_string(), at)); }
    if low == "where am i" { return Some(Look::Place(String::new())); }
    let w: Vec<&str> = low.split([' ', ',']).filter(|s| !s.is_empty()).collect(); const NEVER: [&str; 24] = ["why", "who", "when", "which", "does", "did", "my", "your", "if", "and", "or", "remind", "song", "movie", "book", "sang", "word", "mean", "vs", "than", "nearest", "best", "near", "from"];
    if w.len() > 12 || w.iter().any(|x| NEVER.contains(x)) { return None; }
    if let Some(r) = ["where is ", "where's ", "wheres ", "where are ", "map of "].iter().find_map(|s| after(s)) { let r = r.strip_prefix("the ").unwrap_or(&r).to_string(); return (r.split(' ').count() <= 6).then(|| Look::Place(r)); }
    let place = |v: &[&str]| { let s = v.iter().filter(|x| !["please", "right", "now", "currently"].contains(x)).copied().collect::<Vec<_>>().join(" "); (!s.bytes().any(|b| b.is_ascii_digit())).then_some(s) };
    // the time: only small words around it, and the place after "in"
    if w.iter().any(|x| ["time", "date", "day", "clock"].contains(x)) && !w.contains(&"weather") {
        let cut = w.iter().position(|x| *x == "in" || *x == "at").unwrap_or(w.len()); const SMALL: [&str; 19] = ["what", "what's", "whats", "is", "the", "it", "time", "date", "day", "clock", "now", "right", "current", "local", "today", "today's", "tell", "me", "please"];
        return if w[..cut].iter().all(|x| SMALL.contains(x)) { place(&w[(cut + 1).min(w.len())..]).map(Look::Time) } else { None };
    }
    if !w.iter().any(|x| ["weather", "forecast", "rain", "raining", "umbrella", "snow", "snowing"].contains(x)) { return None; }
    const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]; const SMALL: [&str; 45] = ["weather", "forecast", "rain", "raining", "umbrella", "snow", "snowing", "what", "what's", "whats", "is", "the", "will", "it", "how", "how's", "hows", "like", "be", "going", "to", "do", "i", "need", "an", "a", "in", "at", "for", "on", "of", "today", "today's", "tonight", "now", "right", "tomorrow", "tomorrow's", "tell", "me", "show", "there", "please", "this", "next"];
    let mut day = if low.contains("tomorrow") { 1 } else { 0 }; let low = if low.contains("day after tomorrow") { day = 2; low.replace("day after tomorrow", "tomorrow") } else { low.clone() }; let w: Vec<&str> = low.split([' ', ',']).filter(|s| !s.is_empty()).collect();
    if let Some(d) = w.iter().find_map(|x| DAYS.iter().position(|d| d == x)) { day = ahead(now, d as i64); }
    // what is left is the place, and it stands in one piece
    let left: Vec<usize> = (0..w.len()).filter(|i| !SMALL.contains(&w[*i]) && !DAYS.contains(&w[*i])).collect(); let (Some(a), Some(b)) = (left.first(), left.last()) else { return Some(Look::Weather(String::new(), day)) };
    if b - a + 1 != left.len() || left.len() > 4 { return None; } place(&w[*a..=*b]).map(|s| Look::Weather(s, day))
}
fn chinese(q: &str, now: i64) -> Option<Look> {
    let mut s: String = q.chars().filter(|c| !c.is_whitespace() && !"，,、".contains(*c)).collect(); if ["如果", "提醒", "为什么", "為什麼", "谁", "誰", "歌", "电影", "附近", "最近", "我的"].iter().any(|x| s.contains(x)) { return None; }
    let mut day = 0; for (w, d) in [("大后天", 3), ("大後天", 3), ("后天", 2), ("後天", 2), ("明天", 1), ("明日", 1), ("今天", 0), ("今日", 0), ("今晚", 0), ("现在", 0), ("現在", 0), ("目前", 0)] { if s.contains(w) { day = d; s = s.replacen(w, "", 1); break; } }
    for w in ["星期", "礼拜", "禮拜", "周", "週"] { for (i, d) in "一二三四五六日天".chars().enumerate() { let k = format!("{w}{d}"); if s.contains(&k) { day = ahead(now, i.min(6) as i64); s = s.replacen(&k, "", 1); } } }
    let left = |own: &[&str]| { let mut s = s.clone(); for w in own.iter().chain(&["怎么样", "怎麼樣", "怎样", "怎樣", "如何", "会不会", "會不會", "要不要", "需要", "请问", "請問", "帮我", "幫我", "查一下", "看一下", "告诉我", "告訴我", "预报", "預報", "什么", "什麼", "多少", "会", "會", "吗", "嗎", "呢", "是", "的", "了", "有"]) { s = s.replace(w, ""); } (s.chars().count() <= 10).then_some(s) };
    let has = |v: &[&str]| v.iter().any(|x| s.contains(x));
    let (rain, time, here) = (["天气", "天氣", "下雨", "降雨", "带伞", "帶傘", "气温", "氣溫"], ["几点", "幾點", "当地时间", "當地時間", "时间", "時間", "几号", "幾號", "星期几", "星期幾", "日期"], ["在哪里", "在哪裡", "在哪儿", "在哪", "的位置", "的地图", "的地圖"]);
    if has(&rain) { return left(&rain).map(|p| Look::Weather(p, day)); } if has(&time) { return left(&time).map(Look::Time); } if has(&here) { return left(&here).map(|p| if p == "我" { Look::Place(String::new()) } else { Look::Place(p) }).filter(|p| *p != Look::Place(String::new()) || s.contains('我')); } None
}

// ---- figures ----
struct Spot { name: String, sub: String, lat: f64, lon: f64, home: bool }
fn get(u: &str) -> Result<Value, &'static str> { http(u).map_err(|_| NO_NET).and_then(|s| serde_json::from_str(&s).map_err(|_| NO_NET)) }
/// your city from Settings
fn home(style: &Value) -> Option<Spot> { let (lat, lon) = crate::online::place(style)?; Some(Spot { name: style["city"].as_str().unwrap_or(tr("Here")).split(',').next().unwrap_or("").trim().into(), sub: String::new(), lat, lon, home: true }) }
fn city(name: &str, style: &Value, zh: bool) -> Result<Spot, &'static str> {
    if name.is_empty() { return home(style).ok_or(NO_CITY); } let v = get(&format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language={}&name={}", if zh { "zh" } else { "en" }, url(name)))?; let r = &v["results"][0];
    Ok(Spot { name: r["name"].as_str().ok_or(LOST)?.into(), sub: [&r["admin1"], &r["country"]].iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "), lat: r["latitude"].as_f64().ok_or(LOST)?, lon: r["longitude"].as_f64().ok_or(LOST)?, home: false })
}
/// the days of the forecast, and how far the clocks there are from UTC
fn days(v: &Value) -> Option<(Vec<Day>, i64)> {
    let d = &v["daily"]; let f = |k: &str, i: usize| d[k][i].as_f64().map(|x| x.round() as f32 + 0.0 /* no "-0°" */); let off = v["utc_offset_seconds"].as_i64()?; let t = (unix() as i64 + off).div_euclid(86400);
    let v: Vec<Day> = (0..7).map_while(|i| Some(Day { date: t + i as i64, code: f("weather_code", i)? as u32, hi: f("temperature_2m_max", i)?, lo: f("temperature_2m_min", i)?, rain: f("precipitation_probability_max", i).unwrap_or(0.0) })).collect(); (!v.is_empty()).then_some((v, off))
}
fn sky(s: &Spot) -> Result<(Vec<Day>, i64), &'static str> { days(&get(&format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days=7", s.lat, s.lon))?).ok_or(NO_NET) }
/// which squares of the world map show this place, and where they lie. `wide`: how many degrees it is from west to east and from south to north
fn squares(lat: f64, lon: f64, wide: (f64, f64)) -> (u32, Vec<(i64, i64, f32, f32)>) {
    let lat = lat.clamp(-85.0, 85.0); let fit = |px: f64, deg: f64| (px * 0.7 * 360.0 / (256.0 * deg.max(1e-5))).log2().floor(); let z = fit(MAP.0 as f64, wide.0).min(fit(MAP.1 as f64, wide.1 / lat.to_radians().cos())).clamp(2.0, 16.0) as u32; let n = 1i64 << z;
    let (x, y) = ((lon + 180.0) / 360.0 * n as f64 * 256.0 - MAP.0 as f64 / 2.0, (1.0 - lat.to_radians().tan().asinh() / std::f64::consts::PI) / 2.0 * n as f64 * 256.0 - MAP.1 as f64 / 2.0); let mut v = vec![];
    for ty in (y / 256.0).floor() as i64..=((y + MAP.1 as f64 - 1.0) / 256.0).floor() as i64 { for tx in (x / 256.0).floor() as i64..=((x + MAP.0 as f64 - 1.0) / 256.0).floor() as i64 { if (0..n).contains(&ty) { v.push((tx.rem_euclid(n), ty, (tx as f64 * 256.0 - x) as f32, (ty as f64 * 256.0 - y) as f32)); } } } (z, v)
}
/// one square; it is kept for 7 days, as the rules of OpenStreetMap want it
fn square(z: u32, x: i64, y: i64) -> Option<Vec<u8>> {
    let dir = data_dir().join("cache").join("map"); let f = dir.join(format!("{z}-{x}-{y}.png")); let young = std::fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(false, |t| t.as_secs() < 7 * 86400); if young { if let Ok(b) = std::fs::read(&f) { return Some(b); } }
    let b = http_bytes(&format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png")).ok()?; let _ = std::fs::create_dir_all(&dir); let _ = std::fs::write(&f, &b); Some(b)
}
/// old squares go away, so the folder stays small
fn sweep() { for e in std::fs::read_dir(data_dir().join("cache").join("map")).into_iter().flatten().flatten() { if e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(false, |t| t.as_secs() > 7 * 86400) { let _ = std::fs::remove_file(e.path()); } } }
/// where something is: any name on the map, so a tower and a shop too
fn find(name: &str, style: &Value, zh: bool) -> Result<(Spot, (f64, f64)), &'static str> {
    if name.is_empty() { return home(style).map(|s| (s, (0.2, 0.1))).ok_or(NO_CITY); } let v = get(&format!("https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&accept-language={}&q={}", if zh { "zh-CN,zh" } else { "en" }, url(name)))?; let r = &v[0]; let n = |v: &Value| v.as_str().and_then(|s| s.parse::<f64>().ok());
    let all = r["display_name"].as_str().ok_or(LOST)?; let own = r["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(all.split(',').next().unwrap_or("")); let b = |i: usize| n(&r["boundingbox"][i]).unwrap_or(0.0); let rest: Vec<&str> = all.split(',').map(str::trim).filter(|s| *s != own && !s.chars().all(|c| c.is_ascii_digit())).collect(); let sub = rest[rest.len().saturating_sub(3)..].join(", ");
    Ok((Spot { name: own.into(), sub, lat: n(&r["lat"]).ok_or(LOST)?, lon: n(&r["lon"]).ok_or(LOST)?, home: false }, ((b(3) - b(2)).abs().min(360.0), (b(1) - b(0)).abs())))
}
fn word(s: &str, zh: bool) -> &str { if zh { lang::han(s).unwrap_or(s) } else { s } }
fn weekday(date: i64, today: i64, zh: bool) -> String { match date - today { 0 => word("Today", zh).into(), 1 => word("Tomorrow", zh).into(), _ => { let i = (date + 3).rem_euclid(7) as usize; if zh { format!("周{}", ["一", "二", "三", "四", "五", "六", "日"][i]) } else { crate::model::DAYS[i].into() } } } }
fn forecast(d: &Day, today: i64, zh: bool) -> String { let (w, t) = (weekday(d.date, today, zh), word(crate::online::weather_text(d.code), zh)); if zh { format!("{w}{t}，{:.0}° 到 {:.0}°，降雨概率 {:.0}%", d.lo, d.hi, d.rain) } else { format!("{w}: {}, {:.0}° to {:.0}°, {:.0}% chance of rain", t.to_lowercase(), d.lo, d.hi, d.rain) } }
/// looks a card up: the card, a sentence about it, and for the AI all days of the forecast
fn show(l: &Look, style: &Value, now: i64, zh: bool) -> Result<(Card, String, String), &'static str> { Ok(match l {
    Look::Weather(p, day) => { let s = city(p, style, zh)?; let (v, off) = sky(&s)?; let today = (unix() as i64 + off).div_euclid(86400); let d = v[(*day).min(v.len() - 1)].clone(); let all = v.iter().map(|d| forecast(d, today, false)).collect::<Vec<_>>().join("\n"); let said = forecast(&d, today, zh); let said = if zh { said } else { said.replacen("Today", "today", 1).replacen("Tomorrow", "tomorrow", 1) };
        // the same name is in many countries
        let name = match s.sub.rsplit(", ").next() { Some(c) if !s.home && !c.is_empty() => format!("{}, {c}", s.name), _ => s.name.clone() }; (Card::Weather { place: name, here: s.home, day: d }, if zh { format!("{}{said}。", s.name) } else { format!("{}, {said}.", s.name) }, format!("{}, {}\n{all}", s.name, s.sub)) }
    Look::Time(p) => { let (name, off) = if p.is_empty() { (String::new(), local_offset()) } else { let s = city(p, style, zh)?; let off = sky(&s)?.1; (s.name, off) }; let t = unix() as i64 + off; let hm = format!("{:02}:{:02}", t.rem_euclid(86400) / 3600, t.rem_euclid(3600) / 60); let w = weekday(t.div_euclid(86400), i64::MIN / 2, zh); let said = match (zh, name.is_empty()) { (true, _) => format!("{name}现在是{w} {hm}。"), (_, true) => format!("It is {hm}, {w}."), _ => format!("It is {hm} in {name}, {w}.") }; (Card::Time { place: name, off }, said.clone(), said) }
    Look::Place(p) => { let (s, wide) = find(p, style, zh)?; let (z, v) = squares(s.lat, s.lon, wide); let tiles = v.into_iter().filter_map(|(x, y, l, t)| Some((l, t, square(z, x, y)?))).collect(); sweep(); let said = if s.sub.is_empty() { s.name.clone() } else { format!("{}, {}", s.name, s.sub) }; (Card::Place { name: s.name, sub: s.sub, lat: s.lat, lon: s.lon, tiles }, said.clone(), said) }
    Look::Remind(t, at) => { if *at <= now { return Err("This time is over"); } let w = crate::needs::when(*at, now); let said = if zh { format!("好的，{w} 提醒你：{t}。") } else { format!("I will remind you: {t}, {w}.") }; (Card::Remind { text: t.clone(), at: at - local_offset() }, said.clone(), said) }
}) }

// ---- the AI ----
/// name in Settings, address, the model if none is chosen. All of them speak the same language: the chat of OpenAI
const KNOWN: [(&str, &str, &str); 3] = [("Gemini", "https://generativelanguage.googleapis.com/v1beta/openai", "gemini-3.5-flash-lite"), ("OpenRouter", "https://openrouter.ai/api/v1", "openrouter/free"), ("Ollama", "http://localhost:11434/v1", "llama3.2")];
struct Ai { name: String, url: String, model: String, key: String }
/// a key goes only over a secure line, or stays on this PC
fn safe(u: &str) -> bool { u.starts_with("https://") || ["http://localhost", "http://127.0.0.1"].iter().any(|h| u.strip_prefix(h).map_or(false, |r| r.is_empty() || r.starts_with([':', '/'])) && !u.contains('@')) }
impl Ai {
    fn chosen(style: &Value) -> Ai {
        let s = |k: &str| style[k].as_str().unwrap_or("").trim().to_string(); let name = Some(s("ai")).filter(|n| !n.is_empty()).unwrap_or("Claude".into()); let k = KNOWN.iter().find(|k| k.0 == name); let key = crate::needs::unseal(&data_dir().join(format!("ai-{}.dat", name.to_lowercase()))).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        Ai { url: k.map_or(s("aiUrl"), |k| k.1.into()), model: Some(s(&format!("aiModel-{name}"))).filter(|m| !m.is_empty()).unwrap_or(k.map_or("", |k| k.2).into()), key: key.trim().into(), name }
    }
    fn say(&self, system: &str, q: &str, first: bool) -> Result<String, &'static str> { match self.name.as_str() { "Claude" => claude(system, q).map_err(|e| if first && e == NOT_THERE { NOBODY } else { e }), "Off" => Err(NOBODY), _ => self.chat(system, q) } }
    fn chat(&self, system: &str, q: &str) -> Result<String, &'static str> {
        if !safe(&self.url) { return Err("The address must begin with https://"); } if self.key.is_empty() && self.url.starts_with("https://") { return Err("The key is missing. Look in Settings"); }
        let body = json!({ "model": self.model, "messages": [{ "role": "system", "content": system }, { "role": "user", "content": q }] }); let a = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(45)).redirects(0).user_agent(concat!("PlayIsland/", env!("CARGO_PKG_VERSION"))).build();
        let mut r = a.post(&format!("{}/chat/completions", self.url.trim_end_matches('/'))).set("Content-Type", "application/json"); if !self.key.is_empty() { r = r.set("Authorization", &format!("Bearer {}", self.key)); }
        match r.send_string(&body.to_string()) {
            Ok(r) => { use std::io::Read; let mut s = String::new(); r.into_reader().take(2 << 20).read_to_string(&mut s).map_err(|_| NO_NET)?; let v: Value = serde_json::from_str(&s).map_err(|_| "No answer")?; v["choices"][0]["message"]["content"].as_str().map(tidy).filter(|s| !s.is_empty()).ok_or("No answer") }
            Err(ureq::Error::Status(c, r)) => { let why = r.into_string().unwrap_or_default().to_lowercase(); log(&format!("ask: {} answered {c}", self.name)); Err(match c { 401 | 403 => "The key was not accepted", 400 if why.contains("api key") || why.contains("api_key") => "The key was not accepted", 429 | 402 => "The free limit is used up. Try later", 400 | 404 => "This model does not answer. Look in Settings", _ => "The AI has a problem now. Try later" }) }
            Err(_) => Err(if self.url.starts_with("http://") { "The AI on this PC is not running" } else { NO_NET }),
        }
    }
}
/// without the thoughts of small models and the marks of markdown
fn tidy(s: &str) -> String { let s = s.rfind("</think>").map_or(s, |i| &s[i + 8..]); s.replace("**", "").replace('`', "").lines().map(|l| l.trim_start_matches("### ").trim_start_matches("## ")).collect::<Vec<_>>().join("\n").trim().to_string() }
const NOT_THERE: &str = "Install Claude Code to ask from here";
/// asks Claude through Claude Code, which you signed in to yourself: no key is kept here. It gets the question and nothing else: no tools, no files, no settings
fn claude(system: &str, q: &str) -> Result<String, &'static str> {
    use std::{io::{Read, Write}, os::windows::process::CommandExt, process::{Command, Stdio}};
    let own = std::path::PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join(".local\\bin\\claude.exe"); let dir = std::env::temp_dir().join("PlayIslandAsk"); let _ = std::fs::create_dir_all(&dir);
    let run = |exe: std::path::PathBuf| Command::new(exe).args(["-p", "--safe-mode", "--tools", "", "--no-session-persistence", "--strict-mcp-config", "--model", "sonnet", "--system-prompt", system]).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn();
    let mut c = run("claude".into()).or_else(|_| run(own)).map_err(|e| { log(&format!("ask: Claude Code did not start: {e}")); NOT_THERE })?;
    if let Some(mut i) = c.stdin.take() { let _ = i.write_all(q.as_bytes()); } let mut o = c.stdout.take(); let read = std::thread::spawn(move || { let mut s = String::new(); if let Some(o) = &mut o { let _ = o.read_to_string(&mut s); } s });
    let t = std::time::Instant::now(); let ok = loop { match c.try_wait() { Ok(Some(s)) => break s.success(), Ok(None) if t.elapsed().as_secs() < 60 => std::thread::sleep(std::time::Duration::from_millis(50)), _ => { let _ = c.kill(); let _ = c.wait(); break false; } } };
    let s = tidy(&read.join().unwrap_or_default()); if ok && !s.is_empty() { Ok(s) } else { log("ask: no answer"); Err("No answer. Is Claude Code signed in?") }
}
fn system(now: i64) -> String {
    let (y, mo, d) = crate::model::civil(now.div_euclid(86400)); let w = crate::model::DAYS[(now.div_euclid(86400) + 3).rem_euclid(7) as usize];
    format!("You answer in a small window at the top of a screen. At most 90 words, plain text without markdown, in the language of the question. Say so if you do not know. It is {w} {y}-{mo:02}-{d:02} {:02}:{:02} for the person who asks.
You can show a card. Write it on a line of its own, exactly like this, and only when it helps:
#weather place|day    day counts from 0 for today to 6. Leave the place empty for where the person is. Never guess the weather: if you need it, write only this line, and you get the forecast.
#time city    the time there. Never work it out yourself.
#place name, city    a map of it
#remind YYYY-MM-DD HH:MM|text    sets a reminder on this computer. Only if the person wants one.", now.rem_euclid(86400) / 3600, now.rem_euclid(3600) / 60)
}
/// the words of an answer and the cards it names
fn parts(s: &str) -> (String, Vec<Look>) {
    let mut looks = vec![]; let text = s.lines().filter(|l| { let l = l.trim(); let Some((k, r)) = l.strip_prefix('#').and_then(|l| l.split_once(' ').or(Some((l, "")))) else { return true }; let r = r.trim(); let (a, b) = r.split_once('|').map_or((r, ""), |x| (x.0.trim(), x.1.trim()));
        match k { "weather" => looks.push(Look::Weather(a.into(), b.parse().unwrap_or(0).min(6))), "time" => looks.push(Look::Time(a.into())), "place" => if !a.is_empty() { looks.push(Look::Place(a.into())) }, "remind" => if let Some(at) = stamp(a).filter(|_| !b.is_empty()) { looks.push(Look::Remind(b.chars().take(200).collect(), at)) }, _ => return true } false }).collect::<Vec<_>>().join("\n"); (text.trim().to_string(), looks)
}
/// "2026-12-31 18:00" in seconds
fn stamp(s: &str) -> Option<i64> { let n: Vec<i64> = s.split(['-', ' ', ':', 'T']).map(|x| x.parse().ok()).collect::<Option<_>>()?; let [y, mo, d, h, mi] = n[..] else { return None }; ((1..=12).contains(&mo) && (1..=31).contains(&d) && (0..24).contains(&h) && (0..60).contains(&mi)).then(|| crate::model::days(y as i32, mo as u32, d as u32) * 86400 + h * 3600 + mi * 60) }
/// the answer to `q`; `past`: the questions and answers before it
pub fn answer(q: &str, past: &[(String, String)]) -> Result<Reply, &'static str> {
    let style = read_json(&data_dir().join("style.json")).unwrap_or_default(); let now = unix() as i64 + local_offset(); let zh = q.chars().any(is_han); let mut why = None;
    if let Some(l) = plain(q, now) { match show(&l, &style, now, zh) { Ok((c, text, _)) => return Ok(Reply { text, cards: vec![c] }), Err(NO_NET) => return Err(NO_NET), Err(e) => why = Some(e) } }
    let ai = Ai::chosen(&style); let (sys, ask) = (system(now), crate::ask::prompt(past, q)); let first = ai.say(&sys, &ask, true).map_err(|e| if e == NOBODY { why.unwrap_or(e) } else { e })?; let (mut text, mut looks) = parts(&first); let mut cards = vec![];
    // it wants the forecast: it gets the figures and answers with them
    if let Some(i) = looks.iter().position(|l| matches!(l, Look::Weather(..))) { let l = looks.remove(i); match show(&l, &style, now, zh) {
        Ok((c, said, all)) => { match ai.say(&sys, &format!("{ask}\n\nThe forecast for {all}\n\nAnswer the question with it now, without a #weather line."), false).map(|s| parts(&s)) { Ok((t, l)) => { text = if t.is_empty() { said } else { t }; looks = l; } Err(_) => if text.is_empty() { text = said } } cards.push(c); }
        Err(e) => if text.is_empty() && looks.is_empty() { return Err(e) } } }
    for l in looks.iter().filter(|l| !matches!(l, Look::Weather(..))).take(3 - cards.len()) { if let Ok((c, said, _)) = show(l, &style, now, zh) { if text.is_empty() { text = said; } cards.push(c); } }
    if text.is_empty() && cards.is_empty() { Err("No answer") } else { Ok(Reply { text, cards }) }
}
pub fn ask(q: String, past: Vec<(String, String)>, n: u32) { small_thread("ask", move || send(Ev::Answer(n, answer(&q, &past)))); }
/// `--ask "question"`: Settings tries the AI with it
pub fn probe(q: &str) { match answer(q, &[]) { Ok(r) => println!("ok {}", r.text), Err(e) => println!("no {e}") } }

#[cfg(test)]
mod tests {
    use super::*;
    /// 2026-12-31 is a Thursday
    const NOW: i64 = 20_818 * 86400 + 18 * 3600;
    #[test] fn plain_questions_need_no_ai() {
        let w = |p: &str, d| Some(Look::Weather(p.into(), d)); let t = |p: &str| Some(Look::Time(p.into())); let p = |p: &str| Some(Look::Place(p.into()));
        for (q, a) in [("What's the weather?", w("", 0)), ("weather tomorrow", w("", 1)), ("Will it rain in Shah Alam on Friday?", w("shah alam", 1)), ("Tokyo weather", w("tokyo", 0)), ("weather in new york the day after tomorrow", w("new york", 2)), ("do I need an umbrella today", w("", 0)),
            ("what time is it", t("")), ("What time is it in London right now?", t("london")), ("what's the date today", t("")), ("Where is the Eiffel Tower?", p("eiffel tower")), ("where am I", p("")), ("map of Penang", p("penang")),
            ("明天天气怎么样？", w("", 1)), ("後天沙田天氣如何", w("沙田", 2)), ("东京会下雨吗", w("东京", 0)), ("周六吉隆坡天气", w("吉隆坡", 2)), ("现在几点了", t("")), ("伦敦现在几点", t("伦敦")), ("埃菲尔铁塔在哪里", p("埃菲尔铁塔")), ("我在哪", p("")),
            // these are for the AI
            ("why does it rain", None), ("who sang purple rain", None), ("what time is it best to sleep", None), ("How tall is Mount Kinabalu?", None), ("weather in Shatin tomorrow and if it rains remind me to take an umbrella", None), ("where is my phone", None), ("如果明天下雨提醒我带伞", None), ("为什么会下雨", None), ("what day is it in 3 weeks", None)] { assert_eq!(plain(q, NOW), a, "{q}"); }
        assert!(matches!(plain("remind me to call Sam tomorrow at 9:00", NOW), Some(Look::Remind(s, at)) if s == "call sam" && at == NOW - 18 * 3600 + 86400 + 9 * 3600));
    }
    #[test] fn an_answer_names_its_cards() {
        let (t, l) = parts("Take an umbrella.\n#remind 2027-01-01 08:30|umbrella\n#place KLCC, Kuala Lumpur\n#1 is not a card"); assert_eq!(t, "Take an umbrella.\n#1 is not a card"); assert_eq!(l, [Look::Remind("umbrella".into(), 20_819 * 86400 + 8 * 3600 + 1800), Look::Place("KLCC, Kuala Lumpur".into())]);
        assert_eq!(parts("#weather |2"), (String::new(), vec![Look::Weather(String::new(), 2)])); assert_eq!(stamp("2026-13-01 10:00"), None); assert_eq!(tidy("<think>hm</think>**Hi** `x`"), "Hi x");
    }
    #[test] fn a_key_goes_only_over_a_safe_line() { for (u, ok) in [("https://a.b/v1", true), ("http://localhost:11434/v1", true), ("http://127.0.0.1/v1", true), ("http://a.b/v1", false), ("http://localhost.evil.com/v1", false), ("http://localhost:1@evil.com/v1", false), ("", false)] { assert_eq!(safe(u), ok, "{u}"); } }
    #[test] fn the_map_covers_its_card() { for (lat, lon, w) in [(3.1579, 101.7119, (0.002, 0.002)), (48.8584, 2.2945, (0.1, 0.1)), (-16.5, 179.99, (3.0, 2.0)), (61.0, 90.0, (170.0, 40.0))] { let (z, v) = squares(lat, lon, w); assert!((2..=16).contains(&z) && v.len() <= 9 && !v.is_empty()); assert!(v.iter().any(|t| t.2 <= 256.0 && t.2 + 256.0 >= 256.0 && t.3 <= 120.0 && t.3 + 256.0 >= 120.0), "the middle"); } }
    #[test] fn any_ai_with_this_chat_answers() {
        use std::io::{Read, Write}; let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let port = l.local_addr().unwrap().port();
        let t = std::thread::spawn(move || { let mut seen = vec![]; for (code, body) in [("200 OK", r#"{"choices":[{"message":{"content":"**Five.**"}}]}"#), ("400 Bad Request", r#"[{"error":{"message":"API key not valid"}}]"#), ("429 Too Many Requests", "{}"), ("404 Not Found", "{}")] {
            let (mut s, _) = l.accept().unwrap(); let mut b = vec![0u8; 8192]; let mut n = 0; loop { let k = s.read(&mut b[n..]).unwrap(); n += k; let t = String::from_utf8_lossy(&b[..n]).to_string(); if k == 0 || t.contains("2 plus 3") { seen.push(t); break; } } let _ = write!(s, "HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()); } seen });
        let a = Ai { name: "Other".into(), url: format!("http://127.0.0.1:{port}/v1/"), model: "m-1".into(), key: "test-key".into() }; let ask = || a.chat("short", "2 plus 3");
        assert_eq!(ask(), Ok("Five.".into())); assert_eq!(ask(), Err("The key was not accepted")); assert_eq!(ask(), Err("The free limit is used up. Try later")); assert_eq!(ask(), Err("This model does not answer. Look in Settings"));
        let seen = t.join().unwrap(); assert!(seen[0].starts_with("POST /v1/chat/completions ") && seen[0].contains("Authorization: Bearer test-key") && seen[0].contains(r#""model":"m-1""#), "{}", seen[0]); assert_eq!(ask(), Err("The AI on this PC is not running"));
    }
    #[test] fn a_forecast_is_read() { let v = json!({ "utc_offset_seconds": 28800, "daily": { "weather_code": [61, 3], "temperature_2m_max": [26.4, 30.0], "temperature_2m_min": [20.2, 22.0], "precipitation_probability_max": [60, null] } }); let (d, off) = days(&v).unwrap(); assert_eq!((d.len(), off, d[0].code, d[1].rain), (2, 28800, 61, 0.0)); assert_eq!(forecast(&d[0], d[0].date, false), "Today: rain, 20° to 26°, 60% chance of rain"); assert_eq!(days(&json!({})), None); let c = json!({ "utc_offset_seconds": 0, "daily": { "weather_code": [0], "temperature_2m_max": [0.4], "temperature_2m_min": [-0.4] } }); assert!(!forecast(&days(&c).unwrap().0[0], 0, false).contains("-0")); }
    #[test] #[ignore = "asks the real services once"] fn real_figures() { for q in ["weather in Shah Alam tomorrow", "what time is it in London", "where is the Eiffel Tower", "後天沙田天氣如何", "吉隆坡双峰塔在哪里"] { let r = answer(q, &[]).unwrap(); println!("{q}: {}", r.text); if let Card::Place { tiles, name, sub, .. } = &r.cards[0] { println!("  {name} / {sub}, {} squares", tiles.len()); assert!(tiles.len() >= 4); } } }
}
