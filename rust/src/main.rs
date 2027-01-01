#![cfg_attr(not(test), windows_subsystem = "windows")]
mod agents; mod anim; mod app; mod ask; mod auth; mod balls; mod bars; mod behind; mod blur; mod brain; mod buds; mod clip; mod connect; mod covers; mod discord; mod events; mod gfx; mod glance; mod digits; mod drop; mod ears;
mod glass; mod island; mod jelly; #[cfg(test)] mod keys; mod lang; mod lenovo; mod live; mod lock; mod lyrics; mod material; mod media; mod meet; mod model; mod mouse; mod needs;
mod pip; mod orb; mod pointer; mod quick; mod notes; mod online; mod queue; mod remove; mod shots; mod signs; mod sound; mod speech; mod spring; mod stack; mod sys; mod tools; mod util; mod video; mod views; mod work;
#[cfg(test)] mod promo;
use std::path::PathBuf;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let arg = |k: &str| a.iter().position(|x| x == k); let next = |k: &str| arg(k).and_then(|i| a.get(i + 1)).cloned();
    if let Some(n) = next("--hook") { return agents::hook(&n, arg("--hook").and_then(|i| a.get(i + 2)).cloned()); }
    if let Some(s) = next("--approve") { return agents::approve(s == "on"); }
    if arg("--keys").is_some() { return lenovo::probe(); }
    if let Some(q) = next("--ask") { return brain::probe(&q); }
    if arg("--statusline").is_some() { return agents::status_line(); }
    if a.get(1).map_or(false, |s| s.ends_with("shots")) {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); } let g = gfx::Gfx::new().expect("graphics"); let p = |i: usize| a.get(i).map(PathBuf::from);
        if a[1] == "--shots" && arg("orb").is_some() { shots::orbs(&g, &p(2).unwrap(), None) } else if a[1] == "--shots" && arg("cards").is_some() { shots::asked(&g, &p(2).unwrap(), None) } else if a[1] == "--shots" { shots::run(&g, &p(2).unwrap(), p(3).as_deref()) } else { shots::lock(&g, &p(2).unwrap(), &p(3).unwrap(), p(4).as_deref(), arg("glass").is_some()) } return;
    }
    // after a crash, also one that Windows saw: later each time, and not for ever. The stopped copy still holds the name for a moment
    if arg("--restarted").is_some() { match util::start_again(&util::data_dir(), util::unix()) {
        Some((s, n)) => { util::log(&format!("starting again after an error, number {} in 10 minutes", n + 1)); if n >= 2 { app::PLAIN.store(true, std::sync::atomic::Ordering::Relaxed); util::log("without glass this time, in case the graphics driver is the reason"); } std::thread::sleep(std::time::Duration::from_secs(s)); }
        None => return util::log("too many errors in 10 minutes: PlayIsland stays off until you start it"),
    } }
    // one copy only
    let _m = util::alone(windows::core::w!("Local\\PlayIslandScreen"), if arg("--restarted").is_some() { 20 } else { 0 }); if _m.is_none() && arg("--bench").is_none() { util::log("another PlayIsland is running"); return; }
    // an old copy, started by something the move to the new names did not reach, is ended; this one then holds its name too, so no old one can start later
    let bench = arg("--bench").is_some(); /* the benchmark runs beside a real island and leaves it alone */ let _old = if bench { None } else { util::alone(util::old::ALONE, 0).or_else(|| { util::log("ending an old copy"); for (pid, _, n) in sys::processes() { if n == util::old::EXE { needs::stop(pid); } } util::alone(util::old::ALONE, 6) }) }; if _old.is_none() && !bench { util::log("an old copy is still running, so this one stops"); return; }
    std::panic::set_hook(Box::new(|i| { util::log(&format!("error: {i}")); if std::thread::current().name() == Some("main") && !glass::GUARD.load(std::sync::atomic::Ordering::Relaxed) { app::come_back(); app::die(); } }));
    if let Err(e) = app::run(app::Opts { logon: arg("--logon").is_some(), demo: next("--lock-demo").and_then(|s| s.parse().ok()), bench: next("--bench") }) { util::log(&format!("stopped: {e}")); app::come_back(); app::die(); }
}
