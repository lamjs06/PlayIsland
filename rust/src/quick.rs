//! Quick access: what a right click, a swipe down and a long press on the pill open, and the row of pinned tools. All are chosen in Settings.
use crate::{gfx::*, model::*, signs, views::*};
use Act::*;
/// name (also in style.json), sign, what it does. No action = nothing happens
pub const ALL: [(&str, u32, Option<Act>); 21] = [("Timer", 0xE916, Some(Tab(View::TimerSet))), ("Quick note", 0xE70B, Some(Tab(View::Quick))), ("Notes", 0xE70B, Some(Tab(View::Notes))), ("Pinned tools", signs::SQUARES, Some(Tab(View::Row))), ("Screen recording", signs::RECORD, Some(Record)), ("Voice recording", 0xE720, Some(Voice)),
    ("Ask AI", signs::SPARK, Some(Tab(View::Ask))), ("Clipboard", 0xE8C8, Some(Tab(View::Clips))), ("Shelf", signs::TRAY, Some(Tab(View::Tray))), ("Calendar", 0xE787, Some(Tab(View::Calendar))), ("Reminder", 0xEA8F, Some(Tab(View::Remind))), ("Translate", 0xF2B7, Some(Tab(View::Trans))), ("Text Capture", signs::OCR, Some(Scan)), ("System Stats", signs::STATS, Some(Tab(View::Stats))),
    ("Home", 0xE80F, Some(Tab(View::Home))), ("Teleprompter", 0xE8E4, Some(Tab(View::Prompt))), ("KeyWipe", 0xE765, Some(Tab(View::Wipe))), ("Breather", signs::BREATHER, Some(Tab(View::Breathe))), ("Stay Awake", 0xE706, Some(Awake)), ("Lock", 0xE72E, Some(Lock)), ("Nothing", 0xE711, None)];
