//! Google Meet in Chrome, Edge and other Chromium browsers. The call page is read the way a screen reader reads it: its own
//! buttons tell whether the microphone and the camera are on, and we press the same buttons. Nothing is read unless a Meet
//! page is in front or a browser uses the microphone, and during a call only the three buttons are, twice a second.
//! A page in a tab behind another one cannot be reached this way; then the call stays, without its buttons.
use crate::{events::*, sys::{exe_of, title}, util::*};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::*, Mutex};
use std::time::{Duration, Instant};
use windows::{core::*, Win32::{Foundation::*, System::Com::*, UI::{Accessibility::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};
pub const APP: &str = "Google Meet";
/// what the island shows. None for the microphone or the camera: not known, so there is no button for it
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Meet { pub who: String, pub mic: Option<bool>, pub cam: Option<bool>, pub end: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do { Look, Mic, Cam, Leave, Open }
static TX: Mutex<Option<Sender<Do>>> = Mutex::new(None);
/// a browser uses the microphone now
static MIC: AtomicBool = AtomicBool::new(false);
pub fn tell(d: Do) { if let Some(t) = &*TX.hold() { let _ = t.send(d); } }
fn browser(exe: &str) -> bool { let e = exe.to_lowercase(); ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi"].iter().any(|b| e.contains(b)) }
/// every 2 s from the watch on the microphone: is there a reason to look for a call?
pub fn hint(users: &[String]) { let mic = users.iter().any(|u| browser(u)); MIC.store(mic, Relaxed); if mic || name(&title(unsafe { GetForegroundWindow() }).0).is_some() { tell(Do::Look); } }
/// the name of the call in the title of a browser window or tab: its code, or the name of the meeting
fn name(title: &str) -> Option<String> {
    let t = title.strip_prefix("Google Meet - ").unwrap_or(title); let t = t.strip_prefix("Meet – ").or(t.strip_prefix("Meet - "))?; let is = |s: &str| ["Chrome", "Edge", "Firefox", "Brave", "Opera", "Vivaldi", "Chromium"].iter().any(|b| s.contains(b));
    let end = [" - ", " — "].iter().filter_map(|d| t.rfind(d)).max().filter(|i| is(&t[*i..])).unwrap_or(t.len()); Some(t[..end].trim().to_string()).filter(|s| !s.is_empty())
}
/// what a button of the page is, from the words it has for a screen reader. Its key (Ctrl + D, Ctrl + E) is the same in every language; what it does next, and so what is on now, needs words: English, Chinese, Malay
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Mic(Option<bool>), Cam(Option<bool>), Leave }
const LEAVE: &[&str] = &["leave call", "退出通话", "离开通话", "退出通話", "離開通話", "結束通話", "tinggalkan panggilan", "keluar dari panggilan", "keluar daripada panggilan"];
fn kind(s: &str) -> Option<Kind> {
    let l = s.trim().to_lowercase(); if LEAVE.contains(&l.as_str()) { return Some(Kind::Leave); } let has = |k: &[&str]| k.iter().any(|k| l.contains(k)); let key: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let on = if has(&["turn off", "关闭", "關閉", "matikan"]) { Some(true) } else if has(&["turn on", "打开", "开启", "開啟", "hidupkan"]) { Some(false) } else { None };
    if key.contains("ctrl+d") || on.is_some() && has(&["microphone", "麦克风", "麥克風", "mikrofon"]) { Some(Kind::Mic(on)) } else if key.contains("ctrl+e") && !key.contains("ctrl+enter") || on.is_some() && has(&["camera", "摄像头", "相机", "攝影機", "相機", "kamera"]) { Some(Kind::Cam(on)) } else { None }
}
type El = IUIAutomationElement;
#[derive(Default)]
struct Buttons { mic: Option<El>, cam: Option<El>, leave: Option<El>, /// the title of the page itself: the window adds more to it
    page: String }
impl Buttons {
    /// none of them, or what they say now; an error when the page has thrown one away
    fn read(&self) -> Result<(Option<bool>, Option<bool>, bool)> {
        let on = |e: &Option<El>| -> Result<Option<bool>> { let Some(e) = e else { return Ok(None) }; let n = unsafe { e.CurrentName()? }.to_string(); match kind(&n) { Some(Kind::Mic(o) | Kind::Cam(o)) => Ok(o), _ => Err(Error::from(E_FAIL)) } };
        let leave = match &self.leave { Some(e) => { if kind(&unsafe { e.CurrentName()? }.to_string()) != Some(Kind::Leave) { return Err(Error::from(E_FAIL)); } true } None => false }; Ok((on(&self.mic)?, on(&self.cam)?, leave))
    }
}
struct Eyes { a: IUIAutomation, want: IUIAutomationCondition, page: IUIAutomationCondition }
impl Eyes {
    unsafe fn new() -> Result<Eyes> {
        let a: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL)?; let part = PropertyConditionFlags(PropertyConditionFlags_IgnoreCase.0 | PropertyConditionFlags_MatchSubstring.0);
        let words = ["ctrl", "microphone", "camera", "麦克风", "麥克風", "摄像头", "相机", "攝影機", "相機", "mikrofon", "kamera"].iter().chain(LEAVE); let mut any: Option<IUIAutomationCondition> = None;
        for w in words { let c = a.CreatePropertyConditionEx(UIA_NamePropertyId, &VARIANT::from(BSTR::from(*w)), part)?; any = Some(match any { Some(x) => a.CreateOrCondition(&x, &c)?, None => c }); }
        let button = a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?; let want = a.CreateAndCondition(&button, &any.unwrap())?; let page = a.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(BSTR::from("RootWebArea")))?; Ok(Eyes { a, want, page })
    }
    /// the buttons of the page a window shows
    unsafe fn buttons(&self, h: HWND) -> Result<Buttons> {
        // only inside the page: the browser has a button of its own with Ctrl + D, for its favourites
        let doc = self.a.ElementFromHandle(h)?.FindFirst(TreeScope_Descendants, &self.page)?; let v = doc.FindAll(TreeScope_Descendants, &self.want)?; let mut b = Buttons { page: doc.CurrentName()?.to_string(), ..Default::default() };
        for i in 0..v.Length()?.min(100) { let e = v.GetElement(i)?; let slot = match kind(&e.CurrentName().unwrap_or_default().to_string()) { Some(Kind::Mic(_)) => &mut b.mic, Some(Kind::Cam(_)) => &mut b.cam, Some(Kind::Leave) => &mut b.leave, None => continue }; if slot.is_none() { *slot = Some(e); } } Ok(b)
    }
    /// the row of tabs of a browser window: found once, because looking for it can lead through the whole page
    unsafe fn strip(&self, h: HWND) -> Result<El> { self.a.ElementFromHandle(h)?.FindFirst(TreeScope_Descendants, &self.a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_TabControlTypeId.0))?) }
    /// the tab of the call. Browsers write more behind the title of the page, such as how much memory it uses
    unsafe fn tab(&self, strip: &El, page: &str) -> Result<Option<El>> { let v = strip.FindAll(TreeScope_Descendants, &self.a.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_TabItemControlTypeId.0))?)?; Ok((0..v.Length()?).filter_map(|i| v.GetElement(i).ok()).find(|e| e.CurrentName().is_ok_and(|n| n.to_string().starts_with(page)))) }
}
unsafe fn windows_of_browsers() -> Vec<HWND> { unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { if IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 { (*(l.0 as *mut Vec<HWND>)).push(h); } TRUE } let mut v: Vec<HWND> = vec![]; let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize)); v.retain(|h| browser(&exe_of(*h))); v }
/// a call that runs: its window, its buttons, the row of tabs, and how often nothing was seen of it
struct Call { h: HWND, who: String, /// the title of its page
    page: String, b: Buttons, strip: Option<El>, lost: u32, seen: Instant, /// its page is in front, since when
    front: Option<Instant> }
