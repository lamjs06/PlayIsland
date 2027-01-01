//! The sound of a screen recording: what the speakers play, handed to ffmpeg through a pipe. ffmpeg cannot record it itself on Windows.
use crate::util::{log, small_thread};
use std::{io::Write, os::windows::io::FromRawHandle, time::{Duration, Instant}};
use windows::{core::*, Win32::{Foundation::*, Media::Audio::*, Storage::FileSystem::*, System::{Com::*, Pipes::*}}};

const RATE: u64 = 48000;
/// a left and a right sample of 16 bits
const FRAME: usize = 4;

/// makes the pipe and waits for ffmpeg in its own thread. Returns the name of the pipe
/// and when the sound starts, in microseconds since 1970: ffmpeg places the picture by it
pub fn start() -> Option<(String, u128)> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let name = format!(r"\\.\pipe\PlayIslandSound{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    let h = unsafe { CreateNamedPipeW(&HSTRING::from(&name), PIPE_ACCESS_OUTBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 20, 0, 0, None) };
    if h.is_invalid() { log("recording sound: no pipe"); return None; }
    let pipe = unsafe { std::fs::File::from_raw_handle(h.0) }; let (start, t) = (Instant::now(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_micros()); small_thread("rec-sound", move || feed(pipe, start)); Some((name, t))
}
/// lets the thread end if ffmpeg never opened the pipe
pub fn release(name: &str) { let _ = std::fs::File::open(name); }

/// silent frames to add before `new` frames that were just heard. Nothing arrives while nothing plays, so the clock fills the gaps
fn gap(written: u64, elapsed: u64, new: u64) -> u64 {
    let behind = elapsed.saturating_sub(written + new); let (allowed, keep) = if new > 0 { (RATE * 3 / 100, 0) } else { (RATE / 25, RATE / 50) }; // sound that is on its way gets its place
    if behind > allowed { behind - keep } else { 0 }
}

/// the start of a WAV file without an end
fn header() -> Vec<u8> {
    let mut h = b"RIFF\xff\xff\xff\xffWAVEfmt ".to_vec(); let n = |h: &mut Vec<u8>, v: u32| h.extend(v.to_le_bytes());
    n(&mut h, 16); n(&mut h, 1 | 2 << 16); n(&mut h, RATE as u32); n(&mut h, RATE as u32 * FRAME as u32); n(&mut h, FRAME as u32 | 16 << 16); h.extend(b"data\xff\xff\xff\xff"); h
}

/// one open speaker, and its id
struct Tap { id: String, c: IAudioClient, r: IAudioCaptureClient }
impl Drop for Tap { fn drop(&mut self) { unsafe { let _ = self.c.Stop(); } } }
fn speaker(e: &IMMDeviceEnumerator) -> Result<(IMMDevice, String)> { unsafe { let d = e.GetDefaultAudioEndpoint(eRender, eConsole)?; let p = d.GetId()?; let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); Ok((d, s)) } }
fn tap(e: &IMMDeviceEnumerator) -> Result<Tap> { let (d, id) = speaker(e)?; listen(&d, id, AUDCLNT_STREAMFLAGS_LOOPBACK) }
fn listen(d: &IMMDevice, id: String, how: u32) -> Result<Tap> { unsafe {
    let c: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
    let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 2, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * FRAME as u32, nBlockAlign: FRAME as u16, wBitsPerSample: 16, cbSize: 0 };
    c.Initialize(AUDCLNT_SHAREMODE_SHARED, how | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 20_000_000, 0, &f, None)?;
    let r = c.GetService()?; c.Start()?; Ok(Tap { id, c, r })
} }
impl Tap {
    /// everything heard since the last call
    fn read(&self, out: &mut Vec<u8>) -> Result<()> { unsafe {
        while self.r.GetNextPacketSize()? > 0 {
            let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0, 0); self.r.GetBuffer(&mut p, &mut n, &mut fl, None, None)?; let b = n as usize * FRAME;
            if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() { out.resize(out.len() + b, 0) } else { out.extend_from_slice(std::slice::from_raw_parts(p, b)) }
            self.r.ReleaseBuffer(n)?;
        } Ok(())
    } }
}

