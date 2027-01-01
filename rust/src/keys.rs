//! Every choice that Settings saves must be read by the app. "Notch" in Settings did nothing for a whole version, because
//! only a test still knew the key (issue 10). This looks at the source of both.
use std::collections::BTreeSet;
/// what only Settings itself needs, and why
const OWN: &[(&str, &str)] = &[("look", "light or dark Settings window"), ("news", "which news were shown"), ("tour", "the welcome tour was shown"), ("wallFolders", "the folders of the wallpaper page"), ("wasStartup", "turns the start with Windows back on"), ("wasWinL", "turns Win + L back on"), ("calendarAt", "when the calendar was connected, shown in Settings")];
fn sources(dir: &str, end: &str) -> Vec<(String, String)> { let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir); let mut v: Vec<_> = std::fs::read_dir(d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(end)).map(|e| (e.file_name().to_string_lossy().to_string(), std::fs::read_to_string(e.path()).unwrap().replace("\r\n", "\n"))).collect(); v.sort(); v }
/// the source without its tests: an item after `#[test]` or `#[cfg(test)]` ends with its line, or with the next line that begins with "}"
fn without_tests(s: &str) -> String {
    let (mut out, mut skip, mut open) = (String::new(), false, false);
    for l in s.lines() {
        let t = l.trim_start(); if !skip && (t.starts_with("#[test]") || t.starts_with("#[cfg(test)]")) { skip = true; open = false; }
        if skip { let code = !t.starts_with("#[") || t.contains("fn ") || t.contains("mod "); if code { if !open && l.trim_end().ends_with('}') && !t.starts_with('}') || l.starts_with('}') { skip = false; } open = true; } continue; }
        out.push_str(l); out.push('\n');
    } out
}
/// the words in quotes right after `before`
fn after<'a>(s: &'a str, before: &str) -> Vec<&'a str> { s.match_indices(before).filter_map(|(i, _)| { let r = &s[i + before.len()..]; let w = &r[..r.find('"')?]; (!w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric())).then_some(w) }).collect() }
fn saved() -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    for (_, s) in sources("../installer", ".cs") {
        for (i, b) in s.match_indices("style[\"") { if let Some((k, r)) = s[i + b.len()..].split_once("\"]") { let r = r.trim_start(); if r.starts_with('=') && !r.starts_with("==") { v.insert(k.to_string()); } } }
        // the helpers that save what they are given, and the gestures
        for b in ["Pills(\"", "slide(\""] { v.extend(after(&s, b).into_iter().map(String::from)); }
        for l in s.lines().filter(|l| l.contains(" Act(")) { if let Some(k) = l.split(" Act(").nth(1).and_then(|r| r.split_once(", \"")).and_then(|r| r.1.split('"').next()) { v.insert(k.to_string()); } }
        v.extend(after(&s, "new[] { \"quick").into_iter().map(|k| format!("quick{k}")));
    } v
}
fn reads(all: &str, k: &str) -> bool { [format!("[\"{k}\"]"), format!("on(\"{k}\""), format!("get(\"{k}\")"), format!("=> \"{k}\""), format!("s(\"{k}\")"), format!("(&str, &str) = (\"{k}\"")].iter().any(|p| all.contains(p.as_str())) || all.lines().any(|l| l.contains(&format!("\"{k}\"")) && (l.contains(".has(") || l.contains("style"))) }
#[test] fn every_choice_in_settings_is_read_by_the_app() {
    let all: String = sources("src", ".rs").into_iter().filter(|f| f.0 != "keys.rs").map(|f| without_tests(&f.1)).collect(); let keys = saved(); println!("{} keys: {keys:?}", keys.len());
    assert!(keys.len() > 45 && ["shape", "notch", "islandHeight", "media", "quickPull", "duoAt", "box"].iter().all(|k| keys.contains(*k)), "the keys were not found: {keys:?}");
    let dead: Vec<_> = keys.iter().filter(|k| !reads(&all, k) && !OWN.iter().any(|o| o.0 == *k)).collect(); assert!(dead.is_empty(), "Settings saves these, but the app never reads them: {dead:?}");
    for (k, why) in OWN { assert!(keys.contains(*k) && !reads(&all, k), "{k} ({why}) does not belong in this list any more"); }
}
/// the fault of issue 10: a key that only tests know is not read
#[test] fn tests_do_not_count() {
    let s = without_tests("fn a(st: &V) { st[\"font\"] }\n#[cfg(test)]\nmod tests {\n    #[test] fn b() { st[\"shape\"]; }\n}\n#[test] fn c() { st[\"look\"]; }\nfn d() { st[\"box\"] }\n"); assert!(reads(&s, "font") && reads(&s, "box") && !reads(&s, "shape") && !reads(&s, "look"));
}
