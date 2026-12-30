//! The draw list. The core says what to draw, in screen points with y down; the shell only puts it on the screen.
use crate::json::J;
pub type Col = [f32; 4];
pub fn rgb(h: u32, a: f32) -> Col { [((h >> 16) & 255) as f32 / 255., ((h >> 8) & 255) as f32 / 255., (h & 255) as f32 / 255., a] }
pub fn hex(s: &str) -> Col { rgb(u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffffff), 1.) }
/// Colours above 1.0 glow: the shell's bloom picks them up.
pub fn glow(c: Col, k: f32) -> Col { [c[0] * k, c[1] * k, c[2] * k, c[3]] }
pub const FELT: u32 = 0xEDE6D6; pub const GOLD: u32 = 0xC9A44A; pub const BLOOD: u32 = 0xA8382C; pub const MENU: u32 = 0x2A2622; pub const WOOD: u32 = 0x4A3524; pub const DUSK: u32 = 0xD9A07A; pub const SKY: u32 = 0x7FA9C4;

#[derive(Clone, Debug)]
pub enum Cmd {
    Img { id: usize, src: [f32; 4], x: f32, y: f32, w: f32, h: f32, rot: f32, flip: bool, col: Col },
    Txt { font: usize, size: f32, x: f32, y: f32, col: Col, s: String },
}
pub struct Image { pub path: String, pub w: f32, pub h: f32 }
pub struct Font { pub path: String, w: Vec<f32>, other: Vec<(char, f32)>, pub asc: f32, pub desc: f32 }
/// One figure in its cell: left, top, right, bottom, head centre. Pixels are never moved; this lines the frames up.
#[derive(Clone, Copy, Default, Debug)] pub struct Fig { pub l: f32, pub t: f32, pub r: f32, pub b: f32, pub hx: f32 }
pub struct Assets { pub images: Vec<Image>, pub fonts: Vec<Font>, pub sounds: Vec<String>, sheets: Vec<(String, Vec<Fig>)>, pub heights: Vec<(String, Vec<Vec<f32>>)> }
impl Assets {
    pub fn load(j: &J) -> Assets {
        Assets { heights: j.g("heights").o().iter().map(|(k, v)| (k.clone(), v.a().iter().map(|r| r.a().iter().map(|x| x.f()).collect()).collect())).collect(), images: j.g("images").a().iter().map(|x| Image { path: x.i(0).s().into(), w: x.i(1).f(), h: x.i(2).f() }).collect(),
            fonts: j.g("fonts").a().iter().map(|f| { let mut w = vec![0.5; 128]; let mut other = vec![]; for (k, v) in f.g("w").o() { let c = k.chars().next().unwrap_or(' '); if (c as usize) < 128 { w[c as usize] = v.f() } else { other.push((c, v.f())) } } Font { path: f.g("path").s().into(), w, other, asc: f.g("asc").f(), desc: f.g("desc").f() } }).collect(),
            sounds: j.g("sounds").a().iter().map(|x| x.s().into()).collect(),
            sheets: j.g("sheets").o().iter().map(|(k, v)| (k.clone(), v.a().iter().map(|b| Fig { l: b.i(0).f(), t: b.i(1).f(), r: b.i(2).f(), b: b.i(3).f(), hx: b.i(4).f() }).collect())).collect() }
    }
    pub fn id(&self, p: &str) -> Option<usize> { self.images.iter().position(|i| i.path == p || i.path.rsplit_once('.').map_or(false, |(s, _)| s == p)) }
    pub fn figs(&self, n: &str) -> Option<&[Fig]> { self.sheets.iter().find(|(k, _)| k == n).map(|(_, v)| v.as_slice()) }
    pub fn width(&self, f: usize, size: f32, s: &str) -> f32 { let t = &self.fonts[f]; s.chars().map(|c| if (c as usize) < 128 { t.w[c as usize] } else { t.other.iter().find(|x| x.0 == c).map_or(0.5, |x| x.1) }).sum::<f32>() * size }
    pub fn wrap(&self, f: usize, size: f32, s: &str, w: f32) -> Vec<String> {
        let mut out = vec![]; let mut l = String::new();
        for word in s.split(' ') { let t = if l.is_empty() { word.to_string() } else { format!("{l} {word}") }; if !l.is_empty() && self.width(f, size, &t) > w { out.push(std::mem::take(&mut l)); l = word.into() } else { l = t } }
        if !l.is_empty() { out.push(l) } out
    }
}
pub struct Draw { pub a: Assets, pub cmds: Vec<Cmd>, white: usize }
impl Draw {
    pub fn new(a: Assets) -> Draw { let white = a.id("fx/white").unwrap_or(0); Draw { a, cmds: vec![], white } }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: Col) { self.cmds.push(Cmd::Img { id: self.white, src: [2., 2., 4., 4.], x: x + w / 2., y: y + h / 2., w, h, rot: 0., flip: false, col }) }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), t: f32, col: Col) { let (dx, dy) = (b.0 - a.0, b.1 - a.1); self.cmds.push(Cmd::Img { id: self.white, src: [2., 2., 4., 4.], x: (a.0 + b.0) / 2., y: (a.1 + b.1) / 2., w: dx.hypot(dy), h: t, rot: dy.atan2(dx), flip: false, col }) }
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Col) { self.rect(x, y, w, t, c); self.rect(x, y + h - t, w, t, c); self.rect(x, y + t, t, h - 2. * t, c); self.rect(x + w - t, y + t, t, h - 2. * t, c) }
    /// Whole image, centred.
    pub fn img(&mut self, p: &str, x: f32, y: f32, w: f32, h: f32, rot: f32, col: Col) { if let Some(id) = self.a.id(p) { let i = &self.a.images[id]; self.cmds.push(Cmd::Img { id, src: [0., 0., i.w, i.h], x, y, w, h, rot, flip: false, col }) } }
    pub fn part(&mut self, p: &str, src: [f32; 4], x: f32, y: f32, w: f32, h: f32, flip: bool, col: Col) { if let Some(id) = self.a.id(p) { self.cmds.push(Cmd::Img { id, src, x, y, w, h, rot: 0., flip, col }) } }
    /// Fill a box with an image, cropping what does not fit. (fx, fy) is the point of the picture to keep in view, zoom >= 1.
    pub fn cover(&mut self, p: &str, bx: [f32; 4], fx: f32, fy: f32, zoom: f32, col: Col) {
        if let Some(id) = self.a.id(p) { let (iw, ih) = (self.a.images[id].w, self.a.images[id].h); let s = (bx[2] / iw).max(bx[3] / ih) * zoom; let (sw, sh) = (bx[2] / s, bx[3] / s);
            let sx = (fx * iw - sw / 2.).clamp(0., (iw - sw).max(0.)); let sy = (fy * ih - sh / 2.).clamp(0., (ih - sh).max(0.)); self.cmds.push(Cmd::Img { id, src: [sx, sy, sw, sh], x: bx[0] + bx[2] / 2., y: bx[1] + bx[3] / 2., w: bx[2], h: bx[3], rot: 0., flip: false, col }) }
    }
    pub fn text(&mut self, font: usize, size: f32, x: f32, y: f32, s: &str, col: Col) { if !s.is_empty() { self.cmds.push(Cmd::Txt { font, size, x, y, col, s: s.into() }) } }
    pub fn centred(&mut self, font: usize, size: f32, cx: f32, y: f32, s: &str, col: Col) { let w = self.a.width(font, size, s); self.text(font, size, cx - w / 2., y, s, col) }
    /// Wrapped text. Returns the y under the last line. `show` limits how many letters are visible.
    pub fn para(&mut self, font: usize, size: f32, x: f32, mut y: f32, w: f32, s: &str, col: Col, centre: bool, mut show: usize) -> f32 {
        for l in self.a.wrap(font, size, s, w) { let n = l.chars().count(); let t: String = l.chars().take(show).collect(); let lx = if centre { x + (w - self.a.width(font, size, &l)) / 2. } else { x }; self.text(font, size, lx, y, &t, col); show = show.saturating_sub(n + 1); y += size * 1.26 } y
    }
    pub fn height(&self, font: usize, size: f32, w: f32, s: &str) -> f32 { self.a.wrap(font, size, s, w).len() as f32 * size * 1.26 }
    /// A figure standing with its feet at (x, y), `tall` points high. dir: 0 front, 1 left, 2 right, 3 back. `cut` hides that share of the legs.
    pub fn person(&mut self, sheet: &str, x: f32, y: f32, tall: f32, dir: usize, step: f32, cut: f32, col: Col) {
        let p = format!("sprites/{sheet}"); let Some(id) = self.a.id(&p) else { self.rect(x - tall * 0.2, y - tall, tall * 0.4, tall, col); return }; let (iw, ih) = (self.a.images[id].w, self.a.images[id].h);
        let stride = (step * 5.2).sin(); let bob = if step > 0. { stride.abs() * tall * 0.022 } else { 0. };
        if let Some(f) = self.a.figs(sheet) {
            let (cw, ch) = (iw / 4., ih / 2.); let row = if step > 0. && stride > 0. { 1 } else { 0 }; let f0 = f[dir]; let f = f[row * 4 + dir]; let s = tall / (f0.b - f0.t); let bottom = f.b - (f.b - f.t) * cut + if cut > 0. { 0. } else { 3. }; let top = (f.t - 3.).max(0.);
            let bottom = bottom.min(ch); self.cmds.push(Cmd::Img { id, src: [dir as f32 * cw, row as f32 * ch + top, cw, bottom - top], x: x + (cw / 2. - f.hx) * s, y: y - bob + ((top + bottom) / 2. - f.b) * s, w: cw * s, h: (bottom - top) * s, rot: 0., flip: false, col })
        } else { let s = tall / ih; let h = ih * (1. - cut); self.cmds.push(Cmd::Img { id, src: [0., 0., iw, h], x, y: y - bob + (h / 2. - ih) * s, w: iw * s, h: h * s, rot: if step > 0. { stride * 0.035 } else { 0. }, flip: dir == 1, col }) }
    }
    pub fn horse(&mut self, x: f32, y: f32, tall: f32, right: bool, step: f32, col: Col) {
        if let Some(id) = self.a.id("sprites/props_horses") { let (iw, ih) = (self.a.images[id].w, self.a.images[id].h); let s = tall / ih; let g = (step * 7.).sin(); let up = if step > 0. { g.abs() * tall * 0.05 } else { 0. };
            self.cmds.push(Cmd::Img { id, src: [0., 0., iw, ih], x, y: y - tall / 2. - up, w: iw * s, h: tall, rot: if step > 0. { g * 0.045 } else { 0. }, flip: !right, col }) }
    }
    pub fn rider(&mut self, sheet: &str, x: f32, y: f32, tall: f32, right: bool, step: f32, col: Col) {
        let ht = tall * 1.12; let up = if step > 0. { (step * 7.).sin().abs() * ht * 0.05 } else { 0. }; self.horse(x, y, ht, right, step, col);
        self.person(sheet, x + if right { -tall * 0.16 } else { tall * 0.16 }, y - ht * 0.40 - up, tall * 0.92, if right { 2 } else { 1 }, 0., 0.30, col)
    }
    /// Head and shoulders, cropped straight from the front view of the sheet.
    pub fn bust(&mut self, sheet: &str, cx: f32, cy: f32, size: f32, col: Col) {
        let p = format!("sprites/{sheet}"); if let (Some(f), Some(id)) = (self.a.figs(sheet).map(|f| f[0]), self.a.id(&p)) { let q = (f.b - f.t) * 0.58; let _ = id; self.part(&p, [(f.l + f.r) / 2. - q / 2., (f.t - 4.).max(0.), q, q], cx, cy, size, size, false, col) }
    }
    /// Light, haze and sparks over a fire that is already painted in the map.
    pub fn ember(&mut self, x: f32, y: f32, s: f32, t: f32) {
        let f = 1. + 0.10 * (t * 9.).sin() + 0.05 * (t * 23.).sin(); self.img("fx/soft", x, y, s * 6. * f, s * 4.4 * f, 0., rgb(0xff8a2a, 0.30)); self.img("fx/soft", x, y - s * 0.3, s * 1.3 * f, s * 1.3 * f, 0., [2.2, 1.35, 0.6, 0.38]);
        for i in 0..6 { let a = (t * 0.5 + i as f32 * 0.17).fract(); self.img("fx/disc", x + (i as f32 * 2.4 + t * 2.).sin() * s * 0.35, y - s * (0.4 + a * 2.6), s * 0.055, s * 0.055, 0., [2.6, 1.3, 0.4, 1. - a]) }
    }
    /// Fire with its own light. The bright core is above 1.0 on purpose.
    pub fn fire(&mut self, x: f32, y: f32, s: f32, t: f32) {
        let f = 1. + 0.12 * (t * 9.).sin() + 0.06 * (t * 23.).sin(); self.img("fx/soft", x, y - s * 0.3, s * 5.6 * f, s * 4.6 * f, 0., rgb(0xff8a2a, 0.34)); let k = ((t * 9.) as usize) % 3;
        self.img(&format!("fx/flame{k}"), x, y - s * 0.62 * f, s, s * 1.35 * f, 0., [1.45, 1.25, 1.1, 1.]); self.img("fx/soft", x, y - s * 0.4, s * 1.2, s * 1.2, 0., [2.2, 1.3, 0.5, 0.35]);
        for i in 0..5 { let a = (t * 0.55 + i as f32 * 0.21).fract(); self.img("fx/disc", x + (i as f32 * 2.4 + t * 2.).sin() * s * 0.3, y - s * (0.6 + a * 2.2), s * 0.06, s * 0.06, 0., [2.6, 1.3, 0.4, 1. - a]) }
    }
}