/// how loud the microphone was in each tenth of a second, 0 to 1, the newest last; and how many tenths there were
static LEVELS: std::sync::Mutex<(Vec<f32>, usize)> = std::sync::Mutex::new((vec![], 0));
pub const KEPT: usize = 32;
pub fn levels() -> (Vec<f32>, usize) { let l = LEVELS.lock().unwrap_or_else(|p| p.into_inner()); (l.0.clone(), l.1) }
/// quiet speech is about 0.3, loud speech 1
fn loud(b: &[u8]) -> f32 { let n = (b.len() / 2).max(1) as f64; let s: f64 = b.chunks_exact(2).map(|c| { let v = i16::from_le_bytes([c[0], c[1]]) as f64 / 32768.0; v * v }).sum(); let db = 10.0 * (s / n).max(1e-9).log10(); ((db + 52.0) / 36.0).clamp(0.0, 1.0) as f32 }
/// takes the sound in pieces of a tenth of a second
struct Meter(Vec<u8>);
impl Meter {
    fn new() -> Meter { *LEVELS.lock().unwrap_or_else(|p| p.into_inner()) = (vec![], 0); Meter(vec![]) }
    fn hear(&mut self, b: &[u8]) { self.0.extend_from_slice(b); let step = RATE as usize / 10 * FRAME; while self.0.len() >= step { let v = loud(&self.0[..step]); self.0.drain(..step); let mut l = LEVELS.lock().unwrap_or_else(|p| p.into_inner()); l.0.push(v); if l.0.len() > KEPT { l.0.remove(0); } l.1 += 1; } }
}
/// only measures the microphone, for the glass ball. Nothing is kept
pub fn level_while(on: impl Fn() -> bool + Send + 'static) { small_thread("level", move || {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } let mut m = Meter::new(); let tap = || -> Result<Tap> { let e: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?; listen(&unsafe { e.GetDefaultAudioEndpoint(eCapture, eConsole) }?, String::new(), 0) };
    let Ok(t) = tap() else { return }; let mut b = vec![]; while on() { b.clear(); if t.read(&mut b).is_err() { return; } m.hear(&b); std::thread::sleep(Duration::from_millis(20)); }
}); }
/// a voice recording: the microphone goes into a WAV file until the switch is set. None = there is no microphone, or no place for the file
pub fn voice(path: &std::path::Path) -> Option<std::sync::Arc<std::sync::atomic::AtomicBool>> {
    use std::{io::{Seek, SeekFrom}, sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::channel, Arc}}; let stop = Arc::new(AtomicBool::new(false)); let (s, path) = (stop.clone(), path.to_path_buf()); let (tx, rx) = channel();
    small_thread("voice", move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let start = || -> std::result::Result<(Tap, std::fs::File), String> { let e: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| e.to_string())?; let d = unsafe { e.GetDefaultAudioEndpoint(eCapture, eConsole) }.map_err(|e| e.to_string())?; let t = listen(&d, String::new(), 0).map_err(|e| e.to_string())?; let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?; f.write_all(&header()).map_err(|e| e.to_string())?; Ok((t, f)) };
        let (t, mut f) = match start() { Ok(x) => { let _ = tx.send(true); x } Err(e) => { log(&format!("voice recording: {e}")); let _ = tx.send(false); return; } }; let (mut n, mut buf) = (0u64, vec![]); let mut m = Meter::new();
        // shortcut: a WAV file ends at 4 GB, 6 hours; use RF64 if anybody ever needs more
        while !s.load(Relaxed) && n < 4_000_000_000 { buf.clear(); if t.read(&mut buf).is_err() || f.write_all(&buf).is_err() { log("voice recording: it stopped by itself"); break; } m.hear(&buf); n += buf.len() as u64; std::thread::sleep(Duration::from_millis(20)); }
        // now the length is known. Without it the file still plays, for example after a crash
        for (at, v) in [(4, n as u32 + 36), (40, n as u32)] { let _ = f.seek(SeekFrom::Start(at)).and_then(|_| f.write_all(&v.to_le_bytes())); } drop(f); crate::events::send(crate::events::Ev::Spoken(path));
    });
    rx.recv_timeout(Duration::from_secs(3)).unwrap_or(false).then_some(stop)
}
/// runs until ffmpeg closes its end: it must get sound until then, or it waits and cannot finish the file
fn feed(mut pipe: std::fs::File, start: Instant) {
    use std::os::windows::io::AsRawHandle; unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let e: Option<IMMDeviceEnumerator> = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok(); let open = || e.as_ref().and_then(|e| tap(e).map_err(|x| log(&format!("recording sound: {x}"))).ok());
    let mut t = open(); unsafe { let _ = ConnectNamedPipe(HANDLE(pipe.as_raw_handle()), None); } // the speaker first: it keeps what it hears until ffmpeg is ready
    let (mut look, mut written, mut buf) = (Instant::now(), 0u64, Vec::new());
    if pipe.write_all(&header()).is_err() { return; }
    loop {
        buf.clear(); if t.as_ref().is_some_and(|t| t.read(&mut buf).is_err()) { t = None; }
        let (new, elapsed) = ((buf.len() / FRAME) as u64, start.elapsed().as_micros() as u64 * RATE / 1_000_000);
        if written > elapsed + RATE / 10 { buf.clear(); } // the clock of the speaker runs faster than ours
        let quiet = gap(written, elapsed, new); if quiet > 0 && pipe.write_all(&vec![0; quiet as usize * FRAME]).is_err() { return; }
        if pipe.write_all(&buf).is_err() { return; } written += quiet + (buf.len() / FRAME) as u64;
        // earbuds came or went: follow the speaker in use
        if look.elapsed() > Duration::from_secs(1) { look = Instant::now(); let now = e.as_ref().and_then(|e| speaker(e).ok()).map(|s| s.1); if now.is_some() && now != t.as_ref().map(|t| t.id.clone()) { t = None; t = open().or(t); } }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn loudness() { let t = |a: f64| (0..4800).flat_map(|i| { let v = ((i as f64 * 0.3).sin() * a * 32767.0) as i16; [v.to_le_bytes(), v.to_le_bytes()].concat() }).collect::<Vec<u8>>(); assert_eq!(loud(&t(0.0)), 0.0); let (a, b) = (loud(&t(0.01)), loud(&t(0.2))); assert!(a > 0.1 && a < 0.4 && b > 0.9, "{a} {b}"); }
    #[test] fn the_lengths_stand_where_a_wav_file_has_them() { let h = header(); assert_eq!((h.len(), &h[4..8], &h[36..40], &h[40..44]), (44, &[0xff; 4][..], &b"data"[..], &[0xff; 4][..])); }
    #[test] fn gaps_are_filled_by_the_clock() {
        assert_eq!(gap(48000, 48000 + 1900, 0), 0); // a little behind: sound may be on its way
        assert_eq!(gap(0, 48000, 0), 48000 - 960); assert_eq!(gap(0, 48000, 480), 48000 - 480); // sound after a pause lands at its own time
        assert_eq!(gap(47000, 48000, 480), 0); assert_eq!(gap(50000, 48000, 480), 0);
    }
}
