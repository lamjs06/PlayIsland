//! Weather (Open-Meteo) and the read-only calendar.
use crate::{events::*, model::*, util::*};
use std::time::Duration;
pub fn weather_text(c: u32) -> &'static str { match c { 0 => "Clear", 1 => "Mostly clear", 2 => "Partly cloudy", 3 => "Cloudy", 45 | 48 => "Fog", 51..=57 => "Drizzle", 61..=67 | 80..=82 => "Rain", 71..=77 | 85 | 86 => "Snow", 95.. => "Storm", _ => "" } }
pub fn weather() {
    small_thread("weather", || { let _ = WAKE.set(std::thread::current()); let mut bad = false; loop {
        // the city comes from Settings; without one nothing is asked
        let Some((lat, lon)) = place(&read_json(&data_dir().join("style.json")).unwrap_or_default()) else { std::thread::park(); continue };
        let w = http(&format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code&daily=sunset,precipitation_probability_max&timezone=auto&forecast_days=1")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).and_then(|v| { let code = v["current"]["weather_code"].as_u64()? as u32; let day = |k: &str| v["daily"][k][0].as_f64().map(|x| x as f32); Some(Weather { temp: v["current"]["temperature_2m"].as_f64()?.round() as f32 + 0.0, code, text: weather_text(code).into(), aqi: None, sunset: v["daily"]["sunset"][0].as_str()?.split('T').nth(1)?.into(), rain: day("precipitation_probability_max") }) });
        let ok = w.is_some(); if ok == bad { log(if ok { "weather: it answers again" } else { "weather: no answer, tried again every 2 minutes" }); bad = !ok; } if let Some(mut w) = w { w.aqi = http(&format!("https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat}&longitude={lon}&current=us_aqi")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).and_then(|v| v["current"]["us_aqi"].as_f64()).map(|x| x as u32); let _ = std::fs::create_dir_all(data_dir().join("cache")); let _ = std::fs::write(data_dir().join("cache").join("weather.json"), serde_json::json!({ "lat": lat, "lon": lon, "at": unix(), "temp": w.temp, "code": w.code, "aqi": w.aqi, "sunset": w.sunset, "rain": w.rain }).to_string()); send(Ev::Weather(w)); }
        std::thread::park_timeout(Duration::from_secs(if ok { 1800 } else { 120 }));
    } });
}
static WAKE: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
/// the city was changed
pub fn ask_again() { if let Some(t) = WAKE.get() { t.unpark(); } }
/// where the weather is asked for
pub fn place(style: &serde_json::Value) -> Option<(f64, f64)> { Some((style["lat"].as_f64()?, style["lon"].as_f64()?)).filter(|(a, b)| a.abs() <= 90.0 && b.abs() <= 180.0) }
/// the last answer, so the lock is complete before the network is up
pub fn saved_weather(at: Option<(f64, f64)>) -> Option<Weather> { let v = read_json(&data_dir().join("cache").join("weather.json"))?; if at.is_none() || place(&v) != at || unix() - v["at"].as_f64()? > 3.0 * 3600.0 { return None; } let code = v["code"].as_u64()? as u32; let n = |k: &str| v[k].as_f64().map(|x| x as f32); Some(Weather { temp: v["temp"].as_f64()? as f32, code, text: weather_text(code).into(), aqi: v["aqi"].as_u64().map(|x| x as u32), sunset: v["sunset"].as_str()?.into(), rain: n("rain") }) }
/// seconds since 1970 in local time, and whether it is a whole day
fn when(line: &str, off: i64) -> Option<(i64, bool)> {
    let (k, v) = line.split_once(':')?; let v = v.trim(); let n = |a: usize, b: usize| v.get(a..b)?.parse::<u32>().ok(); let d = days(n(0, 4)? as i32, n(4, 6)?, n(6, 8)?) * 86400;
    if v.len() < 15 { return Some((d, true)); } let t = d + (n(9, 11)? * 3600 + n(11, 13)? * 60 + n(13, 15)?) as i64;
    // shortcut: an event with another TZID is shown at its written time; add zone tables if you travel
    let _ = k; Some((if v.ends_with('Z') { t + off } else { t }, false))
}
/// events between two local times, with the common repeat rules
pub fn ics(text: &str, from: i64, to: i64, off: i64) -> Vec<Event> {
    let t = text.replace("\r\n ", "").replace("\r\n\t", "").replace("\n ", ""); let mut out = vec![];
    for b in t.split("BEGIN:VEVENT").skip(1) {
        let b = b.split("END:VEVENT").next().unwrap_or(""); let g = |k: &str| b.lines().find(|l| l.starts_with(k) && matches!(l.as_bytes().get(k.len()), Some(b':' | b';')));
        let Some((s, all)) = g("DTSTART").and_then(|l| when(l, off)) else { continue }; let len = g("DTEND").and_then(|l| when(l, off)).map_or(if all { 86400 } else { 3600 }, |e| (e.0 - s).max(0));
        if g("STATUS").map_or(false, |l| l.contains("CANCELLED")) { continue; }
        let title = g("SUMMARY").and_then(|l| l.split_once(':')).map_or("Event".into(), |x| x.1.replace("\\,", ",").replace("\\;", ";").replace("\\n", " ").trim().to_string());
        let ex: Vec<i64> = b.lines().filter(|l| l.starts_with("EXDATE")).flat_map(|l| { let (k, v) = l.split_once(':').unwrap_or((l, "")); v.split(',').filter_map(|x| when(&format!("{k}:{x}"), off).map(|w| w.0)).collect::<Vec<_>>() }).collect();
        let link = crate::needs::meeting(b); let mut put = |s: i64| if s < to && s + len > from && !ex.contains(&s) { out.push(Event { start: s, end: s + len, title: title.clone(), all_day: all, link: link.clone() }) };
        let Some(rule) = g("RRULE").and_then(|l| l.split_once(':')).map(|x| x.1.trim().to_string()) else { put(s); continue };
        let f = |k: &str| rule.split(';').find_map(|p| p.strip_prefix(k).and_then(|v| v.strip_prefix('='))); let every = f("INTERVAL").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1); let until = f("UNTIL").and_then(|v| when(&format!("U:{v}"), off)).map_or(i64::MAX, |u| u.0 + if u.1 { 86399 } else { 0 }); let count = f("COUNT").and_then(|v| v.parse::<u32>().ok()).unwrap_or(u32::MAX);
        let (d0, tod) = (s.div_euclid(86400), s.rem_euclid(86400)); let wd = |d: i64| (d + 3).rem_euclid(7); let by: Vec<i64> = f("BYDAY").map_or(vec![], |v| v.split(',').filter_map(|x| ["MO", "TU", "WE", "TH", "FR", "SA", "SU"].iter().position(|k| x.ends_with(k)).map(|i| i as i64)).collect()); let (y0, m0, dd0) = civil(d0);
        let mut n = 0; for d in d0..=to.div_euclid(86400) {
            let (y, m, dd) = civil(d);
            let hit = match f("FREQ") { Some("DAILY") => (d - d0) % every == 0 && (by.is_empty() || by.contains(&wd(d))), Some("WEEKLY") => ((d - wd(d)) - (d0 - wd(d0))) / 7 % every == 0 && if by.is_empty() { wd(d) == wd(d0) } else { by.contains(&wd(d)) }, Some("MONTHLY") => ((y - y0) as i64 * 12 + m as i64 - m0 as i64) % every == 0 && if by.is_empty() { dd == dd0 } else { by.contains(&wd(d)) && (dd - 1) / 7 == (dd0 - 1) / 7 }, Some("YEARLY") => (y - y0) as i64 % every == 0 && (m, dd) == (m0, dd0), _ => d == d0 };
            if hit { let t = d * 86400 + tod; if t > until || n >= count { break; } n += 1; put(t); }
        }
    }
    out.sort_by_key(|e| (e.start, !e.all_day)); out
}
// ---- a newer PlayIsland ----
/// the number of a release that is newer than ours: "v2.1.2" is newer than "2.1.1". Test versions and anything else that is no plain number do not count
fn newer(tag: &str, ours: &str) -> Option<String> {
    let n = |s: &str| -> Option<[u32; 3]> { let v: Vec<u32> = s.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?; (2..=3).contains(&v.len()).then(|| [v[0], v[1], v.get(2).copied().unwrap_or(0)]) };
    (n(tag)? > n(ours)?).then(|| tag.trim().trim_start_matches(['v', 'V']).to_string())
}
/// what GitHub says about its latest release, if there is something to download in it
fn release(s: &str, ours: &str) -> Option<String> { let v: serde_json::Value = serde_json::from_str(s).ok()?; if v["draft"] == true || v["prerelease"] == true || !v["assets"].as_array()?.iter().any(|a| a["name"] == "PlayIsland.exe") { return None; } newer(v["tag_name"].as_str()?, ours) }
const DAY: f64 = 86400.0;
/// how long until the next look, in s. A clock that was set back does not put it off for longer than a day
fn until_next(last: f64, now: f64) -> f64 { if last > now { 0.0 } else { (last + DAY - now).max(0.0) } }
fn update_file() -> std::path::PathBuf { data_dir().join("cache").join("update.json") }
fn note_update(k: &str, v: serde_json::Value) { let mut j = read_json(&update_file()).filter(|j| j.is_object()).unwrap_or(serde_json::json!({})); j[k] = v; let _ = std::fs::create_dir_all(data_dir().join("cache")); let _ = std::fs::write(update_file(), j.to_string()); }
/// this version was shown: it is not shown a second time
pub fn update_told(v: &str) { note_update("told", v.into()); }
/// once a day at most GitHub is asked for a newer version. Nothing is downloaded. Without an answer nothing is said, and the next try is a day later
pub fn updates() { small_thread("updates", || { std::thread::sleep(Duration::from_secs(60)); loop {
    let last = read_json(&update_file()).and_then(|j| j["at"].as_f64()).unwrap_or(0.0); let wait = until_next(last, unix());
    // looks again every hour: a PC that slept does not count the time, and the switch in Settings can change
    if wait > 0.0 || read_json(&data_dir().join("style.json")).map_or(false, |s| s["updateCheck"] == false) { std::thread::sleep(Duration::from_secs_f64(wait.clamp(60.0, 3600.0))); continue; }
    note_update("at", unix().into()); let got = http("https://api.github.com/repos/lamjs06/PlayIsland/releases/latest"); let told = read_json(&update_file()).and_then(|j| j["told"].as_str().map(String::from));
    match got { Ok(s) => match release(&s, env!("CARGO_PKG_VERSION")) { Some(v) => { log(&format!("updates: {v} is out")); if told.as_deref() != Some(&v) { send(Ev::Newer(v)); } } None => log("updates: this is the latest version") }, Err(_) => log("updates: no answer, next try tomorrow") }
} }); }
pub fn calendar_on() -> bool { data_dir().join("calendar.txt").exists() || data_dir().join("calendar.ics").exists() }
/// calendar.txt holds the private Google link; it stays in that file and is never logged
pub fn calendar() {
    small_thread("calendar", || { let _ = AGAIN.set(std::thread::current()); let mut bad = false; loop {
        if !calendar_on() { std::thread::park(); continue; }
        let t = std::fs::read_to_string(data_dir().join("calendar.txt")).ok().map(|s| s.trim_start_matches('\u{feff}').trim().to_string()).filter(|s| s.starts_with("https://")).and_then(|u| http(&u).ok()).or_else(|| std::fs::read_to_string(data_dir().join("calendar.ics")).ok());
        if t.is_some() == bad { log(if t.is_some() { "calendar: it answers again" } else { "calendar: no answer, tried again every 2 minutes" }); bad = t.is_none(); }
        if let Some(t) = &t { let off = local_offset(); let now = unix() as i64 + off; let day = now - now.rem_euclid(86400); send(Ev::Events(ics(t, day - 62 * 86400, day + 366 * 86400, off))); }
        std::thread::park_timeout(Duration::from_secs(if t.is_some() { 900 } else { 120 }));
    } });
}
static AGAIN: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
/// Settings changed: the link may be new
pub fn calendar_again() { if let Some(t) = AGAIN.get() { t.unpark(); } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn finds_a_newer_version() {
        for (t, o, w) in [("v2.1.2", "2.1.1", Some("2.1.2")), ("v2.1.1", "2.1.1", None), ("v2.1.0", "2.1.1", None), ("2.10.0", "2.9.9", Some("2.10.0")), ("v3.0", "2.1.1", Some("3.0")), ("v2.2.0-beta", "2.1.1", None), ("", "2.1.1", None), ("latest", "2.1.1", None), ("v99999999999.0.0", "2.1.1", None)] { assert_eq!(newer(t, o).as_deref(), w, "{t}"); } assert_eq!(newer("v0.0.1", env!("CARGO_PKG_VERSION")), None);
        let j = |tag: &str, file: &str, more: &str| format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"{file}"}}]{more}}}"#); assert_eq!(release(&j("v9.0.0", "PlayIsland.exe", ""), "2.1.1").as_deref(), Some("9.0.0")); assert_eq!(release(&j("v9.0.0", "notes.txt", ""), "2.1.1"), None, "nothing to download"); assert_eq!(release(&j("v9.0.0", "PlayIsland.exe", r#","draft":true"#), "2.1.1"), None);
        for bad in ["", "null", "[]", "<html>", r#"{"message":"API rate limit exceeded"}"#, r#"{"tag_name":7,"assets":[]}"#] { assert_eq!(release(bad, "2.1.1"), None, "{bad}"); }
    }
    /// asks the real GitHub: cargo test real_release -- --ignored --nocapture
    #[test] #[ignore] fn real_release() { let s = http("https://api.github.com/repos/lamjs06/PlayIsland/releases/latest").expect("no answer"); let v = release(&s, "2.0.0"); println!("newer than 2.0.0: {v:?}, newer than ours: {:?}", release(&s, env!("CARGO_PKG_VERSION"))); assert!(v.is_some()); }
    #[test] fn asks_once_a_day() { assert_eq!(until_next(0.0, 1e9), 0.0); assert_eq!(until_next(1e9, 1e9 + 10.0), DAY - 10.0); assert_eq!(until_next(1e9, 1e9 + DAY + 1.0), 0.0); assert_eq!(until_next(2e9, 1e9), 0.0, "the clock was wrong"); }
    #[test] fn reads_events() {
        let d = days(2026, 12, 22) * 86400; let c = "BEGIN:VEVENT\r\nDTSTART:20261222T020000Z\r\nDTEND:20261222T030000Z\r\nSUMMARY:Long na\r\n me\\, ok\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;TZID=Asia/Kuala_Lumpur:20261201T090000\r\nDTEND;TZID=Asia/Kuala_Lumpur:20261201T093000\r\nRRULE:FREQ=WEEKLY;BYDAY=TU,TH\r\nDESCRIPTION:Join https://meet.goo\r\n gle.com/abc-defg-hij\\nBye\r\nSUMMARY:Class\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261222\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20261201T010000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nSUMMARY:Over\r\nEND:VEVENT";
        let e = ics(c, d, d + 86400, 28800); assert_eq!(e.iter().map(|x| (x.start - d, x.title.as_str(), x.all_day)).collect::<Vec<_>>(), [(0, "Holiday", true), (32400, "Class", false), (36000, "Long name, ok", false)]); assert_eq!(e.iter().map(|x| x.link.as_deref()).collect::<Vec<_>>(), [None, Some("https://meet.google.com/abc-defg-hij"), None]);
    }
}