/// the three gestures: their key in style.json and what they do until you choose something else
pub const RIGHT: (&str, &str) = ("quickRight", "Timer");
pub const SWIPE: (&str, &str) = ("quickPull", "Ask AI");
pub const HOLD: (&str, &str) = ("quickHold", "Pinned tools");
pub const MOST: usize = 7;
pub fn find(n: &str) -> Option<usize> { ALL.iter().position(|a| a.0 == n) }
/// a tool that is switched off in Settings opens from nowhere
pub fn off(style: &serde_json::Value, i: usize) -> bool { let k = match ALL[i].0 { "Notes" | "Quick note" => "notes", "Reminder" => "reminders", "Translate" => "translate", "Text Capture" => "ocr", "System Stats" => "stats", "Teleprompter" => "teleprompter", "KeyWipe" => "keywipe", "Breather" => "breather", "Ask AI" => "ask", _ => return false }; style[k].as_bool() == Some(false) }
/// what a gesture does
pub fn chosen(style: &serde_json::Value, (key, first): (&str, &str)) -> Option<Act> { let i = style[key].as_str().and_then(find).or(find(first))?; ALL[i].2.filter(|_| !off(style, i)) }
/// pinned until you choose
const FIRST: [&str; MOST] = ["Timer", "Notes", "Screen recording", "Voice recording", "Calendar", "Translate", "Text Capture"];
/// the pinned tools. The row itself cannot be in the row
pub fn pins(style: &serde_json::Value) -> Vec<usize> {
    let mut v: Vec<usize> = (0..ALL.len()).filter(|i| { let (n, _, a) = ALL[*i]; a.is_some() && a != Some(Tab(View::Row)) && !off(style, *i) && style[format!("pin-{n}")].as_bool().unwrap_or(FIRST.contains(&n)) }).collect(); v.truncate(MOST); v
}
/// a hand that pulls the pill down this far, in P, has the whole field; it opens when it is let go after `OPENS`
pub const FAR: f32 = 2.4; pub const OPENS: f32 = 0.9;
/// how much of the field is out
pub fn out(m: &Model) -> f32 { m.pull.map_or(1.0, |d| (d / FAR).clamp(0.0, 1.0)) }
/// the open field, as on the Mac; while the hand pulls it is smaller
pub const OPEN: (f32, f32) = (14.3, 2.65); const PULLED: (f32, f32) = (9.4, 1.92); const LINE: f32 = 0.72;
/// it follows the hand: wide first, then down, and beyond the end it still gives a little, as on the Mac
pub fn note_size(m: &Model, s: &str) -> (f32, f32, f32) {
    if m.pull.is_none() { let lines = (em(s, 0.59) * 0.92 / (OPEN.0 - 3.3)).ceil().clamp(1.0, 4.0); return (OPEN.0, OPEN.1 + (lines - 1.0) * LINE, OPEN.1 / 2.0); } let (t, more) = (out(m), m.pull.map_or(0.0, |d| (d - FAR).max(0.0))); let more = more / (1.0 + 0.35 * more); let h = 1.0 + (PULLED.1 - 1.0) * t + 0.16 * more;
    (1.95 + (PULLED.0 - 1.95) * t.powf(0.75) + 0.5 * more, h, h / 2.0)
}
const D: f32 = 1.15; const G: f32 = 0.3;
pub fn size(m: &Model) -> (f32, f32, f32) { let n = m.x.pins.len().max(1) as f32; (2.0 * EDGE + n * D + (n - 1.0) * G, 2.0 * EDGE + D, 1.05) }
/// puts a quick note under the others
pub fn keep(notes: &mut crate::tools::Edit, s: &str) { let s = s.trim(); if s.is_empty() { return; } let end = notes.at == notes.s.len(); if !notes.s.is_empty() && !notes.s.ends_with('\n') { notes.s.push('\n'); } notes.s.push_str(s); if end { notes.at = notes.s.len(); } }
impl Ui<'_, '_> {
    /// a voice recording: the sound so far, the time, and the button that ends it
    pub(crate) fn memo_page(&mut self, q: R) {
        let (u, m, p) = (self.u, self.m, self.p); let cy = q.cy(); let (l, n) = crate::sound::levels(); let slots = crate::sound::KEPT; let x0 = q.x + 0.7 * u; let step = 0.127 * u;
        for i in 0..slots { let x = x0 + i as f32 * step; match l.get(i) { Some(v) => { let grow = if n > 0 && i + 1 == l.len() { 0.75 } else { 1.0 }; let h = (0.09 + 0.75 * v * grow) * u; p.rr(r(x, cy - h / 2.0, 0.07 * u, h), 0.035 * u, RED); } None => p.dot(x + 0.035 * u, cy, 0.028 * u, WHITE.a(0.4)) } }
        let bx = q.x + q.w - q.h / 2.0; self.label(&mmss(m.now - m.rec.unwrap_or(m.now)), bx - 0.8 * u, cy, 0.5, RED);
        let b = r(bx - 0.56 * u, cy - 0.56 * u, 1.12 * u, 1.12 * u); p.squeezed(b, m.jelly(b), || { p.ring(bx, cy, 0.53 * u, 0.055 * u, WHITE); let k = if self.hover == Some(Voice) { 0.27 } else { 0.25 } * u; p.rr(r(bx - k, cy - k, 2.0 * k, 2.0 * k), 0.09 * u, RED); }); self.hit(b, Voice);
    }
    pub(crate) fn row_page(&mut self, q: R) {
        let (u, m) = (self.u, self.m); if m.x.pins.is_empty() { return self.cap(q.inset(EDGE * u), Settings, 0, "+", (WHITE.a(0.18), WHITE)); }
        for (n, i) in m.x.pins.iter().enumerate() {
            let (_, sign, act) = ALL[*i]; let Some(act) = act else { continue }; let on = match act { Record => m.rec.is_some() && !m.voice, Voice => m.voice, Awake => m.awake.is_some(), Tab(View::TimerSet) => m.timing(), _ => false };
            self.button(q.x + (EDGE + D / 2.0 + n as f32 * (D + G)) * u, q.cy(), D / 2.0 * u, act, sign, if on { WHITE } else { WHITE.a(0.18) }, if on { if matches!(act, Record | Voice) { RED } else { C::rgb(0x0A84FF) } } else { WHITE });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*; use serde_json::json;
    #[test] fn gestures_have_a_first_choice_and_yours() {
        assert_eq!(chosen(&json!({}), RIGHT), Some(Tab(View::TimerSet))); assert_eq!(chosen(&json!({}), SWIPE), Some(Tab(View::Ask))); assert_eq!(chosen(&json!({ "quickPull": "Quick note" }), SWIPE), Some(Tab(View::Quick))); assert_eq!(chosen(&json!({}), HOLD), Some(Tab(View::Row)));
        assert_eq!(chosen(&json!({ "quickRight": "Voice recording" }), RIGHT), Some(Voice)); assert_eq!(chosen(&json!({ "quickRight": "Nothing" }), RIGHT), None); assert_eq!(chosen(&json!({ "ask": false }), SWIPE), None); assert!(!pins(&json!({ "notes": false })).contains(&find("Notes").unwrap())); assert_eq!(chosen(&json!({ "quickRight": "gone in a later version" }), RIGHT), Some(Tab(View::TimerSet)));
    }
    #[test] fn the_field_follows_the_hand() {
        let mut m = Model::default(); let mut at = |d: f32| { m.pull = Some(d); note_size(&m, "") }; assert_eq!(at(0.0), (1.95, 1.0, 0.5)); let v: Vec<_> = (0..40).map(|i| at(i as f32 * 0.1)).collect(); assert!(v.windows(2).all(|w| w[1].0 >= w[0].0 && w[1].1 >= w[0].1 && w[1].0 - w[0].0 < 1.0)); m.pull = None; assert_eq!(note_size(&m, ""), (OPEN.0, OPEN.1, OPEN.1 / 2.0)); assert!(note_size(&m, &"word ".repeat(30)).1 > OPEN.1 + 1.0);
        let mut n = crate::tools::Edit::default(); keep(&mut n, " milk "); keep(&mut n, "  "); keep(&mut n, "call Sam"); assert_eq!((n.s.as_str(), n.at), ("milk\ncall Sam", 13)); n.at = 2; keep(&mut n, "x"); assert_eq!(n.at, 2);
    }
    #[test] fn pins_are_what_you_switched_on() {
        assert!(FIRST.iter().all(|n| find(n).is_some())); let n = |v: Vec<usize>| v.into_iter().map(|i| ALL[i].0).collect::<Vec<_>>(); assert_eq!(n(pins(&json!({}))), FIRST);
        assert_eq!(n(pins(&json!({ "pin-Timer": false, "pin-Lock": true, "pin-Pinned tools": true, "pin-Nothing": true }))), ["Notes", "Screen recording", "Voice recording", "Calendar", "Translate", "Text Capture", "Lock"]); assert_eq!(pins(&json!({ "pin-Lock": true })).len(), MOST);
    }
}