/// does this look at the page mean that a call runs? `said`: the words of its buttons are known, so a missing "Leave" means that nobody has joined yet
fn joined(leave: bool, found: bool, said: bool, mic: bool) -> bool { leave || mic && !(found && said) }
unsafe fn find(e: &Eyes) -> Option<Call> {
    for h in windows_of_browsers() { let Some(who) = name(&title(h).0) else { continue }; let b = e.buttons(h).unwrap_or_default(); let said = b.read().is_ok_and(|r| r.0.is_some() || r.1.is_some());
        let on = |b: &Buttons, said| joined(b.leave.is_some(), b.mic.is_some() || b.cam.is_some(), said, MIC.load(Relaxed));
        // without "Leave" it may be the page before you join, still being built: only what stays so for 2 s is a call
        let (mut b, mut said) = (b, said); for _ in 0..2 { if b.leave.is_some() || !on(&b, said) { break; } std::thread::sleep(Duration::from_secs(1)); b = e.buttons(h).unwrap_or_default(); said = b.read().is_ok_and(|r| r.0.is_some() || r.1.is_some()); }
        if on(&b, said) { let page = Some(b.page.clone()).filter(|p| name(p).is_some()).unwrap_or(format!("Meet – {who}")); return Some(Call { h, who: name(&page).unwrap_or(who), page, b, strip: None, lost: 0, seen: Instant::now(), front: Some(Instant::now() - Duration::from_secs(1)) }); } } None
}
impl Call {
    /// what can be said about the call now; none = it is over
    unsafe fn look(&mut self, e: &Eyes) -> Option<Meet> {
        let mic = MIC.load(Relaxed); let bare = Meet { who: self.who.clone(), ..Default::default() };
        if name(&title(self.h).0).is_some() {
            // a page that just came to the front is being built: a question now would be answered only after 3 s
            if self.front.get_or_insert_with(Instant::now).elapsed() < Duration::from_millis(350) { return Some(bare); }
            if let Ok((m, c, true)) = self.b.read() { self.lost = 0; return Some(Meet { who: self.who.clone(), mic: m, cam: c, end: true }); }
            self.b = e.buttons(self.h).unwrap_or_default(); let r = self.b.read().unwrap_or_default(); if r.2 { self.lost = 0; return Some(Meet { who: self.who.clone(), mic: r.0, cam: r.1, end: true }); }
            if joined(false, self.b.mic.is_some() || self.b.cam.is_some(), r.0.is_some() || r.1.is_some(), mic) { self.lost = 0; return Some(Meet { mic: r.0, cam: r.1, ..bare }); }
            self.lost += 1; return (self.lost < 4).then_some(bare);
        }
        // another tab is in front: the call goes on as long as its tab is there
        self.b = Buttons::default(); if self.front.take().is_none() && self.lost == 0 && self.seen.elapsed() < Duration::from_secs(2) { return Some(bare); } self.seen = Instant::now(); let mut rows = false;
        for h in std::iter::once(self.h).chain(windows_of_browsers()) { if !IsWindow(h).as_bool() { continue; }
            if h != self.h && name(&title(h).0).is_some() { self.h = h; self.strip = None; self.lost = 0; self.front = Some(Instant::now()); return Some(bare); }
            let s = if h == self.h { self.strip.take() } else { None }.or_else(|| e.strip(h).ok()); if let Some(s) = s { let t = e.tab(&s, &self.page); rows |= t.is_ok(); if let Ok(Some(_)) = t { self.h = h; self.strip = Some(s); self.lost = 0; return Some(bare); } } }
        // its tab is closed. A browser whose tabs cannot be read: the microphone decides
        self.lost += 1; (self.lost < 2 || mic && !rows).then_some(bare)
    }
    /// brings the page to the front, also out of a tab behind another one
    unsafe fn open(&mut self, e: &Eyes) { if name(&title(self.h).0).is_none() { if let Some(t) = self.strip.take().or_else(|| e.strip(self.h).ok()).and_then(|s| e.tab(&s, &self.page).ok().flatten()) { let _ = t.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()); } } if IsIconic(self.h).as_bool() { let _ = ShowWindow(self.h, SW_RESTORE); } let _ = SetForegroundWindow(self.h); }
    unsafe fn press(&mut self, d: Do) {
        let b = match d { Do::Mic => &self.b.mic, Do::Cam => &self.b.cam, _ => &self.b.leave }; let Some(b) = b else { return log("meet: that button is not there") };
        let Err(x) = b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).and_then(|p| p.Invoke()) else { return }; log(&format!("meet: the button cannot be pressed: {x}"));
        // its key instead, and only into the Meet page itself
        let k = match d { Do::Mic => VK_D, Do::Cam => VK_E, _ => return }; let was = GetForegroundWindow(); let _ = SetForegroundWindow(self.h); std::thread::sleep(Duration::from_millis(120));
        if GetForegroundWindow() == self.h && name(&title(self.h).0).is_some() { let key = |v: VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: v, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } }; SendInput(&[key(VK_CONTROL, false), key(k, false), key(k, true), key(VK_CONTROL, true)], std::mem::size_of::<INPUT>() as i32); std::thread::sleep(Duration::from_millis(80)); }
        let _ = SetForegroundWindow(was);
    }
}
pub fn start() {
    let (t, r) = std::sync::mpsc::channel(); *TX.hold() = Some(t);
    small_thread("meet", move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let e = match Eyes::new() { Ok(e) => e, Err(x) => return log(&format!("meet: {x}")) }; let mut call: Option<Call> = None; let mut last: Option<Meet> = None; let mut soon = 0;
        loop {
            let d = if call.is_some() { match r.recv_timeout(Duration::from_millis(if soon > 0 { 120 } else { 450 })) { Ok(d) => Some(d), Err(RecvTimeoutError::Timeout) => None, Err(_) => return } } else { match r.recv() { Ok(d) => Some(d), Err(_) => return } }; soon = (soon - 1).max(0);
            if call.is_none() { call = find(&e); } let Some(c) = &mut call else { continue };
            match d { Some(Do::Open) => c.open(&e), Some(d) if d != Do::Look => { c.press(d); soon = 5; } _ => {} }
            let now = c.look(&e); if now.is_none() { call = None; } if now != last { last = now.clone(); send(Ev::Meet(now)); }
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_meet_window_is_known_by_its_title() {
        assert_eq!(name("Meet – abc-defg-hij - Google Chrome").as_deref(), Some("abc-defg-hij")); assert_eq!(name("Meet - Weekly sync - Work - Microsoft\u{200b} Edge").as_deref(), Some("Weekly sync - Work")); assert_eq!(name("Google Meet - Google Chrome"), None); assert_eq!(name("Meet the team - Google Chrome"), None); assert_eq!(name("Meet – abc-defg-hij - Memory usage - 99 MB").is_some(), true);
    }
    #[test] fn a_meet_call_has_a_name() {
        use super::name as m; assert_eq!(m("Meet – abc-defg-hij - Google Chrome").as_deref(), Some("abc-defg-hij")); assert_eq!(m("Google Meet - Meet – Team - weekly").as_deref(), Some("Team - weekly")); assert_eq!(m("Meet – Study group — Mozilla Firefox").as_deref(), Some("Study group"));
        for s in ["Google Meet - Google Chrome", "Meet the team - Google Chrome", "Meet – ", ""] { assert_eq!(m(s), None, "{s}"); }
    }
    #[test] fn the_buttons_say_what_is_on() {
        for (s, k) in [("Turn off microphone (ctrl + d)", Kind::Mic(Some(true))), ("Turn on microphone (ctrl + d)", Kind::Mic(Some(false))), ("关闭摄像头 (ctrl + e)", Kind::Cam(Some(true))), ("开启麦克风（Ctrl + D）", Kind::Mic(Some(false))), ("關閉麥克風 (ctrl + d)", Kind::Mic(Some(true))), ("Matikan kamera (ctrl + e)", Kind::Cam(Some(true))), ("Hidupkan mikrofon (ctrl + d)", Kind::Mic(Some(false))), ("Wyłącz mikrofon (ctrl + d)", Kind::Mic(None)), ("Leave call", Kind::Leave), ("退出通话", Kind::Leave), ("Tinggalkan panggilan", Kind::Leave)] { assert_eq!(kind(s), Some(k), "{s}"); }
        for s in ["Mute Ana's microphone", "Microphone settings", "Leave call and report", "Share screen", "Turn on captions (c)", "Send (ctrl + enter)", ""] { assert_eq!(kind(s), None, "{s}"); }
    }
    /// the page before you join has the same two buttons, but it is no call; and a muted microphone ends none
    #[test] fn a_call_begins_when_you_have_joined() { assert!(joined(true, true, true, false) && joined(true, true, true, true)); assert!(!joined(false, true, true, true) && !joined(false, false, false, false)); assert!(joined(false, true, false, true) && joined(false, false, false, true), "a language or a browser we cannot read: the microphone decides"); }
    /// a page that is open now: finds the call, presses its buttons `PLAYISLAND_MEET` times each, tells how long every answer took, then only listens. "open" brings its tab back, "leave" as the last word ends the call
    #[test] #[ignore = "needs an open Meet page"] fn presses_a_real_page() {
        let n = std::env::var("PLAYISLAND_MEET").unwrap_or_default(); let times: usize = n.split(' ').next().and_then(|x| x.parse().ok()).unwrap_or(0); let secs: u64 = n.split(' ').nth(1).and_then(|x| x.parse().ok()).unwrap_or(5); MIC.store(n.contains("mic"), Relaxed); let r = crate::events::channel(); start();
        let wait = |ms: u64| { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { if let Ok(Ev::Meet(m)) = r.recv_timeout(Duration::from_millis(5)) { return Some(m); } } None };
        let t = Instant::now(); let mut now = None; while now.is_none() && t.elapsed().as_secs() < if n.contains("waits") { 8 } else { 20 } { tell(Do::Look); now = wait(500).flatten(); } let Some(mut now) = now else { if n.contains("waits") { return println!("no call, as it should be"); } panic!("no call was found") }; assert!(!n.contains("waits"), "the page before joining counts as a call"); println!("found after {} ms: mic {:?} cam {:?} end {}", t.elapsed().as_millis(), now.mic, now.cam, now.end);
        while let Some(Some(m)) = wait(1500) { println!("then mic {:?} cam {:?} end {}", m.mic, m.cam, m.end); now = m; }
        for d in [Do::Mic, Do::Cam] { let mut ms = vec![]; for _ in 0..times { let of = |m: &Meet| if d == Do::Mic { m.mic } else { m.cam }; let was = of(&now); let t = Instant::now(); tell(d); while of(&now) == was && t.elapsed().as_secs() < 3 { if let Some(Some(m)) = wait(200) { now = m; } } ms.push(if of(&now) != was { t.elapsed().as_millis() as i64 } else { -1 }); std::thread::sleep(Duration::from_millis(300)); } println!("{d:?}: {ms:?} ms"); }
        let t = Instant::now(); while t.elapsed().as_secs() < secs { if let Some(m) = wait(300) { println!("{:.1} s: {:?}", t.elapsed().as_secs_f32(), m.map(|m| (m.mic, m.cam, m.end))); } } if n.contains("open") { let t = Instant::now(); tell(Do::Open); loop { if let Some(Some(m)) = wait(300) { if m.end { println!("its tab is in front again after {} ms", t.elapsed().as_millis()); break; } } assert!(t.elapsed().as_secs() < 5, "the tab did not come back"); } }
        if n.ends_with("leave") { let t = Instant::now(); tell(Do::Leave); while t.elapsed().as_secs() < 5 { if let Some(None) = wait(300) { println!("over after {} ms", t.elapsed().as_millis()); return; } } panic!("the call did not end"); }
    }
}
