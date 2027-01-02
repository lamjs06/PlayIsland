use std::path::PathBuf;
use windows::{core::*, Win32::Foundation::*, Win32::Storage::FileSystem::*, Win32::System::Threading::*};
/// The names of before 2.1.1. Settings moves an old install to the new names; here they only serve to recognise an old copy
pub mod old { pub const EXE: &str = "FakeLockR.exe"; pub const KEY: &str = "FakeLock"; pub const ALONE: windows::core::PCWSTR = windows::core::w!("Local\\FakeLockScreen"); }
/// the PATH of this PC or of this user as it is now: a program keeps the one from its start
pub fn path_var(machine: bool) -> String { unsafe {
    use windows::Win32::System::Registry::*; let (k, s, n) = (if machine { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }, HSTRING::from(if machine { "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment" } else { "Environment" }), HSTRING::from("Path"));
    let mut z = 0u32; if RegGetValueW(k, &s, &n, RRF_RT_REG_SZ, None, None, Some(&mut z)).is_err() { return String::new(); } let mut b = vec![0u16; z as usize / 2 + 1]; let mut z = (b.len() * 2) as u32; if RegGetValueW(k, &s, &n, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut z)).is_err() { return String::new(); }
    String::from_utf16_lossy(&b).trim_end_matches('\0').to_string()
} }
/// folder with style.json, password.txt, face.dat: beside the exe when installed, else the installed copy
pub fn data_dir() -> PathBuf {
    static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        if let Ok(d) = std::env::var("PLAYISLAND_DATA") { return d.into(); }
        let e = std::env::current_exe().unwrap_or_default(); let d = e.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        if d.join("style.json").exists() { d } else { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("PlayIsland") }
    }).clone()
}
/// folder of this program: the GitHub install keeps programs and data together; the Store package keeps programs here and data in LocalAppData
pub fn app_dir() -> PathBuf {
    static D: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    D.get_or_init(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default()).clone()
}
/// a file that ships with the app: next to the program, or in the data folder of an older install
pub fn shipped(name: &str) -> PathBuf {
    let a = app_dir().join(name); if a.exists() { a } else { data_dir().join(name) }
}
/// agent state lives in the user folder: apps like Claude get a private copy of AppData, and their hooks would write into that
pub fn agents_dir() -> PathBuf { PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join(".playisland").join("agents") }
/// one line in the log, with the feature it is about: "[buds] mode 1". The same line comes at most 3 times in 10 minutes, so a part that fails again and again cannot fill it
#[track_caller]
pub fn log(s: &str) {
    static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None); let file = std::panic::Location::caller().file(); let Some(more) = SEEN.hold().get_or_insert_with(Default::default).ask(s, unix()) else { return };
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() }; let more = if more > 0 { format!(" (and {more} times more before)") } else { String::new() };
    write_log(&data_dir(), &format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {}{more}\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds, tagged(file, s)));
}
/// never more than two files of 1 MB
fn write_log(dir: &std::path::Path, line: &str) {
    use std::io::Write; let p = dir.join("log-rust.txt"); if std::fs::metadata(&p).map_or(false, |m| m.len() > 1_000_000) { let _ = std::fs::rename(&p, dir.join("log-rust.old.txt")); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { /* one write for the whole line: threads do not mix */ let _ = f.write_all(line.as_bytes()); }
}
/// the feature is what stands before the first ": ", else the source file
fn tagged(file: &str, s: &str) -> String {
    let own = s.split_once(": ").filter(|(a, _)| !a.is_empty() && a.len() <= 16 && a.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')); let (tag, s) = own.unwrap_or((file.rsplit(['\\', '/']).next().unwrap_or(file).trim_end_matches(".rs"), s));
    let s = s.replace(['\r', '\n'], " "); if s.chars().count() > 600 { format!("[{tag}] {}…", s.chars().take(600).collect::<String>()) } else { format!("[{tag}] {s}") }
}
/// how often each line came since its first time
#[derive(Default)]
struct Seen(std::collections::HashMap<String, (f64, u32)>);
impl Seen { /// None: not again now. Else how many were left out since it was last written
    fn ask(&mut self, s: &str, now: f64) -> Option<u32> {
        if self.0.len() > 400 { self.0.retain(|_, x| now - x.0 < 600.0); if self.0.len() > 400 { self.0.clear(); } }
        let x = self.0.entry(s.to_string()).or_insert((now, 0)); if now - x.0 >= 600.0 || now < x.0 { let more = x.1.saturating_sub(3); *x = (now, 1); return Some(more); } x.1 += 1; (x.1 <= 3).then_some(0)
    }
}
#[cfg(test)]
#[test] fn the_log_stays_small() {
    assert_eq!(tagged("src\\buds.rs", "buds: mode 1"), "[buds] mode 1"); assert_eq!(tagged("src/lenovo.rs", "LENOVO_GAMEZONE_EVENT: 3"), "[lenovo] LENOVO_GAMEZONE_EVENT: 3"); assert_eq!(tagged("src/app.rs", "a\nb"), "[app] a b"); assert!(tagged("a.rs", &"好".repeat(5000)).chars().count() < 610);
    let mut s = Seen::default(); let n = (0..1000).filter(|i| s.ask("the same error", *i as f64).is_some()).count(); assert_eq!(n, 6, "3 in the first 10 minutes, 3 in the next"); let mut s = Seen::default(); for i in 0..5 { s.ask("x", i as f64); } assert_eq!(s.ask("x", 700.0), Some(2)); for i in 0..5000 { s.ask(&i.to_string(), 700.0); } assert!(s.0.len() <= 401);
    let d = std::env::temp_dir().join(format!("playisland-log-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let line = "x".repeat(999) + "\n"; for _ in 0..3500 { write_log(&d, &line); }
    let all: Vec<u64> = std::fs::read_dir(&d).unwrap().map(|f| f.unwrap().metadata().unwrap().len()).collect(); assert_eq!(all.len(), 2); assert!(all.iter().all(|n| *n <= 1_001_000)); std::fs::remove_dir_all(&d).unwrap();
}
/// a lock that still works when the thread that had it died: one broken part must not take the others along
pub trait Hold<T> { fn hold(&self) -> std::sync::MutexGuard<'_, T>; }
impl<T> Hold<T> for std::sync::Mutex<T> { fn hold(&self) -> std::sync::MutexGuard<'_, T> { self.lock().unwrap_or_else(|e| e.into_inner()) } }
/// an answer of Windows, at most 20 s later. `get` waits for ever when the service behind it hangs
pub fn soon<A: Soon>(op: Result<A>) -> Result<A::Out> { wait_for(op?, std::time::Duration::from_secs(20)) }
fn wait_for<A: Soon>(op: A, most: std::time::Duration) -> Result<A::Out> { let t = std::time::Instant::now(); while op.busy()? { if t.elapsed() > most { op.stop(); return Err(Error::new(ERROR_TIMEOUT.to_hresult(), "Windows did not answer")); } std::thread::sleep(std::time::Duration::from_millis(if t.elapsed().as_millis() < 50 { 1 } else { 10 })); } op.out() }
pub trait Soon { type Out; fn busy(&self) -> Result<bool>; fn stop(&self); fn out(&self) -> Result<Self::Out>; }
macro_rules! soon { ($([$($g:tt)*] $t:ty => $o:ty;)*) => { $(impl $($g)* Soon for $t { type Out = $o; fn busy(&self) -> Result<bool> { Ok(self.Status()? == windows::Foundation::AsyncStatus::Started) } fn stop(&self) { let _ = self.Cancel(); } fn out(&self) -> Result<$o> { self.GetResults() } })* } }
soon! { [<T: RuntimeType + 'static>] windows::Foundation::IAsyncOperation<T> => T; [] windows::Foundation::IAsyncAction => (); [] windows::Storage::Streams::DataReaderLoadOperation => u32; [] windows::Storage::Streams::DataWriterStoreOperation => u32; }
/// what a program said
pub struct Ran { pub ok: bool, pub out: String, pub err: String }
/// runs a program without a window to its end. One that takes longer than `secs` is closed
pub fn run_for(c: &mut std::process::Command, secs: u64) -> std::io::Result<Ran> {
    use std::{io::Read, process::Stdio, time::*}; let mut p = hidden(c).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    fn all(r: Option<impl Read + Send + 'static>) -> std::sync::mpsc::Receiver<String> { let (t, x) = std::sync::mpsc::channel(); small_thread("output", move || { let mut b = vec![]; if let Some(r) = r { let _ = r.take(1 << 20).read_to_end(&mut b); } let _ = t.send(String::from_utf8_lossy(&b).into_owned()); }); x }
    let (o, e) = (all(p.stdout.take()), all(p.stderr.take())); let t = Instant::now();
    let ok = loop { match p.try_wait()? { Some(s) => break s.success(), None if t.elapsed().as_secs() >= secs => { let _ = p.kill(); let _ = p.wait(); return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("no end after {secs} s"))); } None => std::thread::sleep(Duration::from_millis(20)) } };
    // a child of it may keep the pipe open
    let get = |r: std::sync::mpsc::Receiver<String>| r.recv_timeout(Duration::from_secs(1)).unwrap_or_default(); Ok(Ran { ok, out: get(o), err: get(e) })
}
#[cfg(test)]
mod outside {
    use super::*; use std::{process::Command, time::*};
    #[test] fn a_program_that_hangs_is_closed() { let t = Instant::now(); let e = run_for(Command::new("ping").args(["-n", "30", "127.0.0.1"]), 1).err().unwrap(); assert_eq!(e.kind(), std::io::ErrorKind::TimedOut); assert!(t.elapsed().as_secs() < 4); let r = run_for(Command::new("cmd").args(["/c", "echo hi& exit 3"]), 10).unwrap(); assert!(!r.ok && r.out.trim() == "hi"); assert!(run_for(&mut Command::new("no-such-program-here"), 1).is_err()); }
    #[test] fn windows_that_never_answers_is_left() {
        struct Dead(std::cell::Cell<bool>); impl Soon for &Dead { type Out = (); fn busy(&self) -> Result<bool> { Ok(true) } fn stop(&self) { self.0.set(true) } fn out(&self) -> Result<()> { Ok(()) } }
        let d = Dead(Default::default()); assert!(wait_for(&d, Duration::from_millis(60)).is_err()); assert!(d.0.get());
    }
    /// a part that dies while it holds a lock: the rest goes on and can use the lock
    #[test] fn a_thread_that_dies_takes_nothing_along() { static M: std::sync::Mutex<u32> = std::sync::Mutex::new(1); small_thread("test", || { let mut m = M.hold(); *m = 2; panic!("on purpose") }); let t = Instant::now(); while *M.hold() != 2 && t.elapsed().as_secs() < 5 { std::thread::sleep(Duration::from_millis(5)); } std::thread::sleep(Duration::from_millis(50)); assert_eq!(*M.hold(), 2); }
}
/// after a crash: how long to wait before this start, and how many there were in the last 10 minutes. None: five already, or they cannot be counted. Then it stays off until somebody starts it
pub fn start_again(dir: &std::path::Path, now: f64) -> Option<(u64, usize)> {
    let f = dir.join("restarts.txt"); let mut v: Vec<f64> = std::fs::read_to_string(&f).unwrap_or_default().lines().filter_map(|l| l.trim().parse().ok()).filter(|t: &f64| (0.0..600.0).contains(&(now - t))).collect(); let n = v.len(); if n >= 5 { return None; }
    v.push(now); std::fs::write(&f, v.iter().map(|t| format!("{t}\n")).collect::<String>()).ok()?; Some((2 << n, n))
}
#[cfg(test)]
#[test] fn a_crash_never_loops() {
    let d = std::env::temp_dir().join(format!("playisland-again-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); assert_eq!(start_again(&d, 0.0), None, "no folder to count in"); std::fs::create_dir_all(&d).unwrap();
    let mut t = 1000.0; let mut waits = vec![]; while let Some((s, _)) = start_again(&d, t) { waits.push(s); t += s as f64 + 3.0; assert!(waits.len() < 9); } assert_eq!(waits, [2, 4, 8, 16, 32]); assert_eq!(start_again(&d, t + 60.0), None);
    assert_eq!(start_again(&d, t + 700.0), Some((2, 0)), "a new chance later"); std::fs::write(d.join("restarts.txt"), "x\n\n-5\nNaN\n1e999\n").unwrap(); assert_eq!(start_again(&d, 9e8), Some((2, 0)), "garbage counts for nothing"); std::fs::remove_dir_all(&d).unwrap();
}
/// one copy only: the name is ours, or None if another copy holds it. After a restart the stopped copy can hold it for some more seconds
pub fn alone(name: PCWSTR, secs: u64) -> Option<HANDLE> { unsafe { let t = std::time::Instant::now(); loop { if let Ok(m) = CreateMutexW(None, true, name) { if GetLastError() != ERROR_ALREADY_EXISTS { return Some(m); } let _ = CloseHandle(m); } /* an error: a copy with more rights holds it */ if t.elapsed().as_secs() >= secs { return None; } std::thread::sleep(std::time::Duration::from_millis(200)); } } }
#[cfg(test)]
#[test] fn the_new_copy_waits_for_the_old_one() { let n = HSTRING::from(format!("Local\\PlayIslandTest{}", std::process::id())); let p = PCWSTR(n.as_ptr()); let a = alone(p, 0).unwrap(); assert!(alone(p, 0).is_none()); let h = a.0 as isize; std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(500)); unsafe { let _ = CloseHandle(HANDLE(h as _)); } }); let b = alone(p, 5); assert!(b.is_some()); unsafe { let _ = CloseHandle(b.unwrap()); }
    // a name that is taken by something else gives an error and no handle: that is no success
    let e = unsafe { CreateEventW(None, false, false, p) }.unwrap(); assert!(alone(p, 0).is_none()); unsafe { let _ = CloseHandle(e); } }
pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn read_json(p: &std::path::Path) -> Option<serde_json::Value> { serde_json::from_str(std::fs::read_to_string(p).ok()?.trim_start_matches('\u{feff}')).ok() }
/// the settings. A file that cannot be read as settings goes aside as style.json.bad and the defaults count; Settings may be writing it right now, so it gets a second
pub fn settings(dir: &std::path::Path) -> serde_json::Value {
    let f = dir.join("style.json"); for i in 0..10 { if i > 0 { std::thread::sleep(std::time::Duration::from_millis(if cfg!(test) { 5 } else { 100 })); } match std::fs::read(&f) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => return serde_json::json!({}), _ => {} } if let Some(v) = read_json(&f).filter(|v| v.is_object()) { return v; } }
    if std::fs::read(&f).is_ok() { crate::needs::aside(&f, "not settings, the defaults count now"); } else { log("settings: style.json cannot be opened, the defaults count now"); } serde_json::json!({})
}
#[cfg(test)]
#[test] fn broken_settings_are_kept_aside() {
    let d = std::env::temp_dir().join(format!("playisland-style-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let f = d.join("style.json"); assert_eq!(settings(&d), serde_json::json!({}), "a fresh install");
    let bad: [&[u8]; 6] = [b"", b"{\"glass\":tr", b"[1,2]", b"null", b"\xff\xfe{\x00}\x00", &[0; 300]]; for (i, b) in bad.iter().enumerate() { std::fs::write(&f, b).unwrap(); assert_eq!(settings(&d), serde_json::json!({})); assert!(!f.exists()); let n = std::fs::read_dir(&d).unwrap().count(); assert_eq!(n, i + 1, "every bad file is kept"); }
    std::fs::write(&f, "\u{feff}{\"shape\":\"notch\",\"islandHeight\":100}").unwrap(); assert_eq!(settings(&d)["shape"], "notch"); assert!(f.exists()); std::fs::remove_dir_all(&d).unwrap();
}
/// a changed folder calls `f`; the thread sleeps in the kernel until then
pub fn watch_dir(dir: PathBuf, subtree: bool, settle_ms: u64, mut f: impl FnMut() + Send + 'static) {
    small_thread("watch", move || unsafe {
        let Ok(h) = FindFirstChangeNotificationW(&HSTRING::from(dir.as_path()), subtree, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE) else { return };
        loop { if WaitForSingleObject(h, INFINITE) != WAIT_OBJECT_0 { return; } if settle_ms > 0 { std::thread::sleep(std::time::Duration::from_millis(settle_ms)); } if FindNextChangeNotification(h).is_err() { return; } f(); }
    });
}
/// calls `f` when a file grows or is written; blocks its thread.
/// shortcut: compares size and write time once a second, because Windows sends no folder event for a file that stays open
pub fn on_write(p: &std::path::Path, mut f: impl FnMut()) -> ! {
    let at = || std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok())); let mut last = at();
    loop { std::thread::sleep(std::time::Duration::from_secs(1)); let t = at(); if t != last { last = t; f(); } }
}
pub fn small_thread(name: &str, f: impl FnOnce() + Send + 'static) { let n = name.to_string(); let _ = std::thread::Builder::new().name(n.clone()).stack_size(512 << 10).spawn(move || { if std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err() { log(&format!("the part \"{n}\" stopped by an error; the rest goes on")); } }); }
pub fn unix() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }
pub fn local_offset() -> i64 { use windows::Win32::System::Time::*; let mut t = TIME_ZONE_INFORMATION::default(); let k = unsafe { GetTimeZoneInformation(&mut t) }; -60 * (t.Bias + if k == 2 { t.DaylightBias } else { t.StandardBias }) as i64 }
pub fn open(target: &str) { unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL); } }
/// the parts of Windows for films and for the camera light; the "N" editions do not have them
pub fn has_media() -> bool { static H: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *H.get_or_init(|| unsafe { use windows::Win32::System::LibraryLoader::*; let ok = [w!("mfplat.dll"), w!("mfsensorgroup.dll")].into_iter().all(|n| LoadLibraryExW(n, None, LOAD_LIBRARY_SEARCH_SYSTEM32).is_ok()); if !ok { log("Windows has no media parts here: no film wallpaper and no camera dot"); } ok }) }
pub fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000) }
pub fn http(url: &str) -> std::result::Result<String, Option<u16>> { http_bytes(url).and_then(|b| String::from_utf8(b).map_err(|_| None)) }
pub fn http_bytes(url: &str) -> std::result::Result<Vec<u8>, Option<u16>> {
    static A: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    match A.get_or_init(|| ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(10)).user_agent(concat!("PlayIsland/", env!("CARGO_PKG_VERSION"))).build()).get(url).call() {
        Ok(r) => { use std::io::Read; let mut s = vec![]; r.into_reader().take(8 << 20).read_to_end(&mut s).map_err(|_| None)?; Ok(s) }
        Err(ureq::Error::Status(c, _)) => Err(Some(c)), Err(_) => Err(None),
    }
}
pub fn url(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
