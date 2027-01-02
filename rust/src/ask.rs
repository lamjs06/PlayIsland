//! Asking the way the Mac asks Siri: pull the island down and write, or press the microphone and speak to the glass ball; a pill thinks; then the
//! answer drops out of the island as a tall card of glass with small cards on it, and the island is small again. `brain.rs` finds the answer.
//! Sizes and times are measured from recordings of a Mac.
use crate::{brain::{self, Card}, drop::smooth, gfx::*, lang::tr, model::*, quick::out, views::*};
/// the pill that thinks
pub const THINK: (f32, f32, f32) = (7.1, 2.3, 1.15);
/// the card: its width and height, how far below the top of the island it hangs, the room of its head and its foot, the edge beside a small card
const WIDE: f32 = 11.4; const TALL: f32 = 16.4; pub const DOWN: f32 = 2.05; const HEAD: f32 = 2.3; const FOOT: f32 = 1.75; const SIDE: f32 = 0.41; const GAP: f32 = 0.45;
pub const TEXT: f32 = 0.43; const LINE: f32 = 0.54;
/// the card has the height of the one on the Mac, or what the screen has below the island
pub fn tall(screen: f32, u: f32, top: f32) -> f32 { ((screen - top) / u - DOWN - 0.5).clamp(7.0, TALL) }
pub fn card(m: &Model) -> (f32, f32) { (WIDE, if m.x.ask.tall > 0.0 { m.x.ask.tall } else { TALL }) }
fn high(c: &Card) -> f32 { match c { Card::Weather { .. } | Card::Time { .. } => 2.84, Card::Place { .. } => (WIDE - 2.0 * SIDE) * brain::MAP.1 / brain::MAP.0, Card::Remind { .. } => 2.53 } }
/// the words of the card
fn words(m: &Model) -> &str { let a = &m.x.ask; if a.why.is_empty() { &a.out } else { tr(a.why) } }
/// how large the text is and how high, in P: smaller only when a long one would meet the foot.
/// The height is what DirectWrite needs, not a multiple of LINE: one line of Segoe UI is taller than LINE.
pub fn text(p: &Pen, m: &Model, u: f32) -> (f32, f32) {
    let s = words(m); if s.is_empty() { return (TEXT, 0.0); } let room = (card(m).1 - HEAD - FOOT - m.x.ask.cards.iter().map(|c| high(c) + GAP).sum::<f32>()).max(LINE); let wide = (WIDE - 1.6) * u;
    let fits = |z: f32| p.g.fits(s, Fam::Text, z * u, 600, wide, room * u);
    let mut z = TEXT; while z > 0.3 && !fits(z) { z -= 0.02; }
    let h = p.g.layout(s, Fam::Text, z * u, 600, wide, true).map(|l| layout_h(&l) / u).unwrap_or(room);
    (z, h.max(LINE).min(room))
}
/// how far down the words and the small cards reach, in P: below that the glass gets lighter
pub fn filled(p: &Pen, m: &Model, u: f32) -> f32 { HEAD + text(p, m, u).1 + m.x.ask.cards.iter().map(|c| high(c) + GAP).sum::<f32>() * 0.85 + 0.3 }
/// the squares of the map as one picture
pub fn map(g: &Gfx, cards: &[Card]) -> Option<Bmp> {
    let t = cards.iter().find_map(|c| if let Card::Place { tiles, .. } = c { Some(tiles) } else { None }).filter(|t| !t.is_empty())?; let c = g.ctx().ok()?; let b = g.target(&c, brain::MAP.0 as u32, brain::MAP.1 as u32).ok()?; let v: Vec<_> = t.iter().filter_map(|t| Some((t.0, t.1, g.decode(&c, &t.2, None).ok()?))).collect();
    unsafe { c.SetTarget(&b); c.BeginDraw(); c.Clear(Some(&windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { r: 0.85, g: 0.87, b: 0.88, a: 1.0 })); } { let p = Pen::new(g, &c); for (x, y, b) in &v { p.image(b, r(*x, *y, 256.0, 256.0), 0.0, 1.0); } } unsafe { let ok = c.EndDraw(None, None).is_ok(); c.SetTarget(None); ok.then_some(b) }
}
/// `past`: questions and answers of this card, so a second question can lean on the first
pub fn prompt(past: &[(String, String)], q: &str) -> String { if past.is_empty() { return q.into(); } let mut s = String::from("Earlier in this conversation:\n"); for (a, b) in past.iter().rev().take(4).rev() { s += &format!("Question: {a}\nAnswer: {b}\n"); } s + "\nNow answer this: " + q }
impl Ui<'_, '_> {
    /// the field that follows the hand: a question, or a quick note
    pub(crate) fn pull_page(&mut self, q: R, note: bool) {
        let (u, m, p) = (self.u, self.m, self.p); let a = smooth(0.3, 0.9, out(m)); if a <= 0.0 { return; } let pulled = m.pull.is_some(); let hint = tr(if !m.x.mute_why.is_empty() { m.x.mute_why } else if note { "Quick note" } else { "Ask anything" });
        // the words grow with the field
        let k = 0.59 * (q.h / u / crate::quick::OPEN.1).clamp(0.66, 1.0); let pad = ((q.h - 1.42 * k * u) / 2.0).clamp(0.08 * u, (crate::quick::OPEN.1 - 1.42 * 0.59) / 2.0 * u); let f = r(q.x + 1.2 * u, q.y + pad, q.w - 3.2 * u, q.h - 2.0 * pad); let mut hits = vec![]; let e = if note { m.x.quick.clone() } else { m.x.ask.q.clone() }; let hover = self.hover;
        // out of a blur while the hand still pulls
        p.layer(q, q.h / 2.0, a, || p.blurred((1.0 - a) * 0.25 * u, |p| { let mut ui = Ui { page: None, p, m, u, hits: &mut hits, hover, note: None, age: 9999.0 }; ui.field(&e, f, k, hint, (m.x.typing || pulled).then_some(WHITE), 0.0, Act::Field); p.icon(0xE720, q.x + q.w - 1.14 * u, q.cy(), 1.27 * k * u, WHITE.a(if hover == Some(Act::Mic) { 1.0 } else { 0.88 })); }));
        if !pulled { self.hits.extend(hits); self.hit(r(q.x + q.w - 2.1 * u, q.y, 2.1 * u, q.h), Act::Mic); }
    }
    /// dots that run round, the biggest in front, and below the word what you asked
    pub(crate) fn think_page(&mut self, q: R) {
        let (u, m, p) = (self.u, self.m, self.p); let (x, cy) = (q.x + 1.25 * u, q.cy()); let s = m.now as f32 - m.x.ask.since as f32; let turn = m.now as f32 / 1.15;
        for i in 0..8 { let at = i as f32 / 8.0; let k = (at - turn).rem_euclid(1.0); let come = smooth(0.03 * i as f32, 0.03 * i as f32 + 0.2, s); let t = std::f32::consts::TAU * at; p.dot(x + 0.44 * u * t.cos(), cy + 0.44 * u * t.sin(), (0.045 + 0.095 * k * k) * u * come, WHITE.a(0.55 + 0.45 * k)); }
        // each word comes out of a blur, one after the other
        let word = |s_: &str, x: f32, y: f32, w: f32, k: f32, wt: i32, c: C, at: f32| { let t = smooth(at, at + 0.22, s); if t > 0.0 { p.layer(q, q.h / 2.0, t, || p.blurred((1.0 - t) * 0.25 * u, |p| p.text(s_, r(x, y - k * u, w, 2.0 * k * u), Fam::Text, k * u, wt, Al::L, c))); } };
        let (tx, tw) = (q.x + 2.25 * u, q.w - 2.95 * u); let asked = m.x.ask.said.replace('\n', " "); let y = if asked.is_empty() { cy } else { cy - 0.27 * u }; word(tr("Thinking"), tx, y, tw, 0.5, 600, WHITE, 0.12); if !asked.is_empty() { word(&asked, tx, cy + 0.34 * u, tw, 0.38, 500, WHITE.a(0.6), 0.26); }
    }
    /// the answer. `a`: how much of it is there while the card comes out of the island
    pub(crate) fn answer_card(&mut self, q: R, a: f32) {
        let (u, m) = (self.u, self.m); let k = &m.x.ask; let p = self.p; let e = 0.95 * u; let (z, h) = text(p, m, u); let set_up = k.why == brain::NOBODY; let mut y = q.y + (HEAD + h) * u; let mut places = vec![];
        for c in &k.cards { y += GAP * u; let b = r(q.x + SIDE * u, y, q.w - 2.0 * SIDE * u, high(c) * u); places.push(b); y += b.h; } let go = r(q.x + 0.8 * u, y + 0.5 * u, 4.4 * u, 1.2 * u);
        p.layer(q, 1.25 * u, a, || p.blurred((1.0 - a) * 0.3 * u, |p| {
            p.para(&k.said, r(q.x + 2.1 * u, q.y + 0.42 * u, q.w - 4.2 * u, 1.06 * u), Fam::Text, 0.37 * u, 500, Al::R, WHITE.a(0.55)); p.para(words(m), r(q.x + 0.8 * u, q.y + HEAD * u, q.w - 1.6 * u, (h + 0.1) * u), Fam::Text, z * u, 600, Al::L, if k.why.is_empty() || set_up { WHITE } else { C::rgb(0xFF6961) });
            for (c, b) in k.cards.iter().zip(&places) { small(p, m, c, *b, u); } if set_up { p.rr(go, go.h / 2.0, BLUE); p.text(tr("Open Settings"), go, Fam::Text, 0.42 * u, 600, Al::M, WHITE); }
        }));
        if a < 0.6 { return; } let (dark, d) = (C(0.16, 0.16, 0.18, 0.62), 0.53 * u); if set_up { self.hit(go, Act::AiSet); }
        for (i, (c, b)) in k.cards.iter().zip(&places).enumerate() { match c { Card::Place { .. } => { self.hit(r(b.x + b.w - 3.9 * u, b.y + b.h - 0.75 * u, 3.9 * u, 0.75 * u), Act::Osm); self.hit(*b, Act::CardGo(i)); } Card::Remind { .. } => self.hit(r(b.x, b.y, 1.7 * u, b.h), Act::CardGo(i)), _ => {} } }
        self.button(q.x + e, q.y + e, d, Act::Shut, 0xE711, dark, WHITE); if k.why.is_empty() { self.button(q.x + q.w - e, q.y + e, d, Act::ACopy, 0xE8C8, dark, WHITE); }
        self.button(q.x + e, q.y + q.h - e, d, Act::Mic, 0xE720, dark, WHITE); self.button(q.x + q.w - e, q.y + q.h - e, d, Act::Write, 0xE765, dark, WHITE);
    }
    /// what the ball has heard so far, below it
    pub(crate) fn heard(&self, cx: f32, y: f32) {
        let (u, m, p) = (self.u, self.m, self.p); let t = m.now - m.x.ask.since; let w = m.x.ask.words.trim(); let (s, c) = if w.is_empty() { if t < 0.5 { return; } (tr("Listening"), WHITE.a(0.7)) } else { (w, WHITE) }; let most = 9.6 * u;
        // the end of a long sentence stays in sight
        let mut s = s; while self.w(s, 0.42) > most { let Some(i) = s.find(' ').map(|i| i + 1).or(s.char_indices().nth(1).map(|c| c.0)).filter(|i| *i < s.len()) else { break }; s = &s[i..]; }
        let w = self.w(s, 0.42); let q = r(cx - w / 2.0 - 0.45 * u, y, w + 0.9 * u, 0.92 * u); p.rr(q, q.h / 2.0, C(0.05, 0.05, 0.06, 0.78)); p.rim(q, q.h / 2.0, 0.2); self.t(s, q.x + 0.45 * u, q.cy(), w + 4.0, 0.42, 600, Al::L, c);
    }
}
/// one small card: the weather, a clock, a map or a reminder, as Siri shows them
fn small(p: &Pen, m: &Model, c: &Card, q: R, u: f32) {
    let rad = 0.88 * u; let pad = 0.5 * u; let t = |s: &str, y: f32, k: f32, wt: i32, al: Al, c: C| p.text(s, r(q.x + pad, q.y + y * u - k * u, q.w - 2.0 * pad, 2.0 * k * u), Fam::Text, k * u, wt, al, c); let at = |code: u32, y: f32, k: f32| p.icon(code, q.x + q.w - pad - 0.5 * k * u, q.y + y * u, k * u, WHITE);
    let day = |d: i64, today: i64| match d - today { 0 => tr("Today").to_string(), 1 => tr("Tomorrow").to_string(), _ => { let (_, mo, n) = civil(d); format!("{} {}", crate::lang::day((d + 3).rem_euclid(7) as usize), crate::lang::date2(mo, n)) } };
    match c {
        Card::Weather { place, here, day: d } => {
            let (a, b) = match d.code { 0 | 1 => (0x2F7FD6, 0x67AEEF), 2 | 3 | 45 | 48 => (0x5B6E8C, 0x8495AE), 71..=77 | 85 | 86 => (0x6E86A8, 0xA3B5CC), _ => (0x3E4E77, 0x64779F) }; p.grad(q, rad, &[(0.0, C::rgb(a)), (1.0, C::rgb(b))], false);
            t(place, 0.86, 0.43, 600, Al::L, WHITE); if *here { let (x, y, k) = (q.x + pad + p.g.text_w(place, Fam::Text, 0.43 * u, 600) + 0.2 * u, q.y + 0.7 * u, 0.33 * u); if let Ok(g) = p.g.outline(&[(x + k, y), (x, y + 0.44 * k), (x + 0.46 * k, y + 0.54 * k), (x + 0.56 * k, y + k)]) { p.fill_shape(&g, WHITE); } }
            let hi = format!("{:.0}°", d.hi); t(&hi, 1.78, 0.92, 500, Al::L, WHITE); let w = p.g.text_w(&hi, Fam::Text, 0.92 * u, 500); p.text(&format!("{:.0}°", d.lo), r(q.x + pad + w + 0.3 * u, q.y + 0.86 * u, 3.0 * u, 1.84 * u), Fam::Text, 0.92 * u, 500, Al::L, WHITE.a(0.85));
            at(match d.code { 0 | 1 => 0xE706, 51.. => 0xEB42, _ => 0xE753 }, 0.8, 0.62); t(&if d.rain >= 20.0 { format!("{} {:.0}%", tr(crate::online::weather_text(d.code)), d.rain) } else { tr(crate::online::weather_text(d.code)).into() }, 1.6, 0.37, 600, Al::R, WHITE); t(&day(d.date, m.local().div_euclid(86400)), 2.12, 0.37, 600, Al::R, WHITE.a(0.8));
        }
        Card::Time { place, off } => {
            let n = m.unix + off; let h = n.rem_euclid(86400) / 3600; let light = (6..18).contains(&h); let (a, b) = if light { (0x2F7FD6, 0x67AEEF) } else { (0x1A2148, 0x3B4380) }; p.grad(q, rad, &[(0.0, C::rgb(a)), (1.0, C::rgb(b))], false);
            t(if place.is_empty() { tr("Here") } else { place }, 0.86, 0.43, 600, Al::L, WHITE); t(&format!("{h:02}:{:02}", n.rem_euclid(3600) / 60), 1.78, 0.92, 500, Al::L, WHITE); at(if light { 0xE706 } else { 0xE708 }, 0.8, 0.62); t(&day(n.div_euclid(86400), m.local().div_euclid(86400)), 1.6, 0.37, 600, Al::R, WHITE);
            let far = (off - m.off()) as f32 / 3600.0; if far != 0.0 && far.abs() <= 26.0 { t(&format!("{far:+} h"), 2.12, 0.37, 600, Al::R, WHITE.a(0.8)); }
        }
        Card::Place { name, sub, .. } => {
            p.rr(q, rad, C::rgb(0x3A4654)); if let Some(b) = &m.x.ask.map { p.image(b, q, rad, 1.0); } let (x, y) = (q.cx(), q.cy()); p.blurred(0.16 * u, |p| p.dot(x, y + 0.05 * u, 0.32 * u, BLACK.a(0.45))); p.dot(x, y, 0.3 * u, WHITE); p.dot(x, y, 0.21 * u, BLUE);
            p.grad(q, rad, &[(0.0, BLACK.a(0.0)), (0.52, BLACK.a(0.0)), (0.78, BLACK.a(0.62)), (1.0, BLACK.a(0.8))], false); let h = q.h / u; let cut = |s: &str, k: f32, wt: i32, w: f32| { let mut s = s.to_string(); while p.g.text_w(&s, Fam::Text, k * u, wt) > w && s.contains(", ") { s.truncate(s.rfind(", ").unwrap_or(0)); } s }; t(&cut(name, 0.43, 600, q.w - 2.0 * pad), h - 1.12, 0.43, 600, Al::L, WHITE); t(&cut(sub, 0.32, 500, q.w - 2.0 * pad - 3.4 * u), h - 0.56, 0.32, 500, Al::L, WHITE.a(0.75)); t("© OpenStreetMap", h - 0.56, 0.27, 500, Al::R, WHITE.a(0.75));
        }
        Card::Remind { text, at } => {
            p.rr(q, rad, C::rgb(0xF4F5FA)); t(tr("Reminders"), 0.62, 0.4, 700, Al::L, C::rgb(0x0A5BD3)); let (x, y) = (q.x + pad + 0.26 * u, q.y + 1.52 * u); p.ring(x, y, 0.24 * u, 0.045 * u, C::rgb(0x8A8A92)); let w = |s: &str, y: f32, k: f32, wt: i32, c: C| p.text(s, r(q.x + pad + 0.82 * u, q.y + y * u - k * u, q.w - 2.0 * pad - 0.82 * u, 2.0 * k * u), Fam::Text, k * u, wt, Al::L, c); w(text, 1.38, 0.42, 500, C::rgb(0x111114)); w(&crate::needs::when(at + m.off(), m.local()), 1.9, 0.36, 500, C::rgb(0x6C6C74));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// the card fits on every screen, a short answer is one line, and a long text with two small cards does not meet the foot
    #[test] fn the_card_stays_on_the_screen() { for (h, u, top) in [(1080.0, 32.0, 4.0), (720.0, 32.0, 4.0), (1080.0, 62.0, 8.0), (2160.0, 94.0, 13.0), (600.0, 32.0, 4.0), (800.0, 46.0, 7.0)] { let t = tall(h, u, top); assert!(top + (DOWN + t) * u <= h && t >= 7.0, "{h} {u}"); } assert_eq!(tall(1080.0, 32.0, 4.0), TALL);
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); } let g = Gfx::new().unwrap(); let c = g.ctx().unwrap(); let p = Pen::new(&g, &c); let mut m = Model::default();
        let need = |s: &str, z: f32, u: f32| g.layout(s, Fam::Text, z * u, 600, (WIDE - 1.6) * u, true).map(|l| layout_h(&l) / u).unwrap();
        m.x.ask.out = "Yes.".into(); let (z, one) = text(&p, &m, 32.0); let one_need = need("Yes.", z, 32.0);
        assert!(z == TEXT && one_need <= one + 0.001 && g.fits("Yes.", Fam::Text, z * 32.0, 600, (WIDE - 1.6) * 32.0, (one + 0.1) * 32.0) && HEAD + one + FOOT <= card(&m).1 + 0.01, "{z} {one} {one_need}");
        let mut lines = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default(); unsafe { g.layout("Yes.", Fam::Text, z * 32.0, 600, (WIDE - 1.6) * 32.0, true).unwrap().GetMetrics(&mut lines).unwrap(); } assert_eq!(lines.lineCount, 1);
        m.x.ask.out = "word ".repeat(90); m.x.ask.cards = vec![Card::Remind { text: "umbrella".into(), at: 0 }; 2]; let (z, h) = text(&p, &m, 32.0); let long = words(&m).to_string(); let long_need = need(&long, z, 32.0);
        assert!(long_need <= h + 0.001 && g.fits(&long, Fam::Text, z * 32.0, 600, (WIDE - 1.6) * 32.0, (h + 0.1) * 32.0) && HEAD + h + 2.0 * (2.53 + GAP) + FOOT <= TALL + 0.01, "{z} {h} {long_need}"); }
    #[test] fn a_second_question_knows_the_first() { assert_eq!(prompt(&[], "Hi"), "Hi"); let s = prompt(&[("How tall is it?".into(), "4,095 m".into())], "And in feet?"); assert!(s.contains("4,095 m") && s.ends_with("And in feet?")); }
}
