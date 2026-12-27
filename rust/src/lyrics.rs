//! Synced lyrics. Same order as the old app: Better Lyrics, NetEase, LRCLIB. Word times are kept when the source has them.
use crate::{model::Line, util::*};
use serde_json::{json, Value};
fn secs(s: &str) -> Option<f64> { let mut t = 0.0; for p in s.trim_end_matches('s').split(':') { t = t * 60.0 + p.parse::<f64>().ok()?; } Some(t) }
fn attr<'a>(tag: &'a str, k: &str) -> Option<&'a str> { let p = format!(" {k}=\""); let i = tag.find(&p)? + p.len(); tag[i..].split('"').next() }
fn unesc(s: &str) -> String { s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#39;", "'").replace("&amp;", "&") }
pub fn ttml(x: &str) -> Vec<Line> {
    let mut out = vec![];
    for p in x.split("<p ").skip(1) {
        let Some((tag, rest)) = p.split_once('>') else { continue }; let tag = format!(" {tag}"); let body = rest.split("</p>").next().unwrap_or("");
        let (Some(t), end) = (attr(&tag, "begin").and_then(secs), attr(&tag, "end").and_then(secs)) else { continue };
        let (mut text, mut words, mut bg, mut depth, mut cur) = (String::new(), vec![], None, 0, None);
        for (i, part) in body.split('<').enumerate() {
            let (tg, tx) = if i == 0 { ("", part) } else { part.split_once('>').unwrap_or((part, "")) };
            if tg.starts_with("span") { depth += 1; let a = format!(" {}", &tg[4..]); if a.contains("role=\"x-bg\"") && bg.is_none() { bg = Some(depth); } cur = attr(&a, "begin").and_then(secs).zip(attr(&a, "end").and_then(secs)); }
            else if tg.starts_with("/span") { if bg == Some(depth) { bg = None; } depth -= 1; cur = None; }
            if bg.is_some() || tx.is_empty() { continue; }
            let tx = unesc(tx).replace(['\n', '\r'], " "); let at = text.encode_utf16().count() as u32; text += &tx;
            if let Some((a, b)) = cur { let n = tx.encode_utf16().count() as u32; if n > 0 { words.push((a, b, at, n)); } }
        }
        let cut = text.trim_end().len(); text.truncate(cut); let n = text.encode_utf16().count() as u32; words.retain(|w: &(f64, f64, u32, u32)| w.2 < n);
        for w in &mut words { w.3 = w.3.min(n - w.2); }
        out.push(Line { t, end: end.unwrap_or(t + 4.0), text, words });
    }
    out
}
pub fn lrc(x: &str) -> Vec<Line> {
    let mut o: Vec<Line> = vec![];
    for l in x.lines() {
        let (mut rest, mut ts) = (l.trim(), vec![]);
        while let Some(r) = rest.strip_prefix('[') { let Some((a, b)) = r.split_once(']') else { break }; if let Some(t) = a.contains(':').then(|| secs(a)).flatten() { ts.push(t); } rest = b.trim_start(); }
        for t in ts { o.push(Line { t, text: rest.trim().into(), ..Default::default() }); }
    }
    o.sort_by(|a, b| a.t.total_cmp(&b.t)); for i in 0..o.len() { o[i].end = o.get(i + 1).map_or(o[i].t + 5.0, |n| n.t); } o
}
/// NetEase puts credits ("name : person") on top
fn drop_credits(x: &str) -> String { x.lines().filter(|l| { let t = l.rsplit(']').next().unwrap_or("").trim(); !t.split_once([':', '：']).map_or(false, |(a, _)| (2..=17).contains(&a.chars().count()) && a.ends_with(' ')) }).collect::<Vec<_>>().join("\n") }
fn cjk(s: &str) -> bool { s.chars().any(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}')) }
fn lang_ok(song: &str, l: &[Line]) -> bool { if !cjk(song) { return true; } let t: Vec<_> = l.iter().filter(|x| !x.text.is_empty()).collect(); !t.is_empty() && t.iter().filter(|x| cjk(&x.text)).count() * 2 >= t.len() }
fn simp(s: &str) -> String {
    use windows::Win32::Globalization::*; let w: Vec<u16> = s.encode_utf16().collect(); if w.is_empty() { return String::new(); } let mut o = vec![0u16; w.len() * 2];
    let n = unsafe { LCMapStringEx(windows::core::w!("zh-CN"), LCMAP_SIMPLIFIED_CHINESE | LCMAP_LOWERCASE, &w, Some(&mut o), None, None, windows::Win32::Foundation::LPARAM(0)) }; String::from_utf16_lossy(&o[..n.max(0) as usize])
}
pub fn bare(t: &str) -> &str { let i = t.char_indices().find(|&(i, c)| i > 0 && ("〈《「【(（[|".contains(c) || ("-–—".contains(c) && (t[..i].ends_with(' ') || !t.is_ascii())))).map_or(t.len(), |x| x.0); let b = t[..i].trim(); if b.is_empty() { t } else { b } }
fn key_file(k: &str) -> std::path::PathBuf { let mut h = 0xcbf29ce484222325u64; for b in k.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); } data_dir().join("lyrics").join(format!("w1-{h:016x}.json")) }
/// The lines as the pill shows them, with the way each one rolls. `w`: how wide a text is there, in heights of the pill
pub fn pill(l: &[Line], w: impl Fn(&str) -> f32) -> crate::model::Sung {
    use crate::{model::SungLine, views::{SING, SING_PAD}}; let mut v: Vec<SungLine> = vec![];
    for (i, k) in l.iter().enumerate() {
        let text = if k.words.is_empty() { k.text.split_whitespace().collect::<Vec<_>>().join(" ") } else { k.text.clone() }; if text.trim().is_empty() { continue; }
        // the next words, and when this line is over: known from its words or its own end, else guessed from how long it is
        let next = l[i + 1..].iter().find(|n| !n.text.trim().is_empty()).map_or(f64::INFINITY, |n| n.t); let stop = l.get(i + 1).map_or(next, |n| n.t); let guess = 1.2 + text.chars().map(|c| if c as u32 >= 0x2E80 { 0.38 } else { 0.15 }).sum::<f64>(); let most = stop.min(k.end.max(k.t)) - k.t;
        let end = k.words.last().map_or(k.t + if k.end < stop - 0.05 { most } else if most <= guess * 1.6 { most * 0.92 } else { guess }, |x| x.1).max(k.t + 0.2); let all = w(&text);
        // the place in the text that is sung: at the start of each word where the source knows the words, else evenly over the line
        let mut at: Vec<(f64, f32)> = if k.words.is_empty() { vec![(k.t, 0.0)] } else { let u: Vec<u16> = text.encode_utf16().collect(); k.words.iter().map(|x| (x.0, w(&String::from_utf16_lossy(&u[..(x.2 as usize).min(u.len())])))).collect() }; at.push((end, all)); at.sort_by(|a, b| a.0.total_cmp(&b.0));
        // a short pause keeps the line; in a long one nobody sings, and the pill is the usual one until just before the next words
        let until = if next - (end + 2.0) >= 4.0 { end + 2.0 } else { next }; let from = if v.last().map_or(true, |p| p.until < k.t - 0.5) { k.t - 0.5 } else { k.t }; v.push(SungLine { from, t: k.t, until, text, w: all, at });
    }
    crate::model::Sung { w: v.iter().map(|x| x.w).fold(0.0, f32::max).min(SING - SING_PAD), lines: v }
}
#[cfg(test)]
#[test] fn long_lines_roll_with_the_song() {
    use crate::views::{SING, SING_PAD}; let l = |t: f64, end: f64, s: &str| Line { t, end, text: s.into(), words: vec![] }; let w = |s: &str| s.chars().count() as f32 * 0.21; let room = SING - SING_PAD; let long = "This all or nothing way of loving got me sleeping without you";
    let p = pill(&[l(10.0, 14.0, long), l(14.0, 15.0, " two   words "), l(15.0, 40.0, ""), l(40.0, 45.0, "again")], w); assert_eq!(p.lines.len(), 3, "an empty line is no line"); assert_eq!((p.w, p.lines[1].text.as_str()), (room, "two words")); let a = &p.lines[0]; assert_eq!(a.text, long, "nothing is cut off");
    // starts at its beginning, never goes back, the sung place is always in view, and its end is there before the next line comes
    let mut was = 0.0; for i in 0..=400 { let s = 9.5 + i as f64 * 4.5 / 400.0; let r = a.roll(s, room); assert!(r >= was, "goes back"); assert!(r - was < 0.2, "jumps"); let x = a.sung_to(s); assert!(x >= r - 0.001 && x <= r + room + 0.001, "{s}: sung {x}, shown from {r}"); was = r; } assert_eq!(a.roll(10.2, room), 0.0); assert!((a.roll(13.5, room) - (a.w - room)).abs() < 0.001, "all of it was shown"); assert_eq!(p.lines[1].roll(14.9, room), 0.0, "a short line stands");
    assert!(p.lines[1].until < 25.0 && (p.lines[2].from - 39.5).abs() < 0.01 && p.lines[2].until < 60.0, "a long break: the usual pill"); let p = pill(&[l(1.0, 3.0, "one"), l(3.0, 4.0, ""), l(4.0, 6.0, "two")], w); assert_eq!((p.lines[0].until, p.lines[1].from), (4.0, 4.0), "a short pause keeps the line");
    // with the times of the words it goes by them, not evenly
    let k = Line { t: 0.0, end: 10.0, text: long.into(), words: vec![(0.0, 0.5, 0, 4), (0.5, 1.0, 5, 3), (8.0, 9.0, 27, 6), (9.0, 10.0, 41, 8)] }; let p = pill(&[k], w); assert!((p.lines[0].sung_to(8.0) - w(&long[..27])).abs() < 0.01); assert!((p.lines[0].sung_to(9.0) - w(&long[..41])).abs() < 0.01); assert!(pill(&[], w).lines.is_empty());
    for bad in [l(5.0, 2.0, "end before start"), l(-3.0, f64::MAX, "x"), Line { words: vec![(3.0, 2.0, 900, 5)], ..l(0.0, 1.0, "短") }] { let p = pill(&[bad], w); for s in [-9.0, 0.0, 3.0, 1e6] { assert!(p.lines[0].roll(s, room).is_finite()); } }
}
fn to_json(l: &[Line]) -> Value { json!(l.iter().map(|l| json!([l.t, l.end, l.text, l.words.iter().map(|w| json!([w.0, w.1, w.2, w.3])).collect::<Vec<_>>()])).collect::<Vec<_>>()) }
fn from_json(v: &Value) -> Vec<Line> { v.as_array().map_or(vec![], |a| a.iter().map(|l| Line { t: l[0].as_f64().unwrap_or(0.0), end: l[1].as_f64().unwrap_or(0.0), text: l[2].as_str().unwrap_or("").into(), words: l[3].as_array().map_or(vec![], |w| w.iter().map(|w| (w[0].as_f64().unwrap_or(0.0), w[1].as_f64().unwrap_or(0.0), w[2].as_u64().unwrap_or(0) as u32, w[3].as_u64().unwrap_or(0) as u32)).collect()) }).collect()) }
/// blocking; runs on the media thread's helper
pub fn find(title: &str, artist: &str, album: &str, len: f64) -> Vec<Line> {
    let f = key_file(&format!("{title}|{artist}")); if let Some(v) = read_json(&f) { return from_json(&v); }
    let (mut net_ok, song) = (true, format!("{title}{artist}")); let good = |l: Vec<Line>| (!l.is_empty() && lang_ok(&song, &l)).then_some(l);
    let r = lookup(bare(title), artist, album, len, &good, &mut net_ok);
    if r.is_some() || net_ok { let _ = std::fs::create_dir_all(data_dir().join("lyrics")); let _ = std::fs::write(&f, to_json(r.as_deref().unwrap_or(&[])).to_string()); }   // a miss is kept too, a network error is not
    log(&format!("lyrics: {}", r.as_ref().map_or("none".into(), |l| format!("{} lines, {} timed words", l.len(), l.iter().map(|x| x.words.len()).sum::<usize>())))); r.unwrap_or_default()
}
fn lookup(t: &str, a: &str, b: &str, len: f64, good: &dyn Fn(Vec<Line>) -> Option<Vec<Line>>, net_ok: &mut bool) -> Option<Vec<Line>> {
    let get = |u: String| http(&u).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()); let d = if len > 0.0 { format!("&d={len:.0}") } else { String::new() };
    if let Some(v) = get(format!("https://lyrics-api.boidu.dev/getLyrics?s={}&a={}{d}", url(t), url(a))) { if let Some(l) = v["ttml"].as_str().and_then(|x| good(ttml(x))) { return Some(l); } }
    let want = simp(t);
    if let Some(v) = get(format!("https://music.163.com/api/search/get?s={}&type=1&limit=10", url(&simp(&format!("{t} {a}"))))) {
        let hit = v["result"]["songs"].as_array().and_then(|s| s.iter().find(|s| simp(s["name"].as_str().unwrap_or("")).starts_with(&want) && (len <= 0.0 || (s["duration"].as_f64().unwrap_or(0.0) / 1000.0 - len).abs() < 4.0)).cloned());
        if let Some(id) = hit.and_then(|h| h["id"].as_i64()) { if let Some(l) = get(format!("https://music.163.com/api/song/lyric?id={id}&lv=1")).and_then(|v| v["lrc"]["lyric"].as_str().and_then(|x| good(lrc(&drop_credits(x))))) { return Some(l); } }
    }
    let base = "https://lrclib.net/api"; let mut q = vec![format!("{base}/search?track_name={}&artist_name={}", url(t), url(a)), format!("{base}/search?track_name={}", url(t))];
    if !b.is_empty() && len > 0.0 { q.insert(0, format!("{base}/get?track_name={}&artist_name={}&album_name={}&duration={len:.0}", url(t), url(a), url(b))); }
    let last = q.len() - 1;
    for (i, u) in q.into_iter().enumerate() { match http(&u) {
        Ok(s) => { let v: Value = serde_json::from_str(&s).unwrap_or_default(); let one = [v.clone()]; let c = v.as_array().map_or(&one[..], |a| a); for s in c { if i == last && len > 0.0 && (s["duration"].as_f64().unwrap_or(0.0) - len).abs() >= 4.0 { continue; } if let Some(l) = s["syncedLyrics"].as_str().and_then(|x| good(lrc(x))) { return Some(l); } } }
        Err(Some(404)) => {} Err(_) => *net_ok = false,
    } }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ttml_keeps_word_times_and_drops_background() {
        let l = ttml(r#"<tt><body><p begin="1:02.5" end="1:05"><span begin="1:02.5" end="1:03">Don&apos;t </span><span begin="1:03" end="1:04">stop</span><span ttm:role="x-bg"><span begin="1:04" end="1:05">(oh)</span></span></p></body></tt>"#);
        assert_eq!(l.len(), 1); assert_eq!((l[0].t, l[0].text.as_str()), (62.5, "Don't stop")); assert_eq!(l[0].words, vec![(62.5, 63.0, 0, 6), (63.0, 64.0, 6, 4)]);
    }
    #[test] fn lrc_sorts_and_repeats() { let l = lrc("[ar:x]\n[00:10.00][00:02.00]Hi\n[00:05.5]You"); assert_eq!(l.iter().map(|x| (x.t, x.text.as_str())).collect::<Vec<_>>(), [(2.0, "Hi"), (5.5, "You"), (10.0, "Hi")]); assert_eq!(l[0].end, 5.5); }
    #[test] fn bare_titles() { assert_eq!(bare("Song (Official Video)"), "Song"); assert_eq!(bare("Anti-Hero"), "Anti-Hero"); assert_eq!(bare("Song - Remastered"), "Song"); }
    #[test] fn cache_round_trip() { let l = vec![Line { t: 1.0, end: 2.0, text: "a b".into(), words: vec![(1.0, 1.5, 0, 2)] }]; assert_eq!(from_json(&to_json(&l)), l); }
}
