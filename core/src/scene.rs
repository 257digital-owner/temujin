//! One playable place: movement, walls, path-finding, foes, stealth and the mission objectives.
use crate::{draw::*, json::J, state::{Band, Tale}};
pub type P = (f32, f32);
fn d2(a: P, b: P) -> f32 { (a.0 - b.0).hypot(a.1 - b.1) }
const CELL: f32 = 24.;

#[derive(Clone, Default)]
pub struct Ent {
    pub name: String, pub sheet: String, pub x: f32, pub y: f32, pub dir: usize, pub step: f32, pub right: bool, pub hp: i32, pub max: i32, sp: f32, pub foe: bool, pub beast: bool, pub ride: bool, pub horse: bool,
    pub follow: bool, ally: bool, size: f32, col: Col, cd: f32, wind: f32, flash: f32, pub dead: f32, route: Vec<P>, ri: usize, alert: f32, way: P, wt: f32, face: P, flee: bool, boss: bool, atk: f32,
}
#[derive(Clone, Copy, Default)] pub struct Ctl { pub mx: f32, pub my: f32, pub act: bool }
struct Fx { k: u8, x: f32, y: f32, vx: f32, vy: f32, t: f32, life: f32, tgt: usize }
pub enum Ev { Snd(&'static str), Caught, Fell, Done }

struct Goal { j: &'static J, kind: &'static str, pts: Vec<P>, i: usize, t: f32, hold: f32, spawn: f32, fails: u32, start: P, r: f32, mark: usize }
pub struct Scene {
    pub w: f32, pub h: f32, map: &'static J, key: String, bio: String, pub time: String, fx: String, blocks: Vec<(f32, f32, f32)>, walls: Vec<[f32; 4]>, water: Vec<Vec<P>>, decks: Vec<Vec<P>>, rocks: Vec<Vec<P>>, zone: [f32; 4], grid: Vec<bool>, gw: usize, gh: usize,
    pub me: Ent, pub ents: Vec<Ent>, fxs: Vec<Fx>, hide: Vec<(f32, f32, f32)>, fires: Vec<P>, embers: Vec<P>, goal: Option<Goal>, pub bow: bool, slow: bool, mounted: bool, hurt: f32, calm_t: f32, seen: f32, pub t: f32, cam: P, zoom: f32, seed: u32, act: usize,
    pub hint: Option<&'static str>, boy: bool, shake: f32, glints: Vec<P>, motes: Vec<(f32, f32, f32)>,
    hills: Vec<[f32; 5]>, field: Vec<Vec<f32>>, pub high: bool,
}

impl Scene {
    pub fn new(story: &'static J, m: &'static J, tale: &Tale, hero_sheet: &str) -> Scene {
        let key = m.g("map").s(); let act = m.g("id").s().chars().next().and_then(|c| c.to_digit(10)).unwrap_or(1) as usize;
        let mut s = Scene { w: 1800., h: 1200., map: story.g("MAPS").g(key), key: key.into(), bio: String::new(), time: String::new(), fx: String::new(), blocks: vec![], walls: vec![], water: vec![], decks: vec![], rocks: vec![], zone: [0.; 4], grid: vec![], gw: 0, gh: 0,
            me: Ent { name: "me".into(), sheet: hero_sheet.into(), hp: 6, max: 6, size: 1., face: (1., 0.), right: true, ..Default::default() }, ents: vec![], fxs: vec![], hide: vec![], fires: vec![], embers: vec![], goal: None, bow: m.g("bow").on(), slow: m.g("slow").on(), mounted: false, hurt: 0., calm_t: 0., seen: -1., t: 0., cam: (0., 0.), zoom: 0., seed: 77, act, hint: None, boy: m.g("hero").s() == "boy", shake: 0., glints: vec![], motes: vec![], hills: vec![], field: vec![], high: false };
        s.set_map(story, key, m.g("zone")); if m.has("time") { s.time = m.g("time").s().into() } if m.has("fx") { s.fx = m.g("fx").s().into() }
        let p = s.pt(m.g("start")); (s.me.x, s.me.y) = p; s.unstick_me(); s.cam = p; s.npcs(story, m.g("npc")); for p in m.g("props").a() { if p.i(0).s() == "fire" { let q = s.pc(p.i(1).f(), p.i(2).f()); s.fires.push(q) } } let _ = tale; s
    }
    fn set_map(&mut self, story: &'static J, key: &str, zone: &J) {
        self.map = story.g("MAPS").g(key); self.key = key.into(); let m = self.map; if m.g("aspect").on() { self.w = 1400.; self.h = 1400. } else { self.w = 1800.; self.h = 1200. }
        self.bio = m.g("bio").s().into(); self.time = m.g("time").s().into(); self.fx = m.g("fx").s().into(); let (w, h) = (self.w, self.h);
        self.blocks = m.g("blocks").a().iter().map(|b| (b.i(0).f() / 100. * w, b.i(1).f() / 100. * h, b.i(2).f() / 100. * w)).collect();
        self.walls = m.g("walls").a().iter().map(|b| [b.i(0).f() / 100. * w, b.i(1).f() / 100. * h, b.i(2).f() / 100. * w, b.i(3).f() / 100. * h]).collect();
        let polys = |k: &str| -> Vec<Vec<P>> { m.g(k).a().iter().map(|p| p.a().iter().map(|q| (q.i(0).f() / 100. * w, q.i(1).f() / 100. * h)).collect()).collect() };
        self.water = polys("water"); self.decks = polys("decks"); self.rocks = polys("solid");
        self.hills = m.g("hills").a().iter().map(|b| [b.i(0).f() / 100. * w, b.i(1).f() / 100. * h, b.i(2).f() / 100. * w, b.i(3).f() / 100. * h, b.i(4).f()]).collect(); self.field.clear();
        self.hide.clear(); self.fires.clear(); self.embers.clear(); self.set_zone(zone); if key == "map_03_feast_camp" { self.embers.push((w * 0.5, h * 0.515)) } if key == "map_05_outcast_camp" { self.embers.push((w * 0.311, h * 0.39)); self.embers.push((w * 0.698, h * 0.585)) } if key == "map_04_clan_fort" { self.embers.push((w * 0.459, h * 0.345)); self.embers.push((w * 0.71, h * 0.482)) } if key == "map_02_winter_camp" { self.fires.push((w * 0.447, h * 0.655)) }
        self.glints.clear(); 
        for _ in 0..1400 { let p = (self.rnd() * w, self.rnd() * h); if self.wet(p) && self.glints.len() < 90 { self.glints.push(p) } } self.motes = (0..70).map(|_| (self.rnd(), self.rnd(), self.rnd())).collect();
    }
    fn set_zone(&mut self, z: &J) {
        let (w, h) = (self.w, self.h); let top = self.map.g("top").f() / 100. * h; self.zone = if z.a().len() == 4 { [z.i(0).f() / 100. * w, z.i(1).f() / 100. * h, z.i(2).f() / 100. * w, z.i(3).f() / 100. * h] } else { [0., top, w, h] };
        for (i, v) in [36., 54., -36., -10.].iter().enumerate() { self.zone[i] += v } self.gw = (w / CELL) as usize + 1; self.gh = (h / CELL) as usize + 1;
        self.grid = (0..self.gw * self.gh).map(|i| self.solid((((i % self.gw) as f32 + 0.5) * CELL, ((i / self.gw) as f32 + 0.5) * CELL), 22.)).collect();
    }
    /// A painted height map, if there is one, replaces the built-in hills.
    pub fn use_heights(&mut self, a: &Assets) { self.field = a.heights.iter().find(|(k, _)| *k == self.key).map(|(_, v)| v.clone()).unwrap_or_default() }
    /// Height of the ground, 0 (valley) to 1 (ridge).
    pub fn height(&self, p: P) -> f32 {
        if !self.field.is_empty() { let (n, m) = (self.field.len(), self.field[0].len()); let (x, y) = ((p.0 / self.w * m as f32 - 0.5).clamp(0., m as f32 - 1.001), (p.1 / self.h * n as f32 - 0.5).clamp(0., n as f32 - 1.001)); let (i, j) = (x as usize, y as usize); let (u, v) = (x.fract(), y.fract()); let f = &self.field; return (f[j][i] * (1. - u) + f[j][i + 1] * u) * (1. - v) + (f[j + 1][i] * (1. - u) + f[j + 1][i + 1] * u) * v }
        self.hills.iter().map(|k| { let d = ((p.0 - k[0]) / k[2]).hypot((p.1 - k[1]) / k[3]); let c = (1. - d).clamp(0., 1.); k[4] * c * c * (3. - 2. * c) }).fold(0., f32::max)
    }
    /// Walking up is slow, walking down is quick.
    fn grade(&self, p: P, u: P) -> f32 { let rise = self.height((p.0 + u.0 * 26., p.1 + u.1 * 26.)) - self.height((p.0 - u.0 * 26., p.1 - u.1 * 26.)); (1. - rise * 2.2).clamp(0.58, 1.22) }
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f32 / 16777216. }
    fn pc(&self, x: f32, y: f32) -> P { (x / 100. * self.w, y / 100. * self.h) }
    fn pt(&self, j: &J) -> P { self.pc(j.i(0).f(), j.i(1).f()) }
    fn solid(&self, p: P, r: f32) -> bool {
        p.0 < self.zone[0] || p.1 < self.zone[1] || p.0 > self.zone[2] || p.1 > self.zone[3] || self.blocks.iter().any(|b| d2(p, (b.0, b.1)) < b.2 * 0.86 + r) || self.walls.iter().any(|w| seg(p, w).1 < r + 8.) || self.hard(p, r.min(20.))
    }
    pub fn wet(&self, p: P) -> bool { self.water.iter().any(|q| inside(p, q)) && !self.decks.iter().any(|q| inside(p, q)) }
    /// Water, tents, tables and the like, with `r` of room kept around the feet. A dock or bridge is dry ground.
    pub fn hard(&self, p: P, r: f32) -> bool {
        let near = |q: &Vec<P>, r: f32| inside(p, q) || (0..q.len()).any(|i| { let (a, b) = (q[i], q[(i + 1) % q.len()]); seg(p, &[a.0, a.1, b.0, b.1]).1 < r });
        self.rocks.iter().any(|q| near(q, r)) || (!self.decks.iter().any(|q| inside(p, q)) && self.water.iter().any(|q| near(q, r * 0.6)))
    }
    /// Move towards `to`, sliding along whatever is in the way.
    fn slide(&self, from: P, to: P) -> P {
        if !self.hard(to, 11.) || self.hard(from, 11.) { return to }
        let (x, y) = ((to.0, from.1), (from.0, to.1)); let (dx, dy) = ((to.0 - from.0).abs(), (to.1 - from.1).abs()); let order = if dx > dy { [x, y] } else { [y, x] };
        if let Some(q) = order.into_iter().find(|q| d2(*q, from) > 0.2 && !self.hard(*q, 11.)) { return q }
        // head-on against a slanted bank: try a little to either side
        let (l, a) = (d2(from, to), (to.1 - from.1).atan2(to.0 - from.0));
        for t in [0.6f32, -0.6, 1.1, -1.1] { let q = (from.0 + (a + t).cos() * l * 0.8, from.1 + (a + t).sin() * l * 0.8); if !self.hard(q, 11.) { return q } }
        from
    }
    /// Pushes a point out of anything solid.
    fn settle(&self, mut p: P) -> P {
        for _ in 0..3 { for b in &self.blocks { let r = b.2 * 0.86 + 14.; let d = d2(p, (b.0, b.1)); if d < r { let k = if d < 1. { (1., 0.) } else { ((p.0 - b.0) / d, (p.1 - b.1) / d) }; p = (b.0 + k.0 * r, b.1 + k.1 * r) } }
            for w in &self.walls { let (q, d) = seg(p, w); if d < 22. { let k = if d < 1. { (0., 1.) } else { ((p.0 - q.0) / d, (p.1 - q.1) / d) }; p = (q.0 + k.0 * 22., q.1 + k.1 * 22.) } }
            p = (p.0.clamp(self.zone[0], self.zone[2]), p.1.clamp(self.zone[1], self.zone[3])) } p
    }
    fn free(&self, p: P) -> P { let mut p = self.settle(p); if self.solid(p, 12.) { 'o: for r in 1..30 { for a in 0..16 { let t = a as f32 * 0.3927; let q = (p.0 + t.cos() * r as f32 * 16., p.1 + t.sin() * r as f32 * 16.); if !self.solid(q, 18.) { p = q; break 'o } } } } p }
    fn unstick_me(&mut self) { (self.me.x, self.me.y) = self.free((self.me.x, self.me.y)) }
    fn clear(&self, a: P, b: P) -> bool { let n = (d2(a, b) / 16.) as usize + 1; (1..n).all(|i| { let k = i as f32 / n as f32; !self.solid((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k), 17.) }) }
    /// The next point to walk toward on the way from a to b.
    pub fn way(&self, a: P, b: P) -> P {
        if self.clear(a, b) { return b }
        let c = |p: P| ((p.1 / CELL).clamp(0., self.gh as f32 - 1.) as usize) * self.gw + (p.0 / CELL).clamp(0., self.gw as f32 - 1.) as usize; let near = |i: usize| -> usize { if !self.grid[i] { return i } let (x, y) = ((i % self.gw) as i32, (i / self.gw) as i32); for r in 1..9i32 { for dy in -r..=r { for dx in -r..=r { let (u, v) = (x + dx, y + dy); if u >= 0 && v >= 0 && (u as usize) < self.gw && (v as usize) < self.gh && !self.grid[v as usize * self.gw + u as usize] { return v as usize * self.gw + u as usize } } } } i };
        let (s, g) = (near(c(a)), near(c(b))); let mut from = vec![u32::MAX; self.grid.len()]; let mut q = std::collections::VecDeque::from([g]); from[g] = g as u32;
        while let Some(i) = q.pop_front() { if i == s { break } let (x, y) = ((i % self.gw) as i32, (i / self.gw) as i32); for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] { let (u, v) = (x + dx, y + dy); if u < 0 || v < 0 || u as usize >= self.gw || v as usize >= self.gh { continue } let n = v as usize * self.gw + u as usize; if from[n] != u32::MAX || self.grid[n] || (dx != 0 && dy != 0 && (self.grid[y as usize * self.gw + u as usize] || self.grid[v as usize * self.gw + x as usize])) { continue } from[n] = i as u32; q.push_back(n) } }
        if from[s] == u32::MAX { return b } let ctr = |i: usize| (((i % self.gw) as f32 + 0.5) * CELL, ((i / self.gw) as f32 + 0.5) * CELL); let mut i = s; let mut best = ctr(s); let mut first = true;
        for _ in 0..14 { let n = from[i] as usize; if n == i { break } i = n; let p = ctr(i); if self.clear(a, p) { best = p; first = false } else if !first { break } } if first { ctr(from[s] as usize) } else { best }
    }
    pub fn npcs(&mut self, story: &'static J, list: &J) {
        for n in list.a() { let name = n.i(0).s(); let p = self.free(self.pc(n.i(1).f(), n.i(2).f())); self.ents.retain(|e| e.foe || e.name != name); let c = story.g("CAST").g(name);
            self.ents.push(Ent { name: name.into(), sheet: c.g("sheet").s().into(), x: p.0, y: p.1, hp: 5, max: 5, sp: 150., size: c.g("size").f_or(1.), horse: name == "horse", follow: n.i(3).s() == "follow", face: (0., 1.), ..Default::default() }) }
    }
    /// Steps that change the place itself.
    pub fn stage(&mut self, story: &'static J, s: &'static J) {
        self.npcs(story, s.g("npc")); for g in s.g("gone").a() { self.ents.retain(|e| e.foe || e.name != g.s()) }
        if s.has("time") { self.time = s.g("time").s().into() } if s.g("free").on() { self.slow = false } if s.g("slow").on() { self.slow = true } if s.g("mount").on() { self.mounted = true }
        if s.has("follow") { for e in &mut self.ents { if e.name == s.g("follow").s() { e.follow = true } } }
        for f in s.g("fire").a() { let p = self.pt(f); self.fires.push(p) }
        if s.has("place") { if s.has("map") { let t = self.time.clone(); self.set_map(story, s.g("map").s(), s.g("zone")); self.time = t } else { self.set_zone(s.g("zone")) } let p = self.free(self.pt(s.g("place"))); (self.me.x, self.me.y) = p; self.cam = p; self.goal = None; let mut k = 0.; self.ents.retain(|e| e.follow); let ps: Vec<P> = self.ents.iter().map(|_| { k += 1.; self.free((p.0 - 34. * k, p.1 + 30.)) }).collect(); for (e, q) in self.ents.iter_mut().zip(ps) { (e.x, e.y) = q } }
    }
    fn foe(&mut self, story: &'static J, k: &str, p: P, weak: bool) -> usize {
        let f = story.g("FOES").g(k); let p = self.free(p); let hp = (f.g("hp").f() as i32 - weak as i32).max(1); let n = f.g("name").s();
        self.ents.push(Ent { name: n.into(), sheet: f.g("sheet").s().into(), x: p.0, y: p.1, hp, max: hp, sp: f.g("sp").f(), foe: true, beast: f.g("beast").on(), ride: f.g("ride").on(), size: f.g("size").f_or(1.), col: if f.has("col") { hex(f.g("col").s()) } else { rgb(BLOOD, 1.) }, face: (-1., 0.), boss: hp >= 5, ..Default::default() }); self.ents.len() - 1
    }
    fn spawn_foes(&mut self, story: &'static J, j: &'static J, tale: &Tale) {
        let weak = tale.band_of("F") == Band::High; if j.g("do").s() == "hold" { return }
        for f in j.g("foes").a() { let p = self.pc(f.i(1).f(), f.i(2).f()); let i = self.foe(story, f.i(0).s(), p, weak); if f.a().len() == 5 { let b = self.pc(f.i(3).f(), f.i(4).f()); let r = vec![self.free(p), self.free(b)]; self.ents[i].route = r } else if j.g("stealth").on() { self.ents[i].route = vec![p] } }
    }
    pub fn start(&mut self, story: &'static J, j: &'static J, tale: &Tale) {
        let kind = j.g("do").s(); self.ents.retain(|e| !e.foe); let mut pts: Vec<P> = j.g("pts").a().iter().map(|p| self.free(self.pt(p))).collect(); let r = match kind { "hold" => j.g("r").f() / 100. * self.w, "take" => 74., "collect" | "track" => 52., "chase" => 58., _ => 62. };
        self.hide = j.g("hide").a().iter().map(|h| { let p = self.pt(h); (p.0, p.1, h.i(2).f() / 100. * self.w) }).collect(); self.mounted = j.g("ride").on() || (self.mounted && matches!(kind, "reach") && !self.goal.as_ref().map_or(false, |g| g.j.g("ride").on()));
        let mut mark = usize::MAX;
        if j.has("at") { pts = vec![self.free(self.pt(j.g("at")))] } if kind == "escort" { pts = vec![self.free(self.pt(j.g("to")))]; mark = self.find(j.g("who").s()) }
        if kind == "chase" { pts = j.g("path").a().iter().map(|p| self.free(self.pt(p))).collect(); let who = j.g("who").s(); self.ents.retain(|e| e.name != who); let c = story.g("CAST").g(who); self.ents.push(Ent { name: who.into(), sheet: c.g("sheet").s().into(), x: pts[0].0, y: pts[0].1, sp: if j.g("ride").on() { 262. } else { 158. }, ride: j.g("ride").on(), size: 1., hp: 1, max: 1, face: (1., 0.), flee: true, ..Default::default() }); }
        for e in &mut self.ents { e.ally = false } self.spawn_foes(story, j, tale);
        let who = j.g("ally").s(); if !who.is_empty() && tale.ok(j.g("allyIf").s()) { if self.find(who) == usize::MAX { let c = story.g("CAST").g(who); let p = self.free((self.me.x - 50., self.me.y + 34.)); self.ents.push(Ent { name: who.into(), sheet: c.g("sheet").s().into(), x: p.0, y: p.1, hp: 5, max: 5, sp: 150., size: 1., follow: true, face: (0., 1.), ..Default::default() }) } let i = self.find(who); self.ents[i].ally = true; self.ents[i].follow = true;
            if self.act >= 2 && tale.band_of("L") == Band::High { let n = "Soldier"; if self.find(n) == usize::MAX { let p = self.free((self.me.x + 44., self.me.y + 46.)); self.ents.push(Ent { name: n.into(), sheet: story.g("CAST").g(n).g("sheet").s().into(), x: p.0, y: p.1, hp: 5, max: 5, sp: 150., size: 1., follow: true, face: (0., 1.), ..Default::default() }) } let i = self.find(n); self.ents[i].ally = true; self.ents[i].follow = true } }
        self.goal = Some(Goal { j, kind, pts, i: 0, t: 0., hold: 0., spawn: 1., fails: 0, start: (self.me.x, self.me.y), r, mark }); self.me.hp = self.me.max
    }
    fn find(&self, n: &str) -> usize { self.ents.iter().position(|e| !e.foe && e.name == n).unwrap_or(usize::MAX) }
    fn retry(&mut self, story: &'static J, tale: &Tale, ev: Ev, out: &mut Vec<Ev>) {
        let Some(g) = &mut self.goal else { return }; g.fails += 1; let (j, st) = (g.j, g.start); if g.kind == "hold" { g.hold *= 0.5; g.spawn = 1.5 } (self.me.x, self.me.y) = st; self.me.hp = self.me.max; self.hurt = 1.5; self.ents.retain(|e| !e.foe); self.fxs.clear(); self.spawn_foes(story, j, tale); out.push(ev)
    }
    pub fn fails(&self) -> u32 { self.goal.as_ref().map_or(0, |g| g.fails) }
    pub fn skip(&mut self) { self.ents.retain(|e| !e.foe && !e.flee); self.goal = None }
    /// Where the guide arrow points.
    pub fn target(&self) -> Option<P> {
        let g = self.goal.as_ref()?; let me = (self.me.x, self.me.y); let near = |v: &mut dyn Iterator<Item = P>| v.min_by(|a, b| d2(*a, me).total_cmp(&d2(*b, me)));
        match g.kind { "fight" => near(&mut self.ents.iter().filter(|e| e.foe && e.dead == 0.).map(|e| (e.x, e.y))), "collect" | "take" => near(&mut g.pts.iter().copied()), "track" => g.pts.get(g.i).copied(), "chase" => self.ents.iter().find(|e| e.flee).map(|e| (e.x, e.y)), "escort" => if g.i == 0 { self.ents.get(g.mark).map(|e| (e.x, e.y)) } else { g.pts.first().copied() }, _ => g.pts.first().copied() }
    }
    pub fn progress(&self) -> Option<(f32, String)> {
        let g = self.goal.as_ref()?; let n = g.j.g("pts").a().len(); match g.kind { "collect" | "take" => Some((1. - g.pts.len() as f32 / n as f32, format!("{} of {}", n - g.pts.len(), n))), "track" => Some((g.i as f32 / n as f32, format!("{} of {}", g.i, n))), "hold" => Some(((g.hold / g.j.g("secs").f()).min(1.), String::new())), "fight" => { let v = self.ents.iter().filter(|e| e.foe && e.dead == 0.).count(); Some((-1., if v == 1 { "1 left".into() } else { format!("{v} left") })) } _ => None }
    }
    pub fn goal_kind(&self) -> &'static str { self.goal.as_ref().map_or("", |g| g.kind) }
    pub fn label(&self) -> &'static str { self.goal.as_ref().map_or("", |g| g.j.g("t").s()) }
    pub fn hidden(&self) -> bool { !self.mounted && self.hide.iter().any(|h| d2((self.me.x, self.me.y), (h.0, h.1)) < h.2) }
    fn person_at(&self, p: P) -> Option<usize> { self.ents.iter().position(|e| !e.foe && !e.follow && !e.horse && !e.flee && d2((e.x, e.y), p) < 95.) }

    pub fn update(&mut self, dt: f32, c: Ctl, story: &'static J, tale: &Tale) -> Vec<Ev> {
        let mut out = vec![]; self.t += dt; self.hurt -= dt; self.calm_t += dt; self.shake = (self.shake - dt * 3.).max(0.); self.hint = None;
        // ---- the player
        let l = c.mx.hypot(c.my); let mut sp = if self.mounted { 330. } else if self.slow { 112. } else { 205. }; if self.wet((self.me.x, self.me.y)) { sp *= 0.6 }
        if l > 0.12 { sp *= self.grade((self.me.x, self.me.y), (c.mx / l, c.my / l)); let k = l.min(1.) / l; let from = (self.me.x, self.me.y); let q = self.slide(from, self.settle((from.0 + c.mx * k * sp * dt, from.1 + c.my * k * sp * dt))); (self.me.x, self.me.y) = q; self.me.face = (c.mx / l, c.my / l); self.me.step += dt; if c.mx.abs() > 0.2 * l { self.me.right = c.mx > 0. } self.me.dir = dir(c.mx, c.my) } else { self.me.step = 0. }
        self.me.ride = self.mounted; self.me.cd -= dt; self.me.flash -= dt; tick(&mut self.me, dt); if self.calm_t > 3.5 && self.me.hp < self.me.max { self.me.hp += 1; self.calm_t = 2.2 }
        let me = (self.me.x, self.me.y);
        // ---- strike: blade when close, bow when far
        let foes: Vec<usize> = (0..self.ents.len()).filter(|&i| self.ents[i].foe && self.ents[i].dead == 0.).collect(); let near = foes.iter().copied().min_by(|&a, &b| d2(me, (self.ents[a].x, self.ents[a].y)).total_cmp(&d2(me, (self.ents[b].x, self.ents[b].y))));
        let stealth = self.goal.as_ref().map_or(false, |g| g.j.g("stealth").on());
        if c.act && self.me.cd <= 0. && !stealth { if let Some(n) = near { let q = (self.ents[n].x, self.ents[n].y); let d = d2(me, q); let u = ((q.0 - me.0) / d.max(1.), (q.1 - me.1) / d.max(1.));
            if d < 108. { self.me.cd = 0.34; self.me.atk = 0.001; self.me.face = u; self.me.dir = dir(u.0, u.1); self.me.right = u.0 > 0.; out.push(Ev::Snd("swing")); self.fxs.push(Fx { k: 1, x: me.0 + u.0 * 44., y: me.1 - 44. + u.1 * 40., vx: u.0, vy: u.1, t: 0., life: 0.2, tgt: 0 });
                for &i in &foes { let e = &self.ents[i]; let r = d2(me, (e.x, e.y)); if r < 116. && ((e.x - me.0) * u.0 + (e.y - me.1) * u.1) > r * 0.25 { self.wound(i, 1, u, &mut out) } } }
            else if self.bow && d < 620. { self.me.cd = 0.55; self.me.atk = 0.001; self.me.face = u; self.me.dir = dir(u.0, u.1); self.me.right = u.0 > 0.; out.push(Ev::Snd("bow")); self.fxs.push(Fx { k: 0, x: me.0 + u.0 * 26., y: me.1 - 46., vx: u.0 * 780., vy: u.1 * 780., t: 0., life: 1., tgt: n }) } } }
        // ---- arrows and sparks
        let mut hits = vec![]; for f in &mut self.fxs { f.t += dt; if f.k == 0 { if let Some(e) = self.ents.get(f.tgt).filter(|e| e.foe && e.dead == 0.) { let (dx, dy) = (e.x - f.x, e.y - 40. - f.y); let d = dx.hypot(dy).max(1.); f.vx = dx / d * 780.; f.vy = dy / d * 780.; if d < 26. { hits.push((f.tgt, (dx / d, dy / d))); f.t = 9. } } } if f.k != 1 { f.x += f.vx * dt; f.y += f.vy * dt } if f.k == 2 { f.vy += 420. * dt } }
        self.fxs.retain(|f| f.t < f.life); let my = self.height(me); self.high = my > 0.42; for (i, u) in hits { let n = if my > self.height((self.ents[i].x, self.ents[i].y)) + 0.22 { 2 } else { 1 }; self.wound(i, n, u, &mut out) }
        // ---- everyone else
        let fails = self.fails() as f32; let hidden = self.hidden(); let mut caught = false; let attackers = foes.iter().filter(|&&i| self.ents[i].wind > 0.).count();
        for i in 0..self.ents.len() {
            let mut e = std::mem::take(&mut self.ents[i]); let at = (e.x, e.y); e.cd -= dt; e.flash -= dt; tick(&mut e, dt); let mut go: Option<(P, f32)> = None;
            if e.dead > 0. { e.dead += dt; self.ents[i] = e; continue }
            if e.foe { let d = d2(at, me);
                if !e.route.is_empty() { // a guard on his round, with eyes
                    let to = e.route[e.ri]; if e.route.len() > 1 { if d2(at, to) < 16. { e.wt += dt; if e.wt > 1.1 { e.ri = (e.ri + 1) % e.route.len(); e.wt = 0. } } else { go = Some((to, 62.)) } } else { let a = (self.t * 0.7).sin() * 1.2; e.face = (a.sin(), a.cos()) }
                    let dot = ((me.0 - at.0) * e.face.0 + (me.1 - at.1) * e.face.1) / d.max(1.); let sees = !hidden && self.hurt <= 0. && ((d < 235. * (1. + (self.height(at) - self.height(me)) * 0.3) && dot > 0.87) || d < 52.) && self.walls.iter().all(|w| !cross(at, me, w));
                    if sees { if e.alert == 0. { out.push(Ev::Snd("tap")) } e.alert += dt * 1.9 / (1. + fails * 0.5); go = None } else { e.alert = (e.alert - dt * 0.7).max(0.) } if e.alert >= 1. { caught = true } }
                else if d < 640. || self.goal.as_ref().map_or(false, |g| g.kind != "reach") {
                    // the closest friend may draw a foe away from the player
                    let mut tgt = me; let mut td = d; for o in &self.ents { if o.ally && o.dead == 0. { let q = d2(at, (o.x, o.y)); if q < td * 0.7 { td = q; tgt = (o.x, o.y) } } }
                    if e.wind > 0. { e.wind -= dt; if e.wind <= 0. { e.cd = 1.3; e.atk = 0.001; if td < 92. { if tgt == me { if self.hurt <= 0. { self.me.hp -= 1; self.hurt = 0.8; self.me.flash = 0.25; self.calm_t = 0.; self.shake = 0.6; out.push(Ev::Snd("hurt")) } } } } }
                    else if td < 70. { if e.cd <= 0. && attackers < 2 { e.wind = 0.55 } e.face = ((tgt.0 - at.0) / td.max(1.), (tgt.1 - at.1) / td.max(1.)) }
                    else { let a = i as f32 * 2.4; go = Some(((tgt.0 + a.cos() * 40., tgt.1 + a.sin() * 26.), e.sp * if td > 420. { 0.8 } else { 1. })) } } }
            else if e.flee { if let Some(g) = &self.goal { let n = g.pts.len().max(1); let to = g.pts[e.ri % n]; if d2(at, to) < 30. { e.ri += 1 } let tire = (1. - (g.t - 9.).max(0.) * 0.05).max(0.5); let v = if d2(at, me) > 420. { e.sp * 0.72 } else { e.sp }; go = Some((to, v * tire)) } }
            else if e.ally && !foes.is_empty() { if let Some(&n) = foes.iter().min_by(|&&a, &&b| d2(at, (self.ents[a].x, self.ents[a].y)).total_cmp(&d2(at, (self.ents[b].x, self.ents[b].y)))) { let q = (self.ents[n].x, self.ents[n].y); let d = d2(at, q); if d < 78. { e.face = ((q.0 - at.0) / d.max(1.), (q.1 - at.1) / d.max(1.)); if e.cd <= 0. { e.cd = 1.5; e.atk = 0.001; let u = e.face; self.fxs.push(Fx { k: 1, x: at.0 + u.0 * 42., y: at.1 - 44. + u.1 * 40., vx: u.0, vy: u.1, t: 0., life: 0.2, tgt: 0 }); if self.ents[n].dead == 0. && self.ents[n].hp > 0 { self.wound(n, 1, u, &mut out) } } } else { go = Some((q, 165.)) } } }
            else if e.follow { let d = d2(at, me); let k = 78. + (i % 3) as f32 * 26.; if d > k { go = Some((me, if d > 260. { sp.max(210.) * 1.12 } else { sp.max(150.) * 0.96 })) } if d > 1100. { let q = self.free((me.0 - 60., me.1 + 30.)); (e.x, e.y) = q } }
            if let Some((to, v)) = go { e.wt -= if e.route.is_empty() { dt } else { 0. }; if e.wt <= 0. || d2(at, e.way) < 14. || !e.route.is_empty() { e.way = self.way(at, to); if e.route.is_empty() { e.wt = 0.3 } } let (dx, dy) = (e.way.0 - at.0, e.way.1 - at.1); let d = dx.hypot(dy).max(1.); let v = v * if e.flee { 1. } else { self.grade(at, (dx / d, dy / d)) }; let mv = (v * dt).min(d); let q = self.slide(at, self.settle((at.0 + dx / d * mv, at.1 + dy / d * mv))); (e.x, e.y) = q; e.face = (dx / d, dy / d); e.step += dt } else { e.step = 0. }
            if e.face.0.abs() > 0.15 { e.right = e.face.0 > 0. } e.dir = dir(e.face.0, e.face.1); self.ents[i] = e
        }
        for i in 0..self.ents.len() { for j in 0..i { let (a, b) = (&self.ents[i], &self.ents[j]); if a.dead > 0. || b.dead > 0. || a.horse || b.horse || (!a.foe && !a.follow && !b.foe && !b.follow) { continue } let d = d2((a.x, a.y), (b.x, b.y)); if d < 42. && d > 0.1 { let k = (42. - d) * 0.5 * (dt * 9.).min(1.); let u = ((a.x - b.x) / d * k, (a.y - b.y) / d * k); if a.foe || a.follow { self.ents[i].x += u.0; self.ents[i].y += u.1 } if self.ents[j].foe || self.ents[j].follow { self.ents[j].x -= u.0; self.ents[j].y -= u.1 } } } }
        if caught { self.retry(story, tale, Ev::Caught, &mut out); return out } if self.me.hp <= 0 { self.retry(story, tale, Ev::Fell, &mut out); return out }
        // ---- the objective
        let talk = self.goal.as_ref().filter(|g| g.kind == "reach" && !stealth).and_then(|g| self.person_at(g.pts[0])); let weak = tale.band_of("F") == Band::High; let alive = self.ents.iter().filter(|e| e.foe && e.dead == 0.).count();
        let Some(mut g) = self.goal.take() else { return out }; g.t += dt; let mut done = false;
        match g.kind {
            "reach" => { let d = d2(me, g.pts[0]); if let Some(i) = talk { let near = d < 84. || d2(me, (self.ents[i].x, self.ents[i].y)) < 96.; if near { let (dx, dy) = (me.0 - self.ents[i].x, me.1 - self.ents[i].y); self.ents[i].dir = dir(dx, dy); self.ents[i].face = (dx.signum(), 0.); self.hint = Some("Talk"); if c.act { done = true } } } else if d < g.r { let w = g.j.g("wait").f(); g.hold += dt; if g.hold >= w { done = true } } else { g.hold = 0. } }
            "track" => if d2(me, g.pts[g.i]) < 64. { g.i += 1; out.push(Ev::Snd("pick")); done = g.i >= g.pts.len() },
            "collect" => { let n = g.pts.len(); let (pts, r) = (std::mem::take(&mut g.pts), g.r + if self.mounted { 14. } else { 0. }); g.pts = pts.into_iter().filter(|p| d2(me, *p) >= r).collect(); if g.pts.len() < n { out.push(Ev::Snd("pick")) } done = g.pts.is_empty() }
            "fight" => done = alive == 0,
            "take" => { if let Some(k) = g.pts.iter().position(|p| d2(me, *p) < g.r) { if g.mark != k { g.mark = k; g.hold = 0. } g.hold += dt; if g.hold > 1.9 { g.pts.remove(k); g.hold = 0.; g.mark = usize::MAX; out.push(Ev::Snd("drum")); self.shake = 0.4 } } else { g.hold = 0. } done = g.pts.is_empty() }
            "hold" => { if d2(me, g.pts[0]) < g.r { g.hold += dt } g.spawn -= dt; if g.hold >= g.j.g("secs").f() { done = true } else if g.spawn <= 0. && alive < 4 { g.spawn = g.j.g("every").f_or(3.5); let kinds = g.j.g("foes").a(); let k = kinds[(self.rnd() * kinds.len() as f32) as usize % kinds.len()].s(); let a = self.rnd() * 6.283; let p = (g.pts[0].0 + a.cos() * 470., g.pts[0].1 + a.sin() * 380.); self.foe(story, k, p, weak); } }
            "chase" => if let Some(e) = self.ents.iter().find(|e| e.flee) { done = d2(me, (e.x, e.y)) < g.r && g.t > 1. } else { done = true },
            "escort" => if g.i == 0 { match self.ents.get_mut(g.mark) { Some(e) => if d2(me, (e.x, e.y)) < 80. { e.follow = true; g.i = 1; out.push(Ev::Snd("pick")) }, None => done = true } } else { done = d2(me, g.pts[0]) < g.r },
            _ => done = true
        }
        if done { self.ents.retain(|e| !e.foe || e.dead > 0.); for e in &mut self.ents { if e.flee { e.flee = false; e.sp = 150.; e.ride = false } } self.hide.clear(); out.push(Ev::Done) } self.goal = Some(g); out
    }
    fn wound(&mut self, i: usize, n: i32, u: P, out: &mut Vec<Ev>) {
        let e = &mut self.ents[i]; if e.dead > 0. || e.sheet.is_empty() && !e.beast { return } e.hp -= n; e.flash = 0.16; e.wind = 0.; e.cd = e.cd.max(0.35); let k = if e.boss { 8. } else { 24. }; let (q, x, y) = ((e.x + u.0 * k, e.y + u.1 * k), e.x, e.y); if e.hp <= 0 { e.dead = 0.01 } let q = self.slide((x, y), self.settle(q)); self.ents[i].x = q.0; self.ents[i].y = q.1; out.push(Ev::Snd("hit"));
        for a in 0..7 { let t = a as f32 * 0.9 + self.t; self.fxs.push(Fx { k: 2, x, y: y - 48., vx: u.0 * 130. + t.cos() * 110., vy: u.1 * 90. + t.sin() * 90. - 90., t: 0., life: 0.42, tgt: 0 }) }
    }

    // ================= drawing =================
    pub fn draw(&mut self, d: &mut Draw, w: f32, h: f32, dt: f32, tale: &Tale, calm: bool, pad: f32) {
        let want = if w < h { 540. } else { 760. }; let z = (w.min(h) / want).max(w / self.w).max(h / self.h); self.zoom = z; let look = if calm { (0., 0.) } else { (self.me.face.0 * 46., self.me.face.1 * 34.) };
        let tx = (self.me.x + look.0).clamp(w / z / 2., (self.w - w / z / 2.).max(w / z / 2.)); let low = (self.h - h / z / 2. + pad / z).max(h / z / 2.); let ty = (self.me.y - 36. + look.1 + pad * 0.62 / z).clamp(h / z / 2., low); let k = 1. - (-dt * 5.).exp(); self.cam.0 += (tx - self.cam.0) * k; self.cam.1 += (ty - self.cam.1) * k;
        self.cam.0 = self.cam.0.clamp(w / z / 2., (self.w - w / z / 2.).max(w / z / 2.)); self.cam.1 = self.cam.1.clamp(h / z / 2., (self.h - h / z / 2. + h * 0.3 / z).max(h / z / 2.)); let sh = if calm { 0. } else { self.shake * 7. }; let (ox, oy) = (w / 2. - self.cam.0 * z + (self.t * 61.).sin() * sh, h / 2. - self.cam.1 * z + (self.t * 47.).cos() * sh);
        let moving = self.t != self.seen; self.seen = self.t; let s = |p: P| (ox + p.0 * z, oy + p.1 * z); let vis = |p: P, m: f32| { let q = s(p); q.0 > -m * z && q.1 > -m * z && q.0 < w + m * z && q.1 < h + m * z }; let t = self.t;
        d.rect(0., 0., w, h, rgb(0x20180f, 1.)); d.img(&format!("maps/{}", self.key), ox + self.w * z / 2., oy + self.h * z / 2., self.w * z, self.h * z, 0., [1.; 4]);
        // light moving on the water
        for (i, g) in self.glints.iter().enumerate() { if vis(*g, 20.) { let a = ((t * 1.3 + i as f32 * 1.7).sin() * 0.5 + 0.5).powi(3); let q = s((g.0 + (t * 0.8 + i as f32).sin() * 9., g.1)); d.img("fx/soft", q.0, q.1, 30. * z, 5. * z, -0.12, [1.5, 1.7, 1.9, a * 0.7]) } }
        if self.wet((self.me.x, self.me.y)) { let q = s((self.me.x, self.me.y)); for k in 0..2 { let a = (t * 0.9 + k as f32 * 0.5).fract(); d.img("fx/ring", q.0, q.1, 90. * a * z, 42. * a * z, 0., [1., 1., 1., (1. - a) * 0.5]) } }
        // relief: the sunward side of each slope is lit, the far side lies in shade
        if !night_time(&self.time) { let sun = if self.time == "dusk" { [1.35, 0.82, 0.5] } else { [1.25, 1.12, 0.82] };
            if self.field.is_empty() { for k in &self.hills { let q = s((k[0], k[1])); let (rw, rh) = (k[2] * z, k[3] * z); d.img("fx/soft", q.0 + rw * 0.42, q.1 + rh * 0.52, rw * 1.9, rh * 1.5, 0., [0.10, 0.08, 0.20, 0.50 * k[4]]); d.img("fx/soft", q.0 - rw * 0.30, q.1 - rh * 0.30, rw * 1.6, rh * 1.3, 0., [sun[0], sun[1], sun[2], 0.34 * k[4]]) } }
            else { let c = 60.; let (x0, y0) = (((-ox / z).max(0.) / c) as i32, ((-oy / z).max(0.) / c) as i32); for j in y0..=y0 + (h / z / c) as i32 + 1 { for i in x0..=x0 + (w / z / c) as i32 + 1 { let p = ((i as f32 + 0.5) * c, (j as f32 + 0.5) * c); if p.0 > self.w || p.1 > self.h { continue } let sl = (self.height((p.0 + 34., p.1 + 26.)) - self.height((p.0 - 34., p.1 - 26.))) * 2.4; let q = s(p); if sl > 0.04 { d.img("fx/soft", q.0, q.1, c * 2.7 * z, c * 2.7 * z, 0., [sun[0], sun[1], sun[2], (sl * 0.5).min(0.3)]) } else if sl < -0.04 { d.img("fx/soft", q.0, q.1, c * 2.7 * z, c * 2.7 * z, 0., [0.08, 0.06, 0.18, (-sl * 0.6).min(0.36)]) } } } } }
        for f in &self.embers { let q = s(*f); d.ember(q.0, q.1, 52. * z, t + f.0) }
        // cloud shadows sliding over the land
        if self.time != "night" { for i in 0..4 { let f = i as f32; let x = ((f * 610. + t * (13. + f * 3.)) % (self.w + 1100.)) - 550.; let q = s((x, 210. + f * 280.)); d.img("fx/cloud", q.0, q.1, 1050. * z, 440. * z, 0., [0.08, 0.07, 0.14, 0.34]) } }
        // objective marks on the ground
        let me = (self.me.x, self.me.y); let pulse = 1. + (t * 3.2).sin() * 0.07;
        if let Some(g) = &self.goal {
            match g.kind {
                "reach" | "escort" if !(g.kind == "escort" && g.i == 0) => { let q = s(g.pts[0]); d.img("fx/soft", q.0, q.1, 210. * z, 104. * z, 0., [1.7, 1.25, 0.45, 0.30]); d.img("fx/ring", q.0, q.1, 126. * z * pulse, 62. * z * pulse, 0., glow(rgb(GOLD, 0.95), 1.5)) }
                "hold" => { let q = s(g.pts[0]); d.img("fx/disc", q.0, q.1, g.r * 2. * z, g.r * 2. * z, 0., rgb(GOLD, 0.07)); d.img("fx/ring", q.0, q.1, g.r * 2.2 * z, g.r * 2.2 * z, 0., glow(rgb(GOLD, 0.75), 1.3)) }
                "take" => for p in &g.pts { let q = s(*p); d.img("fx/disc", q.0, q.1, 150. * z, 76. * z, 0., rgb(BLOOD, 0.32)); d.img("fx/ring", q.0, q.1, 168. * z * pulse, 84. * z * pulse, 0., glow(rgb(0xff7a4a, 0.95), 1.4)) },
                "track" => { let mut from = if g.i == 0 { g.start } else { g.pts[g.i - 1] }; for (k, p) in g.pts.iter().enumerate().skip(g.i).take(2) { let n = (d2(from, *p) / 44.) as usize; let a = (p.1 - from.1).atan2(p.0 - from.0); for i in 1..=n { let f = i as f32 / n.max(1) as f32; let side = if i % 2 == 0 { 9. } else { -9. }; let q = s((from.0 + (p.0 - from.0) * f - a.sin() * side, from.1 + (p.1 - from.1) * f + a.cos() * side)); d.img("fx/print", q.0, q.1, 21. * z, 16. * z, a + 1.571, [0.16, 0.09, 0.05, if k == g.i { 0.85 } else { 0.35 }]) } from = *p } let q = s(g.pts[g.i.min(g.pts.len() - 1)]); d.img("fx/ring", q.0, q.1, 96. * z * pulse, 48. * z * pulse, 0., glow(rgb(GOLD, 0.9), 1.5)) }
                _ => {} } }
        // guards' eyes
        for e in &self.ents { if e.foe && !e.route.is_empty() && e.dead == 0. && self.goal.as_ref().map_or(false, |g| g.j.g("stealth").on()) { let a = e.face.1.atan2(e.face.0); let q = s((e.x + a.cos() * 118., e.y - 14. + a.sin() * 118.)); let hot = e.alert.min(1.); d.img("fx/cone", q.0, q.1, 236. * z, 236. * z, a, [1. + hot * 0.6, 0.82 - hot * 0.5, 0.36 - hot * 0.2, 0.40 + hot * 0.3]) } }
        // ---- things that stand up, back to front
        enum It { Reed(f32), Fire, Item(&'static str), Me, E(usize) } let mut v: Vec<(f32, P, It)> = vec![];
        for q in &self.hide { let n = (q.2 / 8.) as usize; for i in 0..n { let a = i as f32 * 2.39996; let r = q.2 * (i as f32 / n as f32).sqrt(); let p = (q.0 + a.cos() * r, q.1 + a.sin() * r * 0.62 + 12.); v.push((p.1, p, It::Reed(a))) } }
        for f in &self.fires { v.push((f.1, *f, It::Fire)) } if let Some(g) = &self.goal { if g.kind == "collect" { for p in &g.pts { v.push((p.1, *p, It::Item(g.j.g("item").s()))) } } }
        for (i, e) in self.ents.iter().enumerate() { if vis((e.x, e.y), 160.) { v.push((e.y, (e.x, e.y), It::E(i))) } } v.push((me.1 + 1., me, It::Me)); v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let hid = self.hidden();
        for (_, p, it) in v { let q = s(p); match it {
            It::Reed(a) => d.img("fx/reeds", q.0, q.1 - 38. * z, 82. * z, 89. * z, if calm { 0. } else { (t * 1.4 + a).sin() * 0.06 }, [1., 1., 1., if hid { 0.8 } else { 1. }]),
            It::Fire => d.fire(q.0, q.1, 58. * z, t + p.0),
            It::Item(k) => { let b = (t * 2.6 + p.0).sin() * 5.; d.img("fx/soft", q.0, q.1, 130. * z, 64. * z, 0., [1.8, 1.35, 0.5, 0.42]); d.img("fx/soft", q.0, q.1, 52. * z, 20. * z, 0., [0., 0., 0., 0.5]); if k == "fire" { d.img("props/item_fire", q.0, q.1 - 16. * z, 58. * z, 58. * z, 0., [1.; 4]) } else { d.img(&format!("props/item_{k}"), q.0, q.1 - (36. + b) * z, 58. * z, 58. * z, 0., [1.; 4]) } }
            It::Me => { let c = if self.me.flash > 0. { [1.9, 0.7, 0.6, 1.] } else { [1., 1., 1., if hid { 0.72 } else { 1. }] }; d.img("fx/ring", q.0, q.1 - 1. * z, 72. * z, 34. * z, 0., glow(rgb(FELT, 0.55), 1.1)); body(d, &self.me, q, z, if self.boy { 92. } else { 106. }, c, moving);
                if self.slow && self.me.sheet == "hero_temujin_boy" { d.rect(q.0 - 27. * z, q.1 - 52. * z, 54. * z, 11. * z, rgb(WOOD, 1.)); d.rect(q.0 - 25. * z, q.1 - 50. * z, 50. * z, 6. * z, rgb(0x8f6a42, 1.)) } }
            It::E(i) => { let e = &self.ents[i]; let a = if e.dead > 0. { ((0.9 - e.dead) / 0.45).clamp(0., 1.) } else { 1. }; if a <= 0. { continue } let c = if e.flash > 0. { [2.3, 2.1, 1.9, a] } else { [1., 1., 1., a] };
                if e.foe && !e.beast { d.img("fx/disc", q.0, q.1, 74. * z * e.size, 34. * z * e.size, 0., [e.col[0], e.col[1], e.col[2], 0.5 * a]); d.img("fx/ring", q.0, q.1, 82. * z * e.size, 38. * z * e.size, 0., [e.col[0] * 1.4, e.col[1] * 1.4, e.col[2] * 1.4, a]) }
                if e.wind > 0. { let k = 1. - e.wind / 0.55; d.img("fx/disc", q.0, q.1, 170. * k * z, 82. * k * z, 0., [1.7, 0.3, 0.2, 0.4]) }
                if e.horse { d.img("fx/soft", q.0, q.1, 130. * z, 44. * z, 0., [0., 0., 0., 0.5]); d.horse(q.0, q.1, 124. * z, false, 0., c) } else { body(d, e, q, z, 106. * e.size, c, moving) }
                let top = q.1 - (if e.ride { 172. } else if e.beast { 78. } else { 116. }) * e.size * z; if e.foe && e.dead == 0. && e.hp < e.max || e.boss && e.dead == 0. { let bw = 54. * z * e.size; d.rect(q.0 - bw / 2. - 1.5, top - 1.5, bw + 3., 7. * z.max(0.7) + 3., rgb(0x1a120c, 0.8)); d.rect(q.0 - bw / 2., top, bw * e.hp.max(0) as f32 / e.max as f32, 7. * z.max(0.7), glow(rgb(BLOOD, 1.), 1.35)) }
                if e.alert > 0.05 && e.dead == 0. { let k = e.alert.min(1.); d.centred(1, 30. * z.max(0.8), q.0, top - 38. * z, if k > 0.6 { "!" } else { "?" }, [2., 1.2 - k * 0.8, 0.3, 1.]) }
                if self.goal.as_ref().map_or(false, |g| g.kind == "escort" && g.i == 0 && g.mark == i) { d.img("fx/ring", q.0, q.1, 96. * z * pulse, 46. * z * pulse, 0., glow(rgb(GOLD, 1.), 1.5)) }
                if !e.foe && !e.horse && !e.follow && e.dead == 0. && d2((e.x, e.y), me) < 260. && !e.name.is_empty() { let fs = (17. * z).max(13.); let nw = d.a.width(1, fs, &e.name); d.rect(q.0 - nw / 2. - 6., top - 6., nw + 12., fs * 1.3, rgb(0x1d1510, 0.62)); d.centred(1, fs, q.0, top - 6., &e.name, rgb(FELT, 1.)) } } } }
        for f in &self.fxs { let q = s((f.x, f.y)); let k = f.t / f.life; match f.k { 0 => { let a = f.vy.atan2(f.vx); for i in 1..4 { d.img("fx/soft", q.0 - a.cos() * 15. * i as f32 * z, q.1 - a.sin() * 15. * i as f32 * z, 18. * z, 10. * z, a, [1.6, 1.4, 1., 0.35 / i as f32]) } d.img("fx/arrow", q.0, q.1, 54. * z, 13.5 * z, a, [1.; 4]) } 1 => d.img("fx/slash", q.0, q.1, (84. + 40. * k) * z, (84. + 40. * k) * z, f.vy.atan2(f.vx), [2., 1.8, 1.3, 1. - k]), _ => d.img("fx/disc", q.0, q.1, 9. * z * (1. - k), 9. * z * (1. - k), 0., [2.4, 0.55 + (1. - k) * 0.6, 0.25, 1.]) } }
        // ---- light and weather
        // the land is alive: smoke off the fires, birds overhead with their shadows, seed blowing on the wind
        let clock = d.clock;
        if !calm {
            for f in self.fires.iter().chain(&self.embers) { if !vis(*f, 200.) { continue } for i in 0..6 { let a = (clock * 0.16 + i as f32 / 6. + f.0 * 0.01).fract(); let q = s((f.0 + a * a * 70. + (clock + i as f32 * 2.).sin() * 8. * a, f.1 - 40. - a * 190.)); let r = (20. + a * 62.) * z; d.img("fx/soft", q.0, q.1, r, r, 0., [0.42, 0.38, 0.36, 0.26 * (a * 3.1416).sin()]) } }
            if self.time != "night" { for i in 0..5 { let f = i as f32; let x = (clock * 52. + f * 34.) % (self.w + 900.) - 300.; let y = 250. + (f - 2.).abs() * 30. + (clock * 0.7 + f).sin() * 14. + ((clock * 52.) / (self.w + 900.)).floor() % 4. * 190.; let flap = (clock * 6. + f * 1.3).sin() * 0.55;
                let q = s((x, y)); let sh = s((x + 60., y + 150.)); d.img("fx/soft", sh.0, sh.1, 34. * z, 13. * z, 0., [0., 0., 0., 0.22]);
                for side in [-1f32, 1.] { d.line(q, (q.0 + side * 13. * z, q.1 - 9. * flap * z), 2.6 * z, rgb(0x241a12, 0.85)) } } }
            for i in 0..22 { let f = i as f32; let x = (f * 263. + clock * (38. + (f % 5.) * 11.)) % self.w; let y = (f * 397. + (clock * 1.3 + f).sin() * 26. + clock * 7.) % self.h; if !vis((x, y), 10.) { continue } let q = s((x, y)); d.img("fx/disc", q.0, q.1, 4.4 * z, 2.2 * z, (clock * 3. + f).sin(), [1., 0.95, 0.74, 0.55]) }
        }
        let night = self.time == "night"; let lights: Vec<P> = self.fires.iter().chain(&self.embers).copied().collect();
        match self.time.as_str() { "dawn" => d.rect(0., 0., w, h, [1., 0.62, 0.36, 0.05]), "dusk" => d.rect(0., 0., w, h, [0.62, 0.20, 0.22, 0.07]), _ => {} }
        if night { let q = s((self.me.x, self.me.y - 40.)); let r = 1250. * z; let c = [0.02, 0.045, 0.16, 0.66]; d.img("fx/hole", q.0, q.1, r, r, 0., c); let (l, tp, rt, bt) = (q.0 - r / 2., q.1 - r / 2., q.0 + r / 2., q.1 + r / 2.); if tp > 0. { d.rect(0., 0., w, tp, c) } if bt < h { d.rect(0., bt, w, h - bt, c) } if l > 0. { d.rect(0., tp.max(0.), l, bt.min(h) - tp.max(0.), c) } if rt < w { d.rect(rt, tp.max(0.), w - rt, bt.min(h) - tp.max(0.), c) }
            for f in &lights { let q = s(*f); let k = 1. + (t * 8. + f.0).sin() * 0.05; d.img("fx/soft", q.0, q.1 - 20. * z, 620. * z * k, 480. * z * k, 0., [1.5, 0.72, 0.24, 0.34]) } d.img("fx/soft", q.0, q.1, 420. * z, 330. * z, 0., [1., 0.8, 0.5, 0.12]); for (i, m) in self.motes.iter().enumerate().take(26) { let a = ((t * 1.1 + i as f32 * 2.1).sin()).max(0.); let p = (m.0 * w + (t * 0.35 + m.2 * 9.).sin() * 40., m.1 * h + (t * 0.5 + i as f32).cos() * 26.); d.img("fx/soft", p.0, p.1, 13. * z.max(0.8), 13. * z.max(0.8), 0., [2., 2.6, 0.8, a * 0.85]) } }
        if self.time == "dawn" || self.time == "dusk" { let c = if self.time == "dawn" { [1.25, 0.98, 0.62, 1.] } else { [1.2, 0.62, 0.36, 1.] }; d.img("fx/soft", w * 0.12, -h * 0.04, w.max(h) * 1.25, w.max(h) * 0.95, 0., [c[0], c[1], c[2], 0.20]); for i in 0..4 { let f = i as f32; let a = 0.10 + 0.05 * (t * 0.3 + f * 1.9).sin(); d.img("fx/shaft", w * (0.10 + f * 0.2), h * 0.42, w.max(420.) * 0.15, h * 1.35, -0.48 + f * 0.05, [c[0], c[1], c[2], a]) } }
        for (i, m) in self.motes.iter().enumerate() { let f = i as f32; match self.fx.as_str() {
            "snow" => { let v = 40. + m.2 * 50.; let x = (m.0 * w + (t * 0.7 + f).sin() * 24. - t * 16.).rem_euclid(w + 20.); let y = (m.1 * h + t * v).rem_euclid(h + 20.); let r = 4. + m.2 * 7.; d.img("fx/soft", x, y, r, r, 0., [1.3, 1.35, 1.45, 0.95]) }
            "dust" => if i < 34 { let x = (m.0 * w + t * (120. + m.2 * 170.)).rem_euclid(w + 200.) - 100.; d.img("fx/soft", x, m.1 * h + (t + f).sin() * 12., 90. + m.2 * 120., 5. + m.2 * 5., -0.05, [1., 0.86, 0.62, 0.12]); if i < 5 { d.img("fx/cloud", (x * 1.4).rem_euclid(w + 500.) - 200., m.1 * h, 620. * z, 230. * z, 0., [0.95, 0.80, 0.56, 0.13]) } },
            "ash" => { let y = h - (m.1 * h + t * (22. + m.2 * 34.)).rem_euclid(h + 20.); let x = (m.0 * w + (t * 0.8 + f).sin() * 34.).rem_euclid(w); if i % 3 == 0 { d.img("fx/disc", x, y, 3.4, 3.4, 0., [2.8, 1.1, 0.3, (0.5 + (t * 5. + f).sin() * 0.5).max(0.)]) } else { d.img("fx/disc", x, y, 3., 3., 0., [0.3, 0.27, 0.27, 0.5]) } }
            _ => if !night && i < 26 { let x = (m.0 * w + t * (10. + m.2 * 14.)).rem_euclid(w); let y = m.1 * h + (t * 0.6 + f).sin() * 18.; d.img("fx/soft", x, y, 5., 5., 0., [1.8, 1.6, 1.1, 0.35 + 0.3 * (t + f).sin()]) } } }
        d.img("fx/vignette", w / 2., h / 2., w * 1.02, h * 1.02, 0., [0.10, 0.05, 0.04, 0.62]); if self.me.hp <= 2 || self.me.flash > 0. { d.img("fx/vignette", w / 2., h / 2., w, h, 0., [0.75, 0.08, 0.05, 0.35 + 0.15 * (t * 5.).sin()]) }
        // ---- the arrow that shows the way
        if let Some(tg) = self.target() { let dist = d2(me, tg); if dist > 190. { let n = self.way(me, tg); let a = (n.1 - me.1).atan2(n.0 - me.0); let r = 78. + (t * 4.).sin() * 5.; let q = s((me.0 + a.cos() * r, me.1 - 30. + a.sin() * r * 0.8)); d.img("fx/chevron", q.0 + 1.5, q.1 + 2.5, 31. * z.max(0.8), 31. * z.max(0.8), a, [0.1, 0.05, 0.02, 0.6]); d.img("fx/chevron", q.0, q.1, 29. * z.max(0.8), 29. * z.max(0.8), a, glow(rgb(GOLD, 1.), 1.5)) } } let _ = tale;
    }
}
fn tick(e: &mut Ent, dt: f32) { if e.atk > 0. { e.atk += dt; if e.atk > 0.24 { e.atk = 0. } } }
fn inside(p: P, q: &[P]) -> bool { let mut c = false; if q.is_empty() { return c } let mut j = q.len() - 1; for i in 0..q.len() { if (q[i].1 > p.1) != (q[j].1 > p.1) && p.0 < (q[j].0 - q[i].0) * (p.1 - q[i].1) / (q[j].1 - q[i].1) + q[i].0 { c = !c } j = i } c }
fn night_time(t: &str) -> bool { t == "night" }
fn body(d: &mut Draw, e: &Ent, q: P, z: f32, tall: f32, c: Col, moving: bool) {
    let sh = [0., 0., 0., 0.55 * c[3]]; let step = if moving { e.step } else { 0. }; let side = if e.right { 1. } else { -1. };
    let strike = (e.atk / 0.24).min(1.); let windup = if e.wind > 0. { 1. - e.wind / 0.55 } else { 0. }; let hit = (e.flash / 0.16).clamp(0., 1.); let fall = (e.dead / 0.34).min(1.);
    if e.beast { d.img("fx/soft", q.0, q.1, 118. * z, 34. * z, 0., sh); let from = d.cmds.len(); d.wolf(q.0, q.1, z, e.right, step, windup, strike, c); if fall > 0. { d.pose(from, (q.0, q.1 - 20. * z), -side * 2.6 * fall, 1., 1., -side * 16. * fall * z, 8. * fall * z) } return }
    d.img("fx/soft", q.0, q.1, if e.ride { 150. } else { 80. } * z, if e.ride { 46. } else { 30. } * z, 0., sh);
    let from = d.cmds.len(); let t = d.clock + (e.name.len() as f32) * 1.7 + e.size * 9.;
    if e.ride { d.rider(&e.sheet, q.0, q.1, tall * z, e.right, step, c) } else { d.person(&e.sheet, q.0, q.1, tall * z, e.dir, step, 0., c) }
    let (mut rot, mut sx, mut sy, mut dx, mut dy) = (0., 1., 1., 0., 0.);
    if !e.ride { if step > 0. { let a = (step * 5.2).cos(); rot = a * 0.045 + match e.dir { 1 => -0.07, 2 => 0.07, _ => 0. }; sy = 1. + 0.025 * a.abs(); sx = 1. - 0.02 * a.abs() } else { let a = (t * 2.3).sin(); sy = 1. + 0.018 * a; sx = 1. - 0.009 * a; rot = (t * 0.7).sin() * 0.012 } }
    if windup > 0. { rot = -side * 0.2 * windup; sy = 1. - 0.06 * windup; dx = -e.face.0 * 8. * windup * z }
    if strike > 0. { let a = (strike * 3.1416).sin(); rot = side * 0.3 * a; sx = 1. + 0.06 * a; dx = e.face.0 * 18. * a * z; dy = e.face.1 * 12. * a * z }
    if hit > 0. && e.dead == 0. { rot = -side * 0.2 * hit; dx = -side * 7. * hit * z; sy = 1. - 0.08 * hit }
    if fall > 0. { rot = -side * 1.5 * fall * fall; dy = -(fall * 3.14).sin() * 10. * z }
    d.pose(from, q, rot, sx, sy, dx, dy);
}
fn dir(x: f32, y: f32) -> usize { if x.abs() > y.abs() * 0.8 { if x < 0. { 1 } else { 2 } } else if y < 0. { 3 } else { 0 } }
fn seg(p: P, w: &[f32; 4]) -> (P, f32) { let (dx, dy) = (w[2] - w[0], w[3] - w[1]); let k = (((p.0 - w[0]) * dx + (p.1 - w[1]) * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.); let q = (w[0] + dx * k, w[1] + dy * k); (q, d2(p, q)) }
fn cross(a: P, b: P, w: &[f32; 4]) -> bool { let o = |p: P, q: P, r: P| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0); let (c, e) = ((w[0], w[1]), (w[2], w[3])); o(a, b, c) * o(a, b, e) < 0. && o(c, e, a) * o(c, e, b) < 0. }
