//! Turns what you say into text, with the speech recognition of Windows. It works only while the glass ball is there.
//! Windows sends the sound to Microsoft for this, if "Online speech recognition" is on; without it there is no text.
use crate::{events::*, util::*};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows::{core::*, Foundation::AsyncStatus, Media::SpeechRecognition::*, Win32::System::Com::*};
/// the ball that listens now; another number, or 0, ends the one before
static TURN: AtomicU32 = AtomicU32::new(0);
pub const OFF: &str = "Turn on online speech recognition in Windows";
pub fn stop() { TURN.store(0, Relaxed); }
fn hear(n: u32) -> Result<String> {
    // the language you type in now, if Windows can listen to it
    let zh = matches!(crate::sys::typing().as_str(), "拼" | "注"); let lang = SpeechRecognizer::SupportedTopicLanguages()?.into_iter().find(|l| l.LanguageTag().map_or(false, |t| t.to_string().starts_with("zh") == zh));
    let r = match (lang, SpeechRecognizer::SystemSpeechLanguage()) { (Some(l), Ok(own)) if !zh && own.LanguageTag()?.to_string().starts_with("en") => { let _ = l; SpeechRecognizer::Create(&own)? } (Some(l), _) => SpeechRecognizer::Create(&l)?, _ => SpeechRecognizer::new()? };
    r.Timeouts()?.SetInitialSilenceTimeout(windows::Foundation::TimeSpan { Duration: 60_000_000 })?; r.Timeouts()?.SetEndSilenceTimeout(windows::Foundation::TimeSpan { Duration: 13_000_000 })?;
    let c = soon(r.CompileConstraintsAsync())?; if c.Status()? != SpeechRecognitionResultStatus::Success { return Err(Error::new(HRESULT(0x80045509u32 as i32), "no dictation")); }
    // you see each word while you still speak
    let seen = r.HypothesisGenerated(&windows::Foundation::TypedEventHandler::new(move |_, a: &Option<SpeechRecognitionHypothesisGeneratedEventArgs>| { if let Some(a) = a { send(Ev::Hearing(n, a.Hypothesis()?.Text()?.to_string())); } Ok(()) }))?;
    let op = r.RecognizeAsync()?; let t = std::time::Instant::now();
    while op.Status()? == AsyncStatus::Started { if TURN.load(Relaxed) != n || t.elapsed().as_secs() > 60 { let _ = op.Cancel(); return Ok(String::new()); } std::thread::sleep(std::time::Duration::from_millis(30)); }
    let _ = r.RemoveHypothesisGenerated(seen); Ok(op.GetResults()?.Text()?.to_string())
}
/// listens until you stop speaking, then sends the words
pub fn listen(n: u32) {
    TURN.store(n, Relaxed); crate::sound::level_while(move || TURN.load(Relaxed) == n);
    small_thread("speech", move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let r = hear(n).map_err(|e| { log(&format!("speech: {e}")); if e.code().0 as u32 == 0x80045509 { OFF } else { "Windows could not listen" } }); let _ = TURN.compare_exchange(n, 0, Relaxed, Relaxed); send(Ev::Dictated(n, r)); });
}
