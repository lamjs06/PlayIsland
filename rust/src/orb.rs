//! The glass ball that listens, measured from recordings of a Mac (4.15 x 3.54 P). Black at the top like the island, then a band of light whose
//! two edges split into orange and blue, a shadow under it, and clear glass with a bright rim. It is painted per pixel: at its size that is cheap.
//! The same painting fits every shape between the field and the ball, because everything is a part of the width and the height.
use crate::{gfx::*, views::*};
pub const SIZE: (f32, f32, f32) = (4.15, 3.54, 1.77);
fn smooth(a: f32, b: f32, t: f32) -> f32 { let t = ((t - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn bell(t: f32) -> f32 { (-t * t).exp() }
/// where the light is, from the top; the black of the island ends above it
const MID: f32 = 0.55;
/// the outline between a pill and the ball: a round-ended bar while it is wide, a soft square ("squircle") when it is as round as the ball
#[derive(Clone, Copy)]
struct Shape { w: f32, h: f32, rad: f32, t: f32 }
impl Shape {
    fn new(w: f32, h: f32, rad: f32) -> Shape { Shape { w: w / 2.0, h: h / 2.0, rad: rad.min(h / 2.0).min(w / 2.0), t: smooth(1.75, 1.25, w / h.max(1.0)) } }
    /// how far the outline is from the middle in the direction `c`, `s` (both positive)
    fn reach(&self, c: f32, s: f32) -> f32 {
        let (a, b) = (self.w - self.rad, self.h - self.rad); let bar = if s > 0.0 && self.h * c / s <= a { self.h / s } else if c > 0.0 && self.w * s / c <= b { self.w / c } else { let k = a * c + b * s; k + (k * k - (a * a + b * b - self.rad * self.rad)).max(0.0).sqrt() };
        if self.t <= 0.0 { return bar; } const N: f32 = 2.35; let egg = ((c / self.w).powf(N) + (s / self.h).powf(N)).powf(-1.0 / N); bar + (egg - bar) * self.t
    }
    /// how deep a point is inside, and which way is out
    fn depth(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (ax, ay) = (x.abs() - (self.w - self.rad), y.abs() - (self.h - self.rad)); let (cx, cy) = (ax.max(0.0), ay.max(0.0)); let l = cx.hypot(cy); let (nx, ny, d) = if l > 0.0 { (cx / l, cy / l, self.rad - l) } else if ax > ay { (1.0, 0.0, self.rad - ax) } else { (0.0, 1.0, self.rad - ay) };
        if self.t <= 0.0 { return (d, nx * x.signum(), ny * y.signum()); }
        let r = x.hypot(y).max(0.001); let (c, s) = (x.abs() / r, y.abs() / r); let e = self.reach(c, s) - r; let (gx, gy) = ((x.abs() / self.w).powf(1.35) / self.w, (y.abs() / self.h).powf(1.35) / self.h); let g = gx.hypot(gy).max(1e-6); let (gx, gy) = (gx / g, gy / g); let e = e * (gx * c + gy * s).clamp(0.3, 1.0);
        let t = self.t; (d + (e - d) * t, (nx + (gx - nx) * t) * x.signum(), (ny + (gy - ny) * t) * y.signum())
    }
    fn points(&self) -> Vec<(f32, f32)> { (0..160).map(|i| { let a = std::f32::consts::TAU * i as f32 / 160.0; let r = self.reach(a.cos().abs(), a.sin().abs()); (a.cos() * r, a.sin() * r) }).collect() }
}
/// how strong the edge mirrors, and how wide it is, as a part of half the height
const MIRROR: f32 = 2.7; const EDGE_W: f32 = 0.36;
/// how far the ball looks aside at most, in pixels
fn far(h: f32, w: f32) -> f32 { EDGE_W * h / 2.0 * MIRROR + 0.06 * w }
/// where every point looks, as `Pen::warped` wants it: the middle enlarges a little, and near the edge the picture turns round, as in a drop of water
fn lens(mw: u32, mh: u32, n: f32, w: f32, h: f32, rad: f32) -> Vec<u8> {
    let s = Shape::new(w, h, rad); let (zone, far) = (EDGE_W * h / 2.0, far(h, w)); let mut o = Vec::with_capacity((mw * mh * 4) as usize);
    for j in 0..mh { for i in 0..mw {
        let (x, y) = ((i as f32 - 1.5) * n - w / 2.0, (j as f32 - 1.5) * n - h / 2.0); let (d, nx, ny) = s.depth(x, y); let t = (1.0 - d / zone).clamp(0.0, 1.0); let back = zone * MIRROR * t * t * (3.0 - 2.0 * t) * (0.55 + 0.45 * t);
        let at = |n: f32, p: f32| (128.0 + 127.0 * ((-n * back - 0.09 * p * (1.0 - t)) / far).clamp(-1.0, 1.0)).round() as u8; o.extend([0, at(ny, y), at(nx, x), 255]);
    } } o
}
/// one ribbon of light between `top` and `end`, for one colour
fn ribbon(y: f32, top: f32, end: f32, soft: f32, tail: f32) -> f32 { let (a, b) = (smooth(top - soft, top + soft, y), smooth(end - soft, end + soft, y)); a * (1.0 - b) + 0.2 * (1.0 - a) * (-(top - y).max(0.0) / 0.045).exp() * smooth(0.0, 0.05, end - top) + 0.42 * b * (-(y - end).max(0.0) / tail).exp() * smooth(0.0, 0.05, end - top) }
/// the picture, `w` x `h` pixels, premultiplied and without the outline. `on`: how much of the light is there
pub fn paint(w: usize, h: usize, t: f32, v: f32, on: f32) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4]; let (wf, hf) = (w as f32, h as f32); let wide: Vec<f32> = (0..h).map(|j| (1.0 - ((j as f32 + 0.5) / hf * 2.0 - 1.0).abs().powf(2.35)).max(0.0).powf(1.0 / 2.35).max(0.05)).collect();
    for i in 0..w {
        let x = ((i as f32 + 0.5) / wf) * 2.0 - 1.0; let xx = x * x;
        // two edges like an eye, pinned at both sides of the glass, and a fold that wanders between them
        let eye = (1.0 - xx).max(0.0).powf(1.7); let mid = MID + 0.016 * (1.3 * t).sin() * (1.0 - xx) - 0.02 * xx * x; let amp = (0.022 + 0.088 * v) * eye;
        let top = mid - amp * (1.05 + 0.4 * (2.1 * x + 2.3 * t).sin()); let end = mid + amp * (1.05 + 0.4 * (1.7 * x - 1.9 * t + 1.7).sin()); let fold = mid + amp * 1.15 * (3.1 * x - 1.7 * t).sin();
        // a prism: red, green and blue lie a little beside each other, now this way round, now that
        let turn = 0.55 + 0.75 * (1.9 * x - 1.1 * t).sin(); let split = (0.011 + 0.011 * v) * turn * (0.35 + 0.65 * eye); let bright = on * (0.1 + 0.88 * eye.powf(0.7)) * smooth(1.0, 0.93, x.abs()); let soft = 0.014 + 0.013 * v; let glow = 0.6 + 0.4 * (2.6 * x + 1.3 * t).sin();
        for j in 0..h {
            let y = (j as f32 + 0.5) / hf; let edge = (x.abs() / wide[j]).min(1.0); let mut c = [0f32; 4];
            // black glass above that turns to smoke, longer at the sides; near the bottom only a grey tint is left, so it is glass on a white page too
            let z = y - 0.15 * xx - 0.05 * edge.powi(4); let ink = 0.985 - 0.72 * smooth(0.36, 0.6, z) - 0.155 * smooth(0.58, 0.92, z); c[3] = ink.max((1.0 - on) * (1.0 - 0.8 * smooth(0.5, 1.0, y)));
            let sheen = 0.055 * smooth(0.04, 0.34, y) * c[3]; for k in &mut c[..3] { *k = sheen; }
            // the light it gathers at the bottom
            let pool = 0.34 * on * bell(x / 0.62) * smooth(0.6, 1.0, y).powi(2); for (k, s) in c.iter_mut().zip([1.0, 0.985, 0.98, 1.0]) { *k = *k * (1.0 - pool) + s * pool; }
            if on > 0.0 && (y - mid).abs() < 0.42 {
                let mut l = [0f32; 3]; for (n, l) in l.iter_mut().enumerate() { let o = split * (1.0 - n as f32); let tail = 0.045 + 0.05 * o.abs() * 20.0 + if n == 0 { 0.03 } else { 0.0 };
                    let (a, b) = (ribbon(y, top + o, fold.max(top) + o, soft, tail), ribbon(y, fold.min(end) - 0.8 * o, end + o, soft, tail)); // the inside is not flat: each ribbon is brightest near its own edge
                    let k = ((y - top) / (end - top).max(0.01)).clamp(0.0, 1.0); *l = ((a * (0.95 - 0.4 * k * glow) + b * (0.5 + 0.42 * k * (1.4 - glow))).min(1.0) * bright).max(0.42 * on * bell((y - mid - o) / 0.011) * (1.0 - eye).powi(2) * smooth(1.0, 0.9, x.abs())); }
                let pale = (l[0] + l[1] + l[2]) / 3.0; for l in &mut l { *l += (pale - *l) * 0.3; } let most = l[0].max(l[1]).max(l[2]); for k in 0..3 { c[k] = c[k] * (1.0 - most) + l[k]; } c[3] = c[3] * (1.0 - most) + most;
            }
            let k = (j * w + i) * 4; for n in 0..4 { out[k + n] = (c[n].min(c[3]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8; }
        }
    }
    out
}
/// the most rows the light is painted with; it is soft, so a larger ball shows it enlarged. The outline is drawn as a line and stays sharp
const ROWS: f32 = 150.0;
impl Ui<'_, '_> {
    /// the ball over the island's own shape `q`; `a` is how much of it is there yet. `behind`: the desktop below the window, which it bends and mirrors
    pub(crate) fn orb(&self, q: R, rad: f32, a: f32, v: f32, behind: Option<(&Bmp, R)>) {
        let (rad, p, u) = (rad.min(q.h / 2.0), self.p, self.u); let shape = |by: f32| { let s: Vec<_> = Shape::new(q.w - 2.0 * by, q.h - 2.0 * by, rad - by).points().into_iter().map(|c| (q.cx() + c.0, q.cy() + c.1)).collect(); p.g.outline(&s) }; let Ok(g) = shape(0.0) else { return }; let px = (u / 34.0).max(1.0);
        // it stands a little above the page, and a little of its light falls on what is below it
        if behind.is_some() { p.blurred(0.34 * u, |p| p.fill_shape(&g, BLACK.a(0.34 * a))); }
        p.blurred(0.75 * u, |p| p.rr(r(q.cx() - 0.22 * q.w, q.y + q.h - 0.32 * u, 0.44 * q.w, 0.56 * u), 0.28 * u, C(1.0, 0.97, 0.95, 0.5 * a)));
        if let (Some((b, all)), true) = (behind, a > 0.01) { p.layer(q, 0.0, a, || p.masked(&g, q, || p.warped(q, far(q.h, q.w), 0.07, |mw, mh, n| lens(mw, mh, n, q.w, q.h, rad), |p| p.image(b, all, 0.0, 1.0)))); }
        let k = (ROWS / q.h).min(1.0); let (w, h) = ((q.w * k).round().max(2.0), (q.h * k).round().max(2.0));
        let light = paint(w as usize, h as usize, (self.m.now % 1000.0) as f32, v, a); if let Ok(b) = p.g.pixels_bmp(p.c, w as u32, h as u32, &light) { p.masked(&g, q, || p.image(&b, q, 0.0, a)); }
        // the rim: a thin dark line outside for white pages, then the bright one with a glow inside it, strongest below
        p.edge_grad(&g, q, &[(0.0, BLACK.a(0.1 * a)), (0.5, BLACK.a(0.16 * a)), (1.0, BLACK.a(0.26 * a))], 2.2 * px);
        for (w, s) in [(9.0, 0.06), (4.6, 0.14), (1.5, 0.86)] { let w = w * px; if let Ok(g) = shape(w / 2.0) { p.edge_grad(&g, q, &[(0.0, WHITE.a(0.05 * s * a)), (0.36, WHITE.a(0.14 * s * a)), (0.56, WHITE.a(0.5 * s * a)), (0.8, WHITE.a(0.8 * s * a)), (1.0, WHITE.a(s * a))], w); } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] #[ignore = "a time, for a release build"] fn how_fast() { let t = std::time::Instant::now(); for i in 0..50 { let _ = paint(176, 150, i as f32 * 0.1, 0.5, 1.0); } let a = t.elapsed().as_secs_f64() * 20.0; let t = std::time::Instant::now(); for _ in 0..50 { let _ = lens(71, 61, 2.0, 133.0, 113.0, 56.0); } println!("paint {a:.2} ms, lens {:.2} ms", t.elapsed().as_secs_f64() * 20.0); }
    #[test] fn black_on_top_light_in_the_middle_clear_below() {
        let (w, h) = (208, 177); let p = paint(w, h, 0.4, 0.8, 1.0); let at = |x: f32, y: f32| { let i = ((y * h as f32) as usize * w + (x * w as f32) as usize) * 4; [p[i], p[i + 1], p[i + 2], p[i + 3]] };
        let top = at(0.5, 0.08); assert!(top[3] > 245 && top[0] < 30); assert!(at(0.5, MID)[1] > 170, "{:?}", at(0.5, MID)); assert!(at(0.25, 0.85)[3] < 150, "{:?}", at(0.25, 0.85));
        // no white fog: on a white page the glass below the light is darker than the page
        let grey = at(0.2, 0.74); assert!(255 - grey[3] as i32 + (grey[1] as i32) < 225, "{grey:?}");
        // the edge turns the picture round: close to the bottom it looks up, further in it looks at itself
        let m = lens(104, 92, 2.0, 200.0, 172.0, 86.0); let up = |x: usize, y: usize| m[(y * 104 + x) * 4 + 1] as i32 - 128; assert!(up(51, 85) < -90, "{}", up(51, 85)); assert!(up(51, 46).abs() < 6); let s = Shape::new(200.0, 172.0, 86.0); assert!(s.points().iter().all(|c| c.0.abs() <= 100.5 && c.1.abs() <= 86.5));
        assert!(p.chunks(4).all(|c| c[..3].iter().all(|v| *v <= c[3])), "premultiplied");
    }
}
