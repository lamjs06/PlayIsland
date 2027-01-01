//! The island takes the pointer in: it shrinks to nothing when it touches the small island at rest, as on the Mac (100 ms), and comes back when the island gets larger.
//! It is the real pointer of Windows in smaller copies, so its look and speed stay your own.
use windows::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};
use std::cell::RefCell;
const STEPS: usize = 6;
#[derive(Default)]
struct Tips { of: isize, small: Vec<HCURSOR>, step: usize }
thread_local! { static TIPS: RefCell<Tips> = RefCell::new(Tips::default()); }
/// which copy shows: 0 is the pointer itself, STEPS is no pointer
fn step(k: f32) -> usize { (k.clamp(0.0, 1.0) * STEPS as f32).round() as usize }
fn size(c: HCURSOR) -> (i32, i32) { unsafe {
    let mut i = ICONINFO::default(); if GetIconInfo(c, &mut i).is_err() { return (32, 32); } let colour = !i.hbmColor.is_invalid(); let mut b = BITMAP::default();
    let n = GetObjectW(if colour { i.hbmColor } else { i.hbmMask }, std::mem::size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _)); let _ = DeleteObject(i.hbmMask); if colour { let _ = DeleteObject(i.hbmColor); }
    if n == 0 { (32, 32) } else { (b.bmWidth, if colour { b.bmHeight } else { b.bmHeight / 2 }) }
} }
/// shows the pointer as it is now
pub fn show() { unsafe {
    let c = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
    TIPS.with(|t| { let mut t = t.borrow_mut(); if t.step == 0 { SetCursor(c); return; } if t.step >= STEPS { SetCursor(None); return; }
        // another pointer was chosen in Windows: new copies
        if t.of != c.0 as isize { for s in t.small.drain(..) { let _ = DestroyCursor(s); } t.of = c.0 as isize; let (w, h) = size(c); for i in 1..STEPS { let k = 1.0 - i as f32 / STEPS as f32; if let Ok(s) = CopyImage(windows::Win32::Foundation::HANDLE(c.0), IMAGE_CURSOR, ((w as f32 * k) as i32).max(1), ((h as f32 * k) as i32).max(1), IMAGE_FLAGS(0)) { t.small.push(HCURSOR(s.0)); } } }
        SetCursor(t.small.get(t.step - 1).copied().unwrap_or(c)); });
} }
/// `k`: 0 the whole pointer, 1 swallowed. Away from the island (`here` is false) the pointer belongs to the window under it
pub fn set(k: f32, here: bool) { let s = step(k); if TIPS.with(|t| std::mem::replace(&mut t.borrow_mut().step, s) != s) && here { show(); } }
#[cfg(test)]
mod tests { #[test] fn the_pointer_shrinks_in_steps() { assert_eq!((super::step(0.0), super::step(0.5), super::step(1.0)), (0, super::STEPS / 2, super::STEPS)); let c = unsafe { super::LoadCursorW(None, super::IDC_ARROW).unwrap() }; let (w, h) = super::size(c); assert!(w >= 16 && h >= 16, "{w} {h}"); super::set(0.5, true); assert!(super::TIPS.with(|t| t.borrow().small.len()) == super::STEPS - 1); super::set(0.0, true); } }
