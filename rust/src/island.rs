//! One shape that morphs. Big pages use the springs of MOTION_SPEC.md (content out in 35 ms, empty box, content in over 65 ms;
//! closing goes through a 1.95P blob). Pills, messages and the lock use the timelines of the first PlayIsland.
//! Every change starts from the current size and speed.
use crate::{balls::Balls, drop::{smooth, Knob}, anim::{self, E::{self, Lin, Out, Pop}, K}, gfx::*, material, model::*, spring::*, views::*};
const BLOB: f32 = 1.95;
/// how strongly the clear glass of the newer pages bends at its edge
const STRONG: f32 = 1.6;
/// the smallest the island gets on its way: with the camera / microphone dot it must still go around it
fn blob(m: &Model) -> f64 { if m.notch { NOTCH as f64 } else if m.private.is_some() { 2.7 } else { BLOB as f64 } }
/// how wide a resting notch is: that of a MacBook
pub const NOTCH: f32 = 4.4;
/// the tab bar on its way out and back
const DRIP: Kind = Kind { response: 0.55, damping: 0.66 }; const FILM: Kind = Kind { response: 1.1, damping: 0.58 }; const SINK: Kind = Kind { response: 0.2, damping: 1.0 };
/// a running timeline: width, height, new content, old content
struct Flow { t: f64, w: Vec<K>, h: Vec<K>, fin: Vec<K>, fout: Vec<K>, shake: bool }
pub struct Island { /// where the glass lies behind the open page and its tab bar: place, corner, how much
    pub glass: [(R, f32, f32); 2], pub cur: View, prev: Option<View>, w: Spring, h: Spring, rad: Spring, fin: Fade, fout: Fade, tabs: Fade, /// the tab bar drips out of the island and sinks back into it; its drop of glass, and where the bar is now
    drip: Spring, pub tab: Knob, pub bar: R, pub held: bool, /// the film of the welcome tour: the bar drops later and slower
    pub film: bool, lift: Spring, /// how far the pointer is swallowed
    pub sip: Fade, /// the camera / microphone dot: how much of it, and its colour, also while it goes
    dot: Fade, dot_c: C, /// where the pointer is, from the middle of the resting pill, in P; the island leans toward it
    pub mouse: (f64, f64), lean: (Spring, Spring), /// how much of the glass ball is there, and how loud it is
    ball: Fade, loud: Spring, /// how far the answer has come out of the island, and where it is
    card: Spring, pub hung: R, then: Option<View>, flow: Option<Flow>, note: Option<Shown>, gone: Option<Shown>, scan: Scan, balls: Balls, /// when this view and the one before it came
    came: f64, went: f64, /// a swipe: the content slides this way
    pub slide: f32, /// the earbuds and the batteries have a tab, and how far the sign of the earbuds is out
    buds: bool, power: bool, pair: Spring, pub hits: Vec<Hit>, pub hover: Option<Act>, pub over: bool, pub shown: Fade, /// the lock screen while it waits: how far the pill stands beside the middle, as on the Mac, what runs, and how much of it shows
    shift: Spring, runs: Option<Rests>, idle: Fade }
