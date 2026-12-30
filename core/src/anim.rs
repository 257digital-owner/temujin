//! Motion made from still paintings: a jointed horse, a seated rider, and poses for whole figures.
use crate::draw::*;
use std::f32::consts::TAU;

const HW: f32 = 251.; const HH: f32 = 235.; const FLOOR: f32 = 226.;
/// name, hip, knee, place in the stride, how far the knee folds (sign is the direction)
const LEGS: [(&str, (f32, f32), (f32, f32), f32, f32); 4] = [
    ("ff", (167., 128.), (163., 175.), 0.52, 1.25), ("hf", (72., 108.), (64., 144.), 0.00, -0.85),
    ("fn", (139., 130.), (135., 177.), 0.66, 1.25), ("hn", (42., 100.), (31., 148.), 0.14, -0.85)];

fn turn(p: (f32, f32), c: (f32, f32), a: f32) -> (f32, f32) { let (s, co) = a.sin_cos(); let (x, y) = (p.0 - c.0, p.1 - c.1); (c.0 + x * co - y * s, c.1 + x * s + y * co) }

impl Draw {
    /// Squash, lean, turn and shift everything drawn since `from`, about a point (usually the feet).
    pub fn pose(&mut self, from: usize, at: (f32, f32), rot: f32, sx: f32, sy: f32, dx: f32, dy: f32) {
        for c in &mut self.cmds[from..] { if let Cmd::Img { x, y, w, h, rot: r, .. } = c {
            let p = turn((at.0 + (*x - at.0) * sx, at.1 + (*y - at.1) * sy), at, rot); *x = p.0 + dx; *y = p.1 + dy; *w *= sx; *h *= sy; *r += rot } }
    }

    /// The horse, hooves at (x, y). `step` > 0 gallops; standing it breathes, shifts its weight and swishes its tail.
    pub fn horse(&mut self, x: f32, y: f32, tall: f32, right: bool, step: f32, col: Col) {
        let s = tall / HH; let t = self.clock; let go = step > 0.; let ph = step * 2.3;
        let (bob, pitch) = if go { (-((ph * TAU).sin() * 0.5 + 0.5) * 11., ((ph + 0.2) * TAU).sin() * 0.075) } else { ((t * 1.9).sin() * 1.2, 0.) };
        let body = (118., 100.);
        // where a painted point ends up once the body has bobbed and pitched
        let carry = |p: (f32, f32)| { let q = turn(p, body, pitch); (q.0, q.1 + bob) };
        let mut put = |d: &mut Draw, name: &str, pivot: (f32, f32), at: (f32, f32), a: f32| {
            let c = turn((at.0 + HW / 2. - pivot.0, at.1 + HH / 2. - pivot.1), at, a);
            let (cx, a) = if right { (c.0 - HW / 2., a) } else { (HW / 2. - c.0, -a) };
            let p = format!("sprites/rig_{name}"); if let Some(id) = d.a.id(&p) { d.cmds.push(Cmd::Img { id, src: [0., 0., HW, HH], x: x + cx * s, y: y + (c.1 - FLOOR) * s, w: HW * s, h: HH * s, rot: a, flip: !right, col }) }
        };
        let swish = if go { 0.35 + (ph * TAU).sin() * 0.16 } else { (t * 1.3).sin() * 0.07 + (t * 4.6).sin().max(0.) * (t * 0.45).sin().max(0.) * 0.22 };
        put(self, "tail", (24., 42.), carry((24., 42.)), swish + pitch);
        for (i, (name, hip, knee, off, fold)) in LEGS.iter().enumerate() {
            let (swing, bend) = if go { let p = (ph + off) * TAU; (-p.sin() * if i % 2 == 0 { 0.58 } else { 0.52 }, p.cos().max(0.) * fold) }
                else { let lift = if i == 2 { ((t * 0.55).sin() - 0.82).max(0.) * 2.2 } else { 0. }; (-lift * 0.6, lift * fold) };
            // standing hooves stay planted: the body breathes, the legs do not slide
            let h = if go { carry(*hip) } else { *hip };
            let k = turn((h.0 + knee.0 - hip.0, h.1 + knee.1 - hip.1), h, swing);
            put(self, &format!("{name}_u"), *hip, h, swing);
            put(self, &format!("{name}_l"), *knee, k, swing + bend);
        }
        put(self, "body", body, carry(body), pitch);
    }

    /// A figure in the saddle: trunk from the side view, and its own leg reaching down to the stirrup.
    pub fn rider(&mut self, sheet: &str, x: f32, y: f32, tall: f32, right: bool, step: f32, col: Col) {
        let ht = tall * 1.12; let s = ht / HH; let go = step > 0.; let ph = step * 2.3; let side = if right { 1. } else { -1. };
        self.horse(x, y, ht, right, step, col);
        let path = format!("sprites/{sheet}"); let Some(id) = self.a.id(&path) else { return }; let Some(figs) = self.a.figs(sheet) else { return };
        let dir = if right { 2 } else { 1 }; let f = figs[dir]; let (iw, ih) = (self.a.images[id].w, self.a.images[id].h); let (cw, ch) = (iw / 4., ih / 2.);
        let fh = f.b - f.t; let k = tall * 0.92 / fh;
        let lift = if go { -((ph * TAU - 0.9).sin() * 0.5 + 0.5) * 12. } else { (self.clock * 1.9).sin() * 1.2 };
        // saddle seat in horse pixels
        let hip = (x + side * (104. - HW / 2.) * s, y + (50. + lift - FLOOR) * s);
        let cut = |d: &mut Draw, from: f32, to: f32, at: (f32, f32), rot: f32| {
            // `from`..`to` are shares of the figure's height; `at` is where the top middle of that slice goes
            let (top, bot) = ((f.t + fh * from - if from == 0. { 3. } else { 0. }).max(0.), (f.t + fh * to + 2.).min(ch));
            let c = turn((at.0 + (cw / 2. - f.hx) * k, at.1 + (bot - top) / 2. * k), at, rot);
            d.cmds.push(Cmd::Img { id, src: [dir as f32 * cw, top, cw, bot - top], x: c.0, y: c.1, w: cw * k, h: (bot - top) * k, rot, flip: false, col });
        };
        // the leg: hem, trousers and boot, knee forward, boot at the stirrup
        let kick = if go { (ph * TAU).sin() * 0.10 } else { 0. };
        cut(self, 0.64, 1.0, (hip.0 + side * tall * 0.01, hip.1 + tall * 0.025), -side * (0.34 + kick));
        let lean = side * if go { 0.17 + (ph * TAU).sin() * 0.05 } else { 0.02 };
        let h = tall * 0.92 * 0.68; let top = turn((hip.0, hip.1 - h + tall * 0.03), (hip.0, hip.1 + tall * 0.03), lean);
        cut(self, 0., 0.68, top, lean);
    }

    /// A wolf, paws at (x, y): bounds when running, breathes when still, rears into a strike.
    pub fn wolf(&mut self, x: f32, y: f32, z: f32, right: bool, step: f32, windup: f32, strike: f32, col: Col) {
        let from = self.cmds.len(); let side = if right { 1. } else { -1. }; let ph = step * 3.1;
        let k = if step > 0. { 1 + ((ph * 2.) as usize) % 2 } else { 0 };
        self.part(&format!("props/wolf{k}"), [0., 0., 192., 128.], x, y - 37. * z, 117. * z, 78. * z, !right, col);
        let (mut rot, mut sx, mut sy, mut dx, mut dy) = if step > 0. { let a = (ph * TAU).sin(); (side * a * 0.13, 1. + 0.09 * a.abs(), 1. - 0.07 * a.abs(), 0., -a.abs() * 13. * z) }
            else { (0., 1., 1. + (self.clock * 3.1 + x * 0.01).sin() * 0.025, 0., 0.) };
        if windup > 0. { rot = side * 0.12 * windup; sy = 1. - 0.18 * windup; sx = 1. + 0.08 * windup; dx = -side * 9. * windup * z }
        if strike > 0. { let a = (strike * 3.1416).sin(); rot = -side * 0.34 * a; dx = side * 26. * a * z; dy = -14. * a * z }
        self.pose(from, (x, y), rot, sx, sy, dx, dy);
    }
}