/// the pill of the lock screen while it waits: what runs, or the padlock when nothing does
#[derive(Clone, Copy, PartialEq, Debug)]
enum Rests { Run(View), Pad(Pad) }
/// what Face ID does, as the island shows it: a ringing call takes the place of the search for a face, and only the result comes before it
fn looks(m: &Model) -> Scan { match m.scan.0 { Scan::Wait | Scan::Seen if m.on_lock() == Some(View::Call) => Scan::Rest, s => s } }
fn round(h: f64) -> f64 { (h / 2.0).min(1.05) }
/// the window the island needs, in P: the largest page or pill, the swing of its springs, what grows under the mouse, the balls beside it and the tab bar below
pub fn room(m: &Model) -> (f32, f32) {
    let (mut w, mut h) = (0f32, 0f32); for v in View::ALL { if *v == View::Enroll && m.enroll.is_none() { continue; } let z = v.size(m); let pill = !v.big() && !v.page() && !matches!(v, View::Idle | View::Lock | View::Enroll);
        w = w.max(z.0 * SWING + if v.big() { 0.0 } else { 0.8 } + if pill { 2.0 * crate::balls::SIDE } else { 0.0 }); h = h.max(z.1 * SWING + if v.tabs() { 1.9 * bar_zoom(m) } else { 0.6 }); }
    if m.x.sing { w = w.max(crate::views::SING * SWING + 0.8 + 2.0 * crate::balls::SIDE); }   // the lyrics of the next song can be longer
    let c = crate::ask::card(m); let c = (c.0, c.1 + crate::ask::DOWN); w = w.max(c.0 * SWING + 0.8); h = h.max(c.1 * 1.05 + 0.6);
    // a message can be as wide as an open one
    (w.max(View::Msg.size(m).0 * SWING + 0.8 + 2.0 * crate::balls::SIDE), h)
}
/// how much larger than its size a page is at the top of its swing, also when it was stopped half way
const SWING: f32 = 1.17;
pub fn bar_zoom(m: &Model) -> f32 { 1.0 + 0.7 * (m.x.zoom - 1.0) }
impl Island {
    pub fn new() -> Self { Island { glass: Default::default(), cur: View::Idle, prev: None, w: Spring::at(BLOB as f64), h: Spring::at(1.0), rad: Spring::at(0.5), fin: Fade::at(1.0), fout: Fade::at(0.0), tabs: Fade::at(0.0), drip: Spring::at(0.0), tab: Knob::at(0.0), bar: r(0.0, 0.0, 0.0, 0.0), held: false, film: false, lift: Spring::at(0.0), sip: Fade::at(0.0), dot: Fade::at(0.0), dot_c: GREEN, mouse: (0.0, 0.0), lean: (Spring::at(0.0), Spring::at(0.0)), ball: Fade::at(0.0), loud: Spring::at(0.0), card: Spring::at(0.0), hung: r(0.0, 0.0, 0.0, 0.0), then: None, flow: None, note: None, gone: None, scan: Scan::Rest, balls: Balls::default(), came: -9.0, went: -9.0, slide: 0.0, buds: false, power: false, pair: Spring::at(0.0), hits: vec![], hover: None, over: false, shown: Fade::at(1.0), shift: Spring::at(0.0), runs: None, idle: Fade::at(0.0) } }
    /// when the page that is open now came
    pub fn since(&self) -> f64 { self.came }
    pub fn busy_view(&self) -> View { self.then.unwrap_or(self.cur) }
    /// true when it starts to move
    pub fn go(&mut self, v: View, m: &Model) -> bool {
        if v == self.busy_view() {
            if v == View::Note { return self.message(m); } if v == View::Lock { return self.lock(m); }
            if self.then.is_none() && self.flow.is_none() { let z = v.size(m); let was = (self.w.to, self.h.to); self.size(z); return was != (self.w.to, self.h.to); } return false;
        }
        let was = self.cur;
        if self.then.is_none() { self.prev = Some(was); self.gone = if was == View::Note { self.note.take() } else { None }; }
        if v == View::Note { self.note = m.note.clone(); } if !v.tabs() { self.tabs.go(0.0, 35.0, 0.0); } self.cur = v; self.then = None; self.went = self.came; self.came = m.now;
        // the lock takes the island at once: whatever it showed is gone in 0.18 s
        if v == View::Lock {
            self.tabs.go(0.0, 35.0, 0.0); self.scan = Scan::Rest; let (w, h, f) = (View::Lock.size(m).0 as f64, 1.0, self.fin.x);
            self.play(vec![(180.0, w, Out)], vec![(180.0, h, Out)], vec![(0.0, 0.0, Lin), (180.0, 1.0, Lin)], vec![(0.0, f, Lin), (90.0, 0.0, Out)]); return true;
        }
        // the field of a quick note is pulled out by hand, and the glass ball grows out of it: springs, no timeline
        if v.siri() || was.siri() && !v.big() {
            self.flow = None; self.fout = Fade::at(if matches!(was, View::Orb | View::Answer) { 0.0 } else { self.fin.x }); self.fout.go(0.0, 90.0, 0.0); self.fin = Fade::at(if m.pull.is_some() { 1.0 } else { 0.0 }); self.fin.go(1.0, 130.0, 90.0); self.size(v.size(m)); return true;
        }
        // the timer and the reminder are one page: its three signs stay where they are, only what is below them changes
        if [was, v].iter().all(|v| matches!(v, View::TimerSet | View::Remind)) && self.prev == Some(was) { self.flow = None; self.prev = None; self.fin = Fade::at(1.0); self.came -= 0.001; self.size(v.size(m)); return true; }
        if was.big() || v.big() {
            self.flow = None; if self.prev == Some(was) { self.fout.x = self.fin.x; self.fout.go(0.0, 35.0, 0.0); self.fin = Fade::at(0.0); }
            // a closing page goes through the small blob first
            if was.big() && !v.big() && !v.tabs() { self.then = Some(v); self.size((blob(m) as f32, 1.0, 0.5)); } else { self.arrive(v, m, 70.0); }
        } else if v == View::Enroll || was == View::Enroll {
            // the big card of the old app: it springs out of the island and shrinks back into it with everything on it
            let to = v.size(m); let (w, h) = (to.0 as f64, to.1 as f64); self.rad.go_auto(to.2 as f64);
            if v == View::Enroll { self.play(vec![(700.0, w, E::Spring)], vec![(650.0, h, E::Spring)], vec![(200.0, 0.0, Lin), (450.0, 1.0, Out)], vec![(0.0, 1.0, Lin), (120.0, 0.0, Out)]) }
            else { self.play(vec![(600.0, w, E::Spring)], vec![(600.0, h, E::Spring)], vec![(350.0, 0.0, Lin), (550.0, 1.0, Out)], vec![(250.0, 1.0, Lin), (450.0, 0.0, Out)]) }
        } else { let to = v.size(m); self.morph(to, blob(m), matches!(was, View::Idle | View::Lock), v == View::Idle, ![was, v].iter().any(|v| *v == View::Lock || v.page())); if v.tabs() { self.tabs.go(1.0, 65.0, 157.0); } }
        true
    }
    /// a new message while one is up, or the same one again
    fn message(&mut self, m: &Model) -> bool {
        let Some(n) = &m.note else { return false }; if self.note.as_ref() == Some(n) { return false; } if self.then.is_some() { self.note = Some(n.clone()); return true; }
        if self.note.as_ref().map_or(false, |o| o.at == n.at) {
            let quiet = n.n.level().is_some(); self.note = Some(n.clone()); if quiet { return true; } let (w, h, _) = View::Note.size(m); let (w, h) = (w as f64, h as f64);
            self.play(vec![(90.0, w * 1.02, Out), (420.0, w, Pop)], vec![(90.0, h * 1.06, Out), (420.0, h, Pop)], vec![(0.0, 1.0, Lin)], vec![(0.0, 0.0, Lin)]);
        } else { let via = self.note.as_ref().map_or(false, |o| std::mem::discriminant(&o.n) != std::mem::discriminant(&n.n)); self.gone = self.note.replace(n.clone()); self.prev = Some(View::Note); self.morph(View::Note.size(m), blob(m), false, false, via); }
        true
    }
    fn morph(&mut self, to: (f32, f32, f32), rest: f64, fresh: bool, close: bool, via: bool) {
        let (w, h) = (to.0 as f64, to.1 as f64); let early = 1.0 + (h - 1.0) * 0.3;
        if close { return self.play(vec![(80.0, self.w.x, Lin), (520.0, w, E::Spring)], vec![(60.0, self.h.x, Lin), (460.0, h, E::Spring)], vec![(300.0, 0.0, Lin), (460.0, 1.0, Out)], vec![(0.0, 1.0, Lin), (120.0, 0.0, Out)]); }
        let out = vec![(0.0, 1.0, Lin), (140.0, 0.0, Out)];
        if fresh { self.play(vec![(560.0, w, Pop)], vec![(120.0, early, Out), (560.0, h, Pop)], vec![(140.0, 0.0, Lin), (320.0, 1.0, Out)], out) }
        // one thing takes the place of another: through the size of rest, as on the Mac
        else if via { self.play(vec![(170.0, rest, Out), (670.0, w, Pop)], vec![(170.0, 1.0, Out), (270.0, early, Out), (670.0, h, Pop)], vec![(200.0, 0.0, Lin), (340.0, 1.0, Out)], out) }
        else { self.play(vec![(560.0, w, Pop)], vec![(560.0, h, Pop)], vec![(40.0, 0.0, Lin), (220.0, 1.0, Out)], out) }
    }
    /// the size steps start from wherever the island is now
    fn play(&mut self, mut w: Vec<K>, mut h: Vec<K>, fin: Vec<K>, fout: Vec<K>) { w.insert(0, (0.0, self.w.x, Lin)); h.insert(0, (0.0, self.h.x, Lin)); self.fin = Fade::at(anim::at(0.0, &fin)); self.fout = Fade::at(anim::at(0.0, &fout)); self.flow = Some(Flow { t: 0.0, w, h, fin, fout, shake: false }); }
    fn lock(&mut self, m: &Model) -> bool {
        let s = looks(m); if self.then.is_some() { return false; }
        // what runs came, went or takes more room
        if s == self.scan { let (z, now) = (View::Lock.size(m), (self.w.to, self.h.to)); if self.flow.is_some() || self.waits(m).is_none() || now == (z.0 as f64, z.1 as f64) { return false; } self.size(z); return true; } let was = std::mem::replace(&mut self.scan, s); let (rw, rest) = (View::Lock.size(m).0 as f64, blob(m)); let (w, h) = (self.w.x, self.h.x);
        let (kw, kh) = match s {
            Scan::Wait if was == Scan::Seen => return true, Scan::Wait | Scan::Seen => { if was == Scan::Wait || was == Scan::Seen { return true; } (vec![(620.0, 5.17, E::Spring)], vec![(560.0, 1.6, E::Spring)]) }
            Scan::Rest => (vec![(560.0, rw, E::Spring)], vec![(500.0, 1.0, E::Spring)]),
            Scan::No => (vec![(950.0, w.max(5.17), E::Spring), (1510.0, rw, E::Spring)], vec![(950.0, h.max(1.6), E::Spring), (1450.0, 1.0, E::Spring)]),
            Scan::Yes => (vec![(600.0, w.max(5.17), E::Spring), (HOLD * 1000.0, w.max(5.17), Lin), (HOLD * 1000.0 + 560.0, rw, E::Spring)], vec![(600.0, h.max(1.6), E::Spring), (HOLD * 1000.0, h.max(1.6), Lin), (HOLD * 1000.0 + 500.0, 1.0, E::Spring)]),
            Scan::Open => (vec![(500.0, rest, Out)], vec![(450.0, 1.0, E::Spring)]),
        };
        let (a, b) = (self.fin.x, self.fout.x); self.play(kw, kh, vec![(0.0, a, Lin), (150.0, 1.0, Lin)], vec![(0.0, b, Lin), (100.0, 0.0, Lin)]); if let Some(f) = &mut self.flow { f.shake = s == Scan::No; } true
    }
    /// the padlock stands beside the pill, open or closed: nobody looks for a face
    fn waits(&self, m: &Model) -> Option<Pad> { if self.cur != View::Lock || self.then.is_some() { None } else if looks(m) == Scan::Rest { Some(Pad::Shut) } else { m.pad() } }
    fn size(&mut self, s: (f32, f32, f32)) { self.w.go_auto(s.0 as f64); self.h.go_auto(s.1 as f64); self.rad.go_auto(s.2 as f64); }
    fn arrive(&mut self, v: View, m: &Model, wait: f64) { self.size(v.size(m)); self.fin.go(1.0, 65.0, wait); if v.tabs() { self.tabs.go(1.0, 65.0, wait + if self.film { 200.0 } else { 17.0 }); } }
    /// true while anything still moves
    pub fn step(&mut self, dt: f64, m: &Model) -> bool {
        let taken = self.over && !self.cur.big() && !self.cur.page(); // only the small island at rest takes the pointer in: anything larger is there to be clicked
        let sip = (self.over && self.cur == View::Idle && self.then.is_none()) as u8 as f64; if self.sip.to != sip { self.sip.go(sip, 100.0, 0.0); }
        // measured on the Mac: up to 0.07 P to the side and 0.06 P down, after the pointer
        let to = if taken { ((0.065 * self.mouse.0).clamp(-0.09, 0.09), (0.1 * self.mouse.1).clamp(-0.035, 0.065)) } else { (0.0, 0.0) }; let kind = Kind { response: 0.24, damping: 1.0 }; if self.lean.0.to != to.0 { self.lean.0.go(to.0, kind); } if self.lean.1.to != to.1 { self.lean.1.go(to.1, kind); }
        let ball = (self.cur == View::Orb && self.then.is_none()) as u8 as f64; if self.ball.to != ball { self.ball.go(ball, if ball > 0.0 { 100.0 } else { 80.0 }, 0.0); }
        // the answer grows out of the pill that thought, and goes back into the island
        let out = (self.cur == View::Answer) as u8 as f64; if self.card.to != out { self.card.go(out, if out > 0.0 { Kind { response: 0.42, damping: 0.82 } } else { Kind { response: 0.34, damping: 1.0 } }); }
        if self.cur == View::Orb { let v = crate::sound::levels().0.last().copied().unwrap_or(0.0) as f64; self.loud.go(v, Kind { response: if v > self.loud.x { 0.18 } else { 0.45 }, damping: 1.0 }); }
        // what a pill shows can change its size while it stands there, for example when the camera dot comes
        if self.flow.is_none() && self.then.is_none() && !matches!(self.cur, View::Lock | View::Enroll) { let z = match (self.cur, &self.note) { (View::Note, Some(n)) => { let (z, k) = (n.n.size(m.private.is_some()), n.n.zoom(m)); Some((z.0 * k, z.1 * k, (z.1 * k / 2.0).min(1.05))) } (View::Note, None) => None, (v, _) => Some(v.size(m)) }; if let Some(z) = z { if (z.0 as f64, z.1 as f64) != (self.w.to, self.h.to) { let more = z.0 as f64 > self.w.to + 2.0; self.size(z);
            // let go, the field springs open further than its size and comes back
            if more && m.pull.is_none() && matches!(self.cur, View::Ask | View::Quick) { for s in [&mut self.w, &mut self.h, &mut self.rad] { s.kind = Kind { response: 0.38, damping: 0.56 }; } } } } if m.pull.is_some() { for s in [&mut self.w, &mut self.h, &mut self.rad] { s.kind = Kind { response: 0.1, damping: 1.0 }; } } }
        self.buds = m.buds_mode.is_some(); self.power = self.buds || crate::ears::has_power(m); let mut on = self.lift.step(dt) | self.sip.step(dt) | self.lean.0.step(dt) | self.lean.1.step(dt) | self.ball.step(dt) | self.loud.step(dt) | self.card.step(dt);
        let two = self.buds as u8 as f64; if self.drip.x <= 0.0 { self.pair = Spring::at(two); } else if self.pair.to != two { self.pair.go(two, Kind { response: 0.36, damping: 0.78 }); } on |= self.pair.step(dt);
        if let Some(f) = &mut self.flow {
            f.t += dt * 1000.0; let end = [&f.w, &f.h, &f.fin, &f.fout].iter().filter_map(|k| k.last()).fold(0.0, |a: f64, k| a.max(k.0));
            // the springs keep position and speed, so a page opened now goes on from here
            for (s, k) in [(&mut self.w, &f.w), (&mut self.h, &f.h)] { let x = anim::at(f.t, k); s.v = if dt > 0.0 { (x - s.x) / dt } else { 0.0 }; s.x = x; s.to = x; }
            self.rad.set(round(self.h.x)); self.fin = Fade::at(anim::at(f.t, &f.fin)); self.fout = Fade::at(anim::at(f.t, &f.fout)); if f.t >= end { self.flow = None; self.w.v = 0.0; self.h.v = 0.0; } on = true;
        } else { for s in [&mut self.w, &mut self.h, &mut self.rad] { on |= s.step(dt); } }
        match m.private { Some((c, _)) => { self.dot_c = c; if self.dot.to != 1.0 { self.dot.go(1.0, 200.0, 0.0); } } None => if self.dot.to != 0.0 { self.dot.go(0.0, 100.0, 0.0); } }
        for f in [&mut self.fin, &mut self.fout, &mut self.tabs, &mut self.shown, &mut self.dot] { on |= f.step(dt); }
        let out = (self.tabs.x > 0.0 && self.tabs.to > 0.0) as u8 as f64; if self.drip.to != out { self.drip.go(out, if out > 0.0 { if self.film { FILM } else { DRIP } } else { SINK }); } on |= self.drip.step(dt);
        if self.cur.tabs() { let n = tab_of(self.cur) as f64; if self.drip.x <= 0.0 { self.tab = Knob::at(n) } else if !self.held { self.tab.go(n) } } on |= self.tab.step(dt);
        if let Some(v) = self.then { if (self.w.x - self.w.to).abs() < 0.12 && self.h.x < 1.15 { self.then = None; self.arrive(v, m, 130.0); } on = true; }
        if self.fout.x <= 0.0 { self.prev = None; self.gone = None; }
        let (v, half) = if self.then.is_some() { (View::Lock, self.w.to / 2.0) } else { (self.cur, self.flow.as_ref().map_or(self.w.to, |f| f.w.last().map_or(0.0, |k| k.1)) / 2.0) }; on |= self.balls.step(dt, m, v, half, self.w.x / 2.0);
        // the right end of the pill stays where that of the resting one is, and the pill grows to the left
        // nothing runs: one pill with the padlock in it, in the middle. The ball is there only beside a live activity
        let wait = self.waits(m); let ball = wait.filter(|_| m.on_lock().is_some()); let to = if ball.is_some() { (BLOB as f64 - View::Lock.size(m).0 as f64) / 2.0 } else { 0.0 }; if self.shift.to != to { let kind = if self.flow.is_none() { self.w.kind } else { GROW }; self.shift.go(to, kind); } on |= self.shift.step(dt);
        on |= self.balls.padlock(dt, ball, self.shift.x + self.w.x / 2.0);
        let runs = wait.map(|w| m.on_lock().map_or(Rests::Pad(w), Rests::Run)); if runs != self.runs { if self.idle.x <= 0.0 { self.runs = runs; } else if self.idle.to != 0.0 { self.idle.go(0.0, 110.0, 0.0); } } if self.runs.is_some() && runs == self.runs && self.idle.to != 1.0 { self.idle.go(1.0, 200.0, if matches!(runs, Some(Rests::Pad(_))) { 30.0 } else { 120.0 }); } on |= self.idle.step(dt);
        if (m.now - self.came) > 0.45 { self.slide = 0.0; } on || self.running(m)
    }
    /// the content itself moves at full speed: a message coming in, the Face ID rings, the opening lock
    fn running(&self, m: &Model) -> bool { match self.cur { View::Note => self.note.as_ref().map_or(false, |n| n.busy(m.now) || matches!(n.n, Note::Buds(..)) && m.buds_mode.as_ref().map_or(false, |b| m.now - b.3 < 0.4)), View::Lock => { let t = m.now - m.scan.1; match m.scan.0 { Scan::Seen | Scan::Wait => true, Scan::Rest => t < 0.5, Scan::No => t < 1.5, Scan::Yes => t < HOLD + 0.8 || (HOLD + 2.9..HOLD + 3.5).contains(&t), Scan::Open => t < 0.7 } } View::Enroll => m.enroll.as_ref().map_or(false, |e| m.now - e.at < 0.8 || e.dirs.iter().flatten().any(|t| m.now - t < 0.3) || e.end.map_or(false, |x| m.now - x.1 < 1.7)), View::Buds => m.ear.lift.x > 0.0 || m.now - m.ear_no < 3.1 || m.buds_mode.as_ref().map_or(false, |b| m.now - b.3 < 1.5), View::Idle => m.private.map_or(false, |p| m.now - p.1 < 0.35), View::Glance => Ui::rolls(m) || m.now - self.came < 0.6, View::ProgDone => m.progs.iter().any(|p| p.done && m.now - p.at < 0.4), _ => m.now - self.came < 0.6 && !self.cur.big() } }
    pub fn set_over(&mut self, o: bool) { if o != self.over { self.over = o; self.lift.go(if o && !self.cur.big() { 1.0 } else { 0.0 }, Kind { response: 0.3, damping: 1.0 }); } }
    /// needs steady redraws although nothing changes size
    pub fn alive(&self, m: &Model) -> bool {
        let play = m.media.as_ref().map_or(false, |k| k.playing);
        self.balls.alive(m) || crate::tools::alive(self.cur, m) || match self.cur { View::Music | View::Player | View::Home | View::Lyrics => play, View::Agent | View::Agents => m.agent().map_or(false, |a| a.work == Work::Working), View::Prog | View::ProgX => m.prog_moves(), View::Rec => true, View::Tray => m.drag, View::DuoX | View::Orb | View::Think => true, View::Ask | View::Quick => m.x.typing, View::Answer => m.now - m.x.ask.since < 0.6, View::Memo => m.voice, View::Drop => m.now - m.x.zone_at < 0.8, View::Timer | View::TimerX => m.timer_done.is_some(), _ => false }
    }
    pub fn rect(&self, cx: f32, top: f32, u: f32) -> R {
        // as on the Mac: at rest it grows evenly by 15 %, a pill with something in it only a little
        let (l, w, h) = (self.lift.x as f32, self.w.x as f32, self.h.x as f32); let full = crate::drop::smooth(2.1, 3.2, w); let more = |rest: f32, pill: f32| l * (rest * (1.0 - full) + pill * full);
        let (w, h) = ((w + more(0.15 * w, 0.2) + self.balls.swell()) * u, (h + more(0.15 * h, 0.1)) * u);
        let dx = self.flow.as_ref().filter(|f| f.shake).map_or(0.0, |f| 0.28 * u * anim::atf(f.t, &[(150.0, 0.0, Lin), (200.0, -1.0, Lin), (270.0, 1.0, Lin), (340.0, -0.8, Lin), (410.0, 0.6, Lin), (480.0, -0.3, Lin), (580.0, 0.0, Out)])); r(cx - w / 2.0 + dx + (self.lean.0.x + self.shift.x) as f32 * u, top + self.lean.1.x as f32 * u, w, h)
    }
    /// where the mouse counts, in the same places as `draw`: the pill or page up to the top edge, the tab bar below it and the balls beside it
    pub fn area(&self, m: &Model, cx: f32, top: f32, u: f32) -> R {
        let q = self.rect(cx, top, u); let (mut l, mut e, mut b) = (q.x, q.x + q.w, q.y + q.h); if self.cur.tabs() { let z = bar_zoom(m); b += 1.5 * u * z; let k = 2.7 * u * z; l = l.min(q.cx() - k); e = e.max(q.cx() + k); }
        let (x, y) = self.reach(); l = l.min(q.cx() - x * u); e = e.max(q.cx() + y * u);
        if self.card.x > 0.05 { let c = self.hung; l = l.min(c.x); e = e.max(c.x + c.w); b = b.max(c.y + c.h); }
        // a little more room while the pointer comes out again, so it can grow back before it belongs to the window below
        if self.sip.x > 0.0 { let k = 0.5 * u; l -= k; e += k; b += k; } r(l, 0.0, e - l, b)
    }
    pub fn draw(&mut self, p: &Pen, m: &Model, cx: f32, top: f32, u: f32) {
        let q = self.rect(cx, top, u); let rad = (self.rad.x as f32 * u).min(q.h / 2.0).max(if self.h.x < 1.4 { q.h / 2.0 } else { 0.0 }); let mut hits = vec![];
        let a = self.shown.x as f32; self.glass = Default::default(); if a <= 0.0 { self.hits.clear(); return; }
        // a notch grows out of the top edge: its body begins above the screen, so only the lower corners are round, and it flows into the edge
        let (shape, rad) = if m.notch && self.cur != View::Orb && self.ball.x == 0.0 { let rad = rad.min((0.36 + 0.55 * (self.h.x as f32 - 1.0).max(0.0)) * u); let up = rad + q.y.max(0.0) + 1.0; (r(q.x, q.y - up, q.w, q.h + up), rad) } else { (q, rad) };
        let mut ui = Ui { page: None, p, m, u, hits: &mut hits, hover: self.hover, note: None, age: 9999.0 }; let flow = self.flow.is_some();
        self.balls.draw(p, m, cx, top, u, self.w.x / 2.0, a, ui.hits); let d = self.drip.x as f32; let see = if self.cur == View::Enroll || self.prev == Some(View::Enroll) { 0.0 } else if m.behind.is_some() && (self.cur.page() || self.prev.map_or(false, |v| v.page())) { smooth(1.3, 1.85, self.h.x as f32) } else { smooth(3.2, 4.2, self.h.x as f32) }; let pure = m.behind.is_some() && (self.cur.siri() || matches!(self.cur, View::Memo | View::Row) || self.prev.map_or(false, |v| v.siri())); let low = if pure { 1.0 - if matches!(self.cur, View::Ask | View::Quick | View::Think) { 0.56 } else { 0.96 } * see } else { 1.0 - m.clear * see };
        let ball = self.ball.x as f32; let sheet = m.behind.as_ref().map(|b| { let s = unsafe { b.GetSize() }; (b, r(0.0, 0.0, s.width, s.height)) });
        // a drop leaves the bottom of the island, hangs on by a neck, lets go and spreads into the bar
        let big = u; let u = u * bar_zoom(m); let end = q.y + q.h; let wide = self.places()[5] * crate::views::TAB + 0.26; let (w, y, n, soft) = if self.film { (0.93 + wide * smooth(0.66, 1.0, d) + (d - 1.0).max(0.0) * 1.8, 1.42 * d - 0.95, (0.98 - d).max(0.0) * 1.1, smooth(0.9, 1.0, d)) } else { (0.9 + wide * smooth(0.35, 0.95, d) + (d - 1.0).max(0.0), 1.42 * d - 0.95, (0.62 - 0.9 * d).max(0.0) * 1.4, smooth(0.7, 0.98, d)) };
        let (hold, bh) = (0.03 * self.tab.lift.x.clamp(0.0, 1.0) as f32, 0.93 * u); self.bar = r(cx - w * u / 2.0 + self.tab.dx.x as f32 * bh, end + y * u + self.tab.dy.x as f32 * bh, w * u, bh).inset(-hold * bh); // held, the whole bar is a little larger and goes with the hand
         let n = n * u; let neck = r(cx - n / 2.0, end - 0.3 * u, n, (self.bar.y + 0.4 * u - end + 0.3 * u).max(0.0));
        if m.clear > 0.0 { let (b, k) = (self.bar.inset(1.0), a * see); self.glass = [(q.inset(1.0), rad - 1.0, k), (b, b.h / 2.0, k * soft)]; }
        // the desktop seen through the page and the tab bar: clear glass with a round edge, a little out of focus as on the lock screen
        if let Some(b) = m.behind.as_ref().filter(|_| see > 0.0) { let s = unsafe { b.GetSize() }; let all = r(0.0, 0.0, s.width, s.height); self.glass = Default::default();
            for (q, rad, k, page) in [(shape, rad, if ball >= 1.0 { 0.0 } else { a * see }, true), (self.bar, self.bar.h / 2.0, a * see * soft, false)] { if k > 0.01 {
                // clear glass, a little out of focus where it is still dark and sharp at the bottom, as on the Siri cards. The tab bar is blurred so much that only the colour of the desktop is left
                let show = |p: &Pen| p.image(b, all, 0.0, 1.0); let blur = |by: f32, full: f32| p.bent(q, rad, 1.0, 0.0, |p| p.frosted_glass(by * u, full, show));
                let glass = || { if !page { return blur(3.2, 2.0); } if pure { return p.bent(q, rad, STRONG, 0.05, show); } p.bent(q, rad, 1.0, 0.0, show); let from = material::melts(q); let (from, to) = (from + 0.2 * (1.0 - from), from + 0.75 * (1.0 - from)); let h = (to - from) * q.h; p.faded(r(q.x, q.y - h, q.w, to * q.h + h), h, || blur(0.3, 1.1)); };
                p.layer(q, 0.0, k, || match p.g.skin(q, rad, see) { Ok(s) => p.masked(&s, q, glass), Err(_) => glass() }); } } }
        // on a white page the light edge would be lost, so a thin dark line lies outside it
        if pure && see > 0.0 && ball < 0.5 { p.stroke_rr(shape.inset(-0.5), rad + 0.5, BLACK.a(0.16 * a * see), 1.0); }
        self.draw_card(&mut ui, cx, top, big, a, sheet, (q, rad));
        ui.page = Some((q, low)); if shape != q { let (e, y) = (0.16 * u, q.y.min(0.0)); for s in [-1.0, 1.0] { let x = if s < 0.0 { q.x + 0.5 } else { q.x + q.w - 0.5 }; let mut v = vec![(x, y)]; v.extend((0..=8).map(|i| { let (b, c) = (i as f32 / 8.0 * std::f32::consts::FRAC_PI_2).sin_cos(); (x + s * e * (1.0 - b), y + e * (1.0 - c)) })); if let Ok(g) = p.g.outline(&v) { p.fill_shape(&g, BLACK.a(a)); } } }
        if ball < 1.0 { material::island(p, shape, rad, a, low, m.behind.is_some(), (d > 0.01).then_some((self.bar, neck, 0.2 * u * (1.0 - soft)))); } if ball > 0.0 { ui.orb(q, rad, ball * a, self.loud.x as f32, sheet); if self.cur == View::Orb { ui.heard(cx, q.y + q.h + 0.4 * big); } } let u = big;
        // its signs stay readable over a white window
        if m.behind.is_some() && d > 0.01 { let has = material::shade(q, 1.0, low, true).last().map_or(0.0, |s| s.1.3); p.rr(self.bar, self.bar.h / 2.0, BLACK.a(((material::veil(low) - has) / (1.0 - has).max(0.01)).max(0.0) * a * see * soft)); }
        let show = |v: View, n: Option<&Shown>, f: f32, coming: bool, ui: &mut Ui| {
            if f <= 0.0 { return; } let z = match n { Some(n) if v == View::Note => { let (z, k) = (n.n.size(m.private.is_some()), n.n.zoom(m)); (z.0 * k, z.1 * k) } _ => { let z = v.size(m); (z.0, z.1) } }; let l = self.lift.x as f32; let big = u * n.filter(|_| v == View::Note).map_or_else(|| v.zoom(m), |n| n.n.zoom(m));
            // pills keep their two ends at the ends of the island, whatever its size is now; pages are drawn at full size and cut
            let full = if matches!(v, View::Lock | View::Enroll) || (!v.big() && l > 0.0) { q } else { r(q.cx() - z.0 * u / 2.0, top + if v.big() { 0.0 } else { (q.h - z.1 * u) / 2.0 }, z.0 * u, z.1 * u) }; // the content of a pill belongs to its two ends, so it can never stand outside while the size still changes
            let full = if matches!(v, View::Quick | View::Ask) { q } else if !v.big() && !v.page() && !matches!(v, View::Lock | View::Enroll) { r(q.x, full.y, q.w, full.h) } else { full }; let note = n; let age = (m.now - if coming { self.came } else { self.went }) * 1000.0;
            if f >= 1.0 && a >= 1.0 && !flow && self.w.x == self.w.to && self.h.x == self.h.to { Ui { page: ui.page, p, m, u: big, hits: &mut *ui.hits, hover: ui.hover, note, age }.draw(v, full); return; }
            p.layer(q, rad, f * a, || { let blur = if f < 1.0 && (coming || !v.big()) { (1.0 - f) * 0.22 * u } else { 0.0 }; p.blurred(blur, |bp| { let mut b = Ui { page: None, p: bp, m, u: big, hits: &mut *ui.hits, hover: None, note, age }; let ms = (m.now - self.came) * 1000.0; let dx = self.slide * u / 31.0 * if coming { anim::atf(ms, &[(0.0, 24.0, Lin), (420.0, 0.0, E::Spring)]) } else { anim::atf(ms, &[(0.0, 0.0, Lin), (220.0, -24.0, Out)]) }; if dx == 0.0 { b.draw(v, full) } else { bp.moved(dx, 0.0, || b.draw(v, full)) } }) });
        };
        if let Some(v) = self.prev { show(v, self.gone.as_ref(), self.fout.x as f32, false, &mut ui); ui.hits.retain(|h| matches!(h.act, Act::Ball(_))); }
        let idle = self.idle.x as f32; let scan = if self.cur == View::Lock && looks(m) != m.scan.0 { 1.0 - idle } else { 1.0 }; // a call rings while the camera looks
        if self.then.is_none() { show(self.cur, self.note.as_ref(), self.fin.x as f32 * scan, true, &mut ui); }
        if let (Some(v), true) = (self.runs, idle > 0.0) { p.layer(q, rad, idle * a, || match v { Rests::Run(v) => Ui { page: None, p, m, u, hits: &mut vec![], hover: None, note: None, age: 9999.0 }.on_lock(v, q), Rests::Pad(s) => crate::balls::pad(p, s, q.x + 0.5 * u, q.cy(), 0.55 * u, 1.0) }); }
        if let (View::Note, Some(n), None) = (self.cur, &self.note, self.then) { if let Some(g) = if matches!(n.n, Note::Toast(..)) { Some(Glow { c: Some(m.toast_c), ms: 1100.0, blur: 10.0, passes: 1.0 }) } else { n.n.glow() } { let t = (m.now - n.at) * 1000.0; if t < g.end() + 300.0 { p.edge(q, rad, &g, t, u / 31.0); } } }
        if self.cur.tabs() || d > 0.0 { let s = if self.film { smooth(0.84, 1.0, d) } else { smooth(0.55, 0.95, d) }; if s > 0.0 { ui.u = u * bar_zoom(m); ui.tab_bar(self.bar, self.has(), self.places(), &self.tab, s * a, self.busy_view()); } }
        self.hits = hits;
        // it stands right of the camera, whatever the island does. Our own camera on the lock screen needs no dot
        if self.dot.x > 0.0 && !matches!(self.cur, View::Lock | View::Enroll) { let (k, room) = (self.dot.x as f32, (q.w / 2.0 / u - DOT - 0.12) / 0.1); p.dot(cx + DOT * u, top + 0.5 * u, 0.1 * u * (0.4 + 0.6 * k), self.dot_c.a(k * a * room.clamp(0.0, 1.0))); }
    }
    /// the answer: a card of clear glass that comes out of the island and hangs below it, black where the words are
    fn draw_card(&mut self, ui: &mut Ui, cx: f32, top: f32, u: f32, a: f32, sheet: Option<(&Bmp, R)>, pill: (R, f32)) {
        let t = self.card.x as f32; if t <= 0.01 { return; } let (p, m) = (ui.p, ui.m); let (w, h) = crate::ask::card(m); let back = self.card.to == 0.0;
        // it comes out of the thinking pill, and goes back into the pill that is there now, all the way to its size
        let s = if back { (pill.0.w / u, pill.0.h / u, pill.1 / u) } else { crate::ask::THINK }; let on = |a: f32, b: f32| a + (b - a) * t; let k = t.clamp(0.0, 1.0); let ink = if back { 1.0 - smooth(0.12, 0.6, k) } else { 0.0 };
        let q = r(cx - on(s.0, w) * u / 2.0 + if back { (pill.0.cx() - cx) * (1.0 - k) } else { 0.0 }, top + on(0.0, crate::ask::DOWN) * u, on(s.0, w) * u, on(s.1, h) * u); let rad = on(s.2, 1.25) * u; self.hung = q;
        let words = (crate::ask::filled(p, m, u) * u / q.h).clamp(0.3, 0.9); let Ok(skin) = p.g.skin(q, rad, 1.0) else { return };
        if let Some((b, all)) = sheet { p.layer(q, 0.0, a, || p.masked(&skin, q, || { let show = |p: &Pen| p.image(b, all, 0.0, 1.0); p.bent(q, rad, STRONG, 0.05, show);
            // out of focus as on the Mac, so nothing behind it disturbs the words; only the lowest part is clear and bends
            let h = 0.12 * q.h; p.faded(r(q.x, q.y - h, q.w, 0.9 * q.h + h), h, || p.bent(q, rad, 1.0, 0.0, |p| p.frosted_glass(1.6 * u, 1.15, show))); })); }
        let end = if sheet.is_some() { 0.06 } else { 0.72 }; let stops: Vec<_> = (0..=20).map(|i| { let y = i as f32 / 20.0; let c = 0.97 - 0.2 * smooth(0.6 * words, words, y) - (0.77 - end) * ((y - words) / (1.0 - words)).clamp(0.0, 1.0).powf(0.85); (y, BLACK.a(a * (c + (1.0 - c) * ink))) }).collect(); p.fill_grad(&skin, q, &stops); p.gleam(q, rad, 1.0, a * (1.0 - ink)); p.stroke_rr(q.inset(-0.5), rad + 0.5, BLACK.a(0.16 * a), 1.0);
        let was = ui.u; ui.u = u; ui.answer_card(q, a * smooth(0.45, 0.95, k)); ui.u = was; if self.cur != View::Answer { ui.hits.clear(); }
    }
    fn places(&self) -> [f32; 6] { places(self.power, self.pair.x as f32) }
    /// which tabs are there now
    pub fn has(&self) -> [bool; 6] { [true, true, self.buds, self.power, true, true] }
    /// the tab nearest to `x`
    pub fn tab_near(&self, x: f32) -> usize { let (v, h, t) = (self.places(), self.has(), self.tab_at(x)); let x = place(&v, t); (0..6).filter(|i| h[*i]).min_by(|a, b| (v[*a] - x).abs().total_cmp(&(v[*b] - x).abs())).unwrap_or(0) }
    /// the place between the tabs under `x`: 0 to the last
    pub fn tab_at(&self, x: f32) -> f32 { let u = (self.bar.h / 0.93).max(1.0); let v = self.places(); tab_under(&v, (x - self.bar.cx() + self.tab.dx.x as f32 * self.bar.h) / (crate::views::TAB * u) + v[5] / 2.0) }
    /// left and right end with the balls, from the middle
    pub fn reach(&self) -> (f32, f32) { self.balls.reach() }
    pub fn at(&self, x: f32, y: f32) -> Option<&Hit> { self.hits.iter().find(|h| h.q.has(x, y)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// the pointer goes only into the small island at rest; on everything you click it stays
    #[test] fn the_pointer_stays_on_what_you_click() { let m = Model::default(); for (v, k) in [(View::Idle, 1.0), (View::Offer, 0.0), (View::Prog, 0.0), (View::ProgDone, 0.0), (View::Need, 0.0), (View::Note, 0.0), (View::Music, 0.0), (View::Idle, 1.0)] { let mut i = Island::new(); i.over = true; for _ in 0..100 { i.step(0.005, &m); } assert_eq!(i.sip.x, 1.0); i.go(v, &m); for _ in 0..300 { i.step(0.005, &m); } assert_eq!(i.sip.x, k, "{v:?}"); } }
    /// an open page that nobody touches costs nothing
    #[test] fn an_open_page_comes_to_rest() { let mut m = Model::default(); let mut i = Island::new(); i.go(View::Home, &m); run(&mut i, &mut m, 3.0); assert!(!i.step(1.0 / 144.0, &m), "drip {} tab {} {}", i.drip.x, i.tab.pos.x, i.tab.lift.x); i.go(View::Grid, &m); run(&mut i, &mut m, 3.0); assert!(!i.step(1.0 / 144.0, &m)); assert_eq!(i.tab.pos.x, tab_of(View::Grid) as f64); }
    /// the lists grow after the window was made: that does not happen in `room`. Pages, pills and messages, also when they are stopped half way, with all balls beside them, the swell under the mouse and the tab bar: all of it stays inside the window
    /// without animations every page is there within a few frames
    #[test] fn calm_opens_at_once() { for v in [View::Home, View::Clips, View::Remove, View::Grid] { let m = Model::default(); let (mut a, mut b) = (Island::new(), Island::new()); a.go(v, &m); b.go(v, &m); for _ in 0..4 { a.step(10.0, &m); } for _ in 0..600 { b.step(1.0 / 144.0, &m); } let (p, q) = (a.rect(0.0, 0.0, 1.0), b.rect(0.0, 0.0, 1.0)); assert!((p.w - q.w).abs() < 0.01 && (p.h - q.h).abs() < 0.01, "{v:?} {} {}", p.w, q.w); } }
    #[test] fn nothing_is_cut_off() {
        use crate::tools::{home_size, W, PAGE, WIDGETS}; assert_eq!(View::ALL.len(), View::Pause as usize + 1, "a view is missing in ALL"); let mut most = (0f32, View::Idle);
        for zoom in [1.0, PAGE, 1.7] { for (cal, home) in [(false, vec![(W::Player, 1.0)]), (true, vec![(W::Player, 1.0), (W::Calendar, 1.0)]), (true, vec![(W::Stats, 0.85)]), (false, WIDGETS[..3].iter().map(|w| (w.0, 1.0)).collect()), (true, WIDGETS[..4].iter().map(|w| (w.0, 1.25)).collect())] {
            let mut m = Model::default(); m.x.zoom = zoom; m.cal_on = cal; m.x.home = home; m.buds_mode = None; m.enroll = Some(Default::default()); m.track(&[Live::Rec, Live::Prog, Live::Timer, Live::Media]); m.private = Some((RED, 0.0)); m.toast = Some(9e9); m.x.file = Some("a.jpg".into()); m.progs = vec![Prog { id: "qs".into(), title: String::new(), sub: String::new(), t: Some(1.0), done: true, at: 0.0, from: 0.0 }];
            m.x.sing = zoom > 1.6; m.media = Some(Media { playing: true, rate: 1.0, ..Default::default() }); let (w, h) = room(&m); m.sung = crate::lyrics::pill(&[Line { t: 0.0, end: 1e6, text: "a long line for the widest pill, longer than it can show at once".into(), words: vec![(0.0, 1e6, 0, 1)] }], |s| s.len() as f32); assert!(w > home_size(&m.x.home).0 * zoom); m.tray = vec!["a".into(); 12]; m.clips = (0..12).map(|n| crate::clip::What::Text(format!("{n}")).into()).collect(); let mut i = Island::new(); let mut look = |i: &mut Island, m: &mut Model, v: View, n: usize| { m.note = (v == View::Note).then(|| Shown::new(Note::Toast("Chat".into(), "Sam".into(), String::new()), m.now, 99.0)); i.go(v, m); for _ in 0..n { m.now += 1.0 / 72.0; i.step(1.0 / 72.0, m);
                let q = i.rect(0.0, 0.0, 1.0); let (l, r) = i.reach(); let side = (-q.x).max(q.x + q.w).max(l).max(r); let low = q.y + q.h + if v.tabs() { 1.42 * bar_zoom(m) * i.drip.x.max(0.0) as f32 } else { 0.0 }; if side / w > most.0 { most = (side / w, v); } assert!(side <= w / 2.0 && low <= h, "{v:?} at zoom {zoom}: {side} of {}, {low} of {h}", w / 2.0); } };
            for v in View::ALL { i.set_over(true); look(&mut i, &mut m, *v, 110); for n in [4, 6, 9, 13] { look(&mut i, &mut m, View::Music, n); look(&mut i, &mut m, *v, 60); } look(&mut i, &mut m, View::Calendar, 7); look(&mut i, &mut m, *v, 60); i.set_over(false); look(&mut i, &mut m, View::Idle, 40); }
        } } println!("most: {most:?} of 0.5"); assert!(most.0 > 0.4, "the window is far too large: {most:?}");
    }
    #[test] fn closing_passes_the_blob_then_grows() {
        let m = Model::default(); let mut i = Island::new(); i.go(View::Player, &m); for _ in 0..288 { i.step(1.0 / 144.0, &m); } assert!((i.w.x - 9.4).abs() < 0.01);
        i.go(View::Music, &m); let mut low = 99.0f64; for _ in 0..288 { i.step(1.0 / 144.0, &m); low = low.min(i.w.x); } assert!(low < 2.1, "{low}"); assert!((i.w.x - 4.4).abs() < 0.01);
    }
    #[test] fn reversing_mid_open_never_jumps() {
        let m = Model::default(); let mut i = Island::new(); i.go(View::Player, &m); for _ in 0..12 { i.step(1.0 / 144.0, &m); } let w = i.w.x; i.go(View::Music, &m); i.step(0.0005, &m); assert!((i.w.x - w).abs() < 0.1);
        i.go(View::Player, &m); for _ in 0..400 { i.step(1.0 / 144.0, &m); } assert_eq!(i.cur, View::Player); assert!((i.w.x - 9.4).abs() < 0.01);
    }
    fn note(m: &mut Model, n: Note) { m.note = Some(Shown::new(n, m.now, 3.0)); }
    fn run(i: &mut Island, m: &mut Model, s: f64) -> f64 { let mut peak = 0.0f64; for _ in 0..(s * 144.0) as i32 { m.now += 1.0 / 144.0; i.step(1.0 / 144.0, m); peak = peak.max(i.w.x); } peak }
    #[test] fn a_message_opens_with_a_small_overshoot_and_closes_to_rest() {
        let mut m = Model::default(); let mut i = Island::new(); note(&mut m, Note::Silent(false)); i.go(View::Note, &m); let p = run(&mut i, &mut m, 0.7); assert!(p > 4.13 && p < 4.3, "{p}"); assert_eq!((i.w.x, i.h.x), (4.1f32 as f64, 1.0));
        m.note = None; i.go(View::Idle, &m); run(&mut i, &mut m, 0.6); assert!((i.w.x - 1.95).abs() < 0.001 && i.h.x == 1.0 && i.gone.is_none());
    }
    #[test] fn hello_moves_until_it_is_written() { let mut m = Model::default(); let mut i = Island::new(); note(&mut m, Note::Hello); i.go(View::Note, &m); run(&mut i, &mut m, 1.7); assert!(i.step(1.0 / 144.0, &m)); run(&mut i, &mut m, 0.5); assert!(!i.step(1.0 / 144.0, &m)); }
    #[test] fn volume_over_music_folds_first() { let mut m = Model::default(); let mut i = Island::new(); i.go(View::Music, &m); run(&mut i, &mut m, 1.0); note(&mut m, Note::Volume(0.4, false)); i.go(View::Note, &m); run(&mut i, &mut m, 0.17); assert!(i.w.x < 2.1, "{}", i.w.x); run(&mut i, &mut m, 1.0); assert!((i.w.x - 6.3).abs() < 0.001); }
    #[test] fn another_message_replaces_the_first() { let mut m = Model::default(); let mut i = Island::new(); note(&mut m, Note::Caps(true)); i.go(View::Note, &m); run(&mut i, &mut m, 1.0); note(&mut m, Note::Light(2)); assert!(i.go(View::Note, &m)); assert_eq!(i.gone.as_ref().unwrap().n, Note::Caps(true)); run(&mut i, &mut m, 1.0); assert!((i.w.x - PILL as f64).abs() < 0.001); assert!(!i.go(View::Note, &m)); }
    /// the waiting lock screen: what runs, a call, and back. Space twice, a song that ends and a call in the middle of everything end at the right size
    #[test] fn the_lock_waits_with_the_padlock_beside_it() {
        let mut m = Model::default(); let mut i = Island::new(); let go = |i: &mut Island, m: &mut Model, s: f64| { let mut x = i.rect(0.0, 0.0, 1.0); for _ in 0..(s * 200.0) as i32 { i.go(View::Lock, m); i.step(0.005, m); m.now += 0.005; let q = i.rect(0.0, 0.0, 1.0); assert!((q.x - x.x).abs() < 0.2 && (q.w - x.w).abs() < 0.3, "a jump from {x:?} to {q:?}"); x = q; } };
        let at = |i: &Island, l: f32, w: f32| { let q = i.rect(0.0, 0.0, 1.0); assert!((q.x - l).abs() < 0.01 && (q.w - w).abs() < 0.01 && q.h == 1.0, "{q:?}"); };
        go(&mut i, &mut m, 2.0); at(&i, -1.425, 2.85); assert!(i.runs == Some(Rests::Pad(Pad::Shut)) && i.reach().1 == 0.0, "nothing runs: one pill, no ball");
        m.track(&[Live::Rec]); m.rec = Some(0.0); go(&mut i, &mut m, 2.0); at(&i, -1.875, 2.85); assert_eq!((i.runs, i.idle.x), (Some(Rests::Run(View::Rec)), 1.0));
        m.scan(Scan::Wait); go(&mut i, &mut m, 0.1); m.scan(Scan::Rest); go(&mut i, &mut m, 0.1); m.scan(Scan::Wait); m.track(&[Live::Rec, Live::Media]); go(&mut i, &mut m, 2.0); let q = i.rect(0.0, 0.0, 1.0); assert!((q.w - 5.17).abs() < 0.01 && q.cx().abs() < 0.01 && i.idle.x == 0.0 && i.reach().1 < 2.6);
        // a call comes before the search for a face, without a name, and the search is still there after it
        m.call = Some(Call { app: "WhatsApp".into(), who: "Ana".into(), phase: Phase::Ringing, since: m.now, muted: false, can_mute: false, can_end: false, can_answer: false, can_cam: false, cam_on: false, quiet: false }); go(&mut i, &mut m, 2.0); assert_eq!(i.runs, Some(Rests::Run(View::Call))); assert_eq!(i.h.x, 1.0);
        m.call = None; go(&mut i, &mut m, 2.0); assert!((i.w.x - 5.17).abs() < 0.01); m.scan(Scan::No); go(&mut i, &mut m, 0.5); m.scan(Scan::Wait); go(&mut i, &mut m, 0.2); m.scan(Scan::No); go(&mut i, &mut m, 3.0); at(&i, -1.875, 2.85); assert_eq!(i.runs, Some(Rests::Run(View::Music)));
        m.track(&[]); m.rec = None; go(&mut i, &mut m, 2.0); at(&i, -1.425, 2.85); m.scan(Scan::Yes); go(&mut i, &mut m, 1.0); assert!((i.w.x - 5.17).abs() < 0.01);
        // the large card goes after a moment; then a tick, then an open padlock
        go(&mut i, &mut m, 2.0); at(&i, -1.425, 2.85); assert_eq!(i.runs, Some(Rests::Pad(Pad::Tick))); go(&mut i, &mut m, 2.5); assert_eq!((i.runs, i.idle.x), (Some(Rests::Pad(Pad::Open)), 1.0)); m.scan(Scan::Open); go(&mut i, &mut m, 1.0); at(&i, -0.975, 1.95); assert_eq!(i.reach().1, 0.0);
        // a password: the island goes straight into what it shows on the desktop, and the ball flows in on the way
        for v in [View::Idle, View::Music] { let mut i = Island::new(); m.scan = (Scan::Rest, m.now, Scan::Rest, m.now); go(&mut i, &mut m, 2.0); assert!(i.reach().1 == 0.0); let mut x = i.rect(0.0, 0.0, 1.0); for _ in 0..400 { i.go(v, &m); i.step(0.005, &m); m.now += 0.005; let q = i.rect(0.0, 0.0, 1.0); assert!((q.x - x.x).abs() < 0.2 && (q.w - x.w).abs() < 0.3, "{v:?}: a jump from {x:?} to {q:?}"); x = q; } assert!(x.cx().abs() < 0.01 && i.reach().1 == 0.0 && i.runs.is_none(), "{v:?} {x:?}"); }
        // an agent and a lesson never show there
        m.track(&[Live::Ai, Live::Duo]); assert!(m.on_lock().is_none());
    }
    #[test] fn a_password_plays_like_face_id() { let mut m = Model::default(); let mut i = Island::new(); i.go(View::Lock, &m); run(&mut i, &mut m, 1.0); m.scan(Scan::Yes); i.go(View::Lock, &m); run(&mut i, &mut m, 1.1); assert!((i.w.x - 5.17).abs() < 0.001 && (i.h.x - 1.6).abs() < 0.001, "{} {}", i.w.x, i.h.x); m.scan(Scan::Open); i.go(View::Lock, &m); run(&mut i, &mut m, 0.6); assert!((i.w.x - 1.95).abs() < 0.001 && i.h.x == 1.0); }
    #[test] fn face_id_opens_the_card_then_rests_small() {
        let mut m = Model::default(); let mut i = Island::new(); i.go(View::Lock, &m); run(&mut i, &mut m, 1.0); m.scan(Scan::Wait); i.go(View::Lock, &m); run(&mut i, &mut m, 1.0); assert!((i.h.x - 1.6).abs() < 0.001);
        m.scan(Scan::Seen); i.go(View::Lock, &m); run(&mut i, &mut m, 0.5); m.scan(Scan::Yes); i.go(View::Lock, &m); run(&mut i, &mut m, 0.5); assert!((i.w.x - 5.17).abs() < 0.001, "{}", i.w.x); m.scan(Scan::Open); i.go(View::Lock, &m); run(&mut i, &mut m, 2.0); assert!((i.w.x - 1.95).abs() < 0.001 && i.h.x == 1.0);
    }
}
