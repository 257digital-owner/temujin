//! Temujin: Wolf of the Steppe. The whole game except the window: feed it input, read back the draw list and sounds.
mod anim;
pub mod cine; pub mod draw; pub mod json; pub mod scene; pub mod state;
use draw::*; use json::J; use scene::{Ctl, Ev, Scene}; use state::*;
use std::collections::VecDeque;

pub const STORY: &str = include_str!("../story.json"); pub const ASSETS: &str = include_str!("../assets.json");

#[derive(Clone, Copy, Debug, PartialEq)] pub enum Phase { Down, Move, Up }
#[derive(Clone, Copy, Debug)] pub struct Touch { pub id: u64, pub x: f32, pub y: f32, pub phase: Phase }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Key { Go, Back, Up, Down, Num(usize), Dev }
#[derive(Default)] pub struct Input { pub dt: f32, pub w: f32, pub h: f32, pub mx: f32, pub my: f32, pub act: bool, pub keys: Vec<Key>, pub touches: Vec<Touch>, pub scroll: f32 }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Scr { Menu, Cine, Card, Play, Result, Map, Log, Set, Dev, EndCard }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Act { None, Next, Choose(usize), Pause, Resume, New, NewYes, Continue, ToMap, ToLog, ToSet, ToMenu, Mission(usize), MissionYes, Speed, Calm, Sound, Skip, SkipScene, Val(usize, i32), Ending(usize), Jump(usize), CloseAsk }
#[derive(Clone, Copy, PartialEq, Debug)] enum Mode { Say, Ask, Do }
#[derive(Clone, Debug)] pub struct Line { pub who: String, pub text: String }

pub struct Game {
    pub st: &'static J, pub d: Draw, pub s: State, pub scr: Scr, pub t: f32, pub w: f32, pub h: f32, u: f32,
    pub sounds: Vec<&'static str>, pub ambient: &'static str, pub save: Option<String>, pub hits: Vec<([f32; 4], Act)>, focus: usize, press: Option<(u64, f32, f32, f32)>, stick: Option<(u64, f32, f32, f32, f32)>, tapped: bool, scroll: f32, drag: f32, reach_y: f32,
    pub mi: usize, pub q: VecDeque<&'static J>, mode: Mode, say: Vec<Line>, si: usize, shown: f32, pub ask: Option<&'static J>, pub scene: Option<Scene>, paused: bool, confirm: Option<(String, Act)>, toast: (String, f32), pending: usize,
    shots: Vec<&'static J>, sh: usize, sht: f32, after: usize, fade: f32, cardt: f32, titletaps: u32, from: Scr, seen_high: bool,
}

pub fn parse_line(st: &J, t: &Tale, raw: &str) -> Option<Line> {
    let mut s = raw; while let Some(r) = s.strip_prefix('[') { let (c, rest) = r.split_once(']')?; if !t.ok(c) { return None } s = rest.trim_start() }
    if let Some((n, r)) = s.split_once(": ") { if st.g("CAST").has(n) { return Some(Line { who: n.into(), text: r.into() }) } } Some(Line { who: String::new(), text: s.into() })
}
/// "[cond]text|[cond]text" - the first that holds.
pub fn pick(t: &Tale, s: &str) -> String { if !s.starts_with('[') { return s.into() } for p in s.split("|[") { let p = p.trim_start_matches('['); if let Some((c, r)) = p.split_once(']') { if t.ok(c) { return r.into() } } } String::new() }

impl Game {
    pub fn new(saved: Option<&str>) -> Game {
        let st: &'static J = Box::leak(Box::new(J::parse(STORY).expect("story.json"))); let a = Assets::load(&J::parse(ASSETS).expect("assets.json"));
        Game { st, d: Draw::new(a), s: saved.and_then(State::load).unwrap_or_default(), scr: Scr::Menu, t: 0., w: 390., h: 780., u: 1., sounds: vec![], ambient: "wind", save: None, hits: vec![], focus: 0, press: None, stick: None, tapped: false, scroll: 0., drag: 0., reach_y: 0., mi: 0, q: VecDeque::new(), mode: Mode::Do, say: vec![], si: 0, shown: 0., ask: None, scene: None, paused: false, confirm: None, toast: (String::new(), 0.), pending: 0, shots: vec![], sh: 0, sht: 0., after: 0, fade: 1., cardt: 0., titletaps: 0, from: Scr::Menu, seen_high: false }
    }
    pub fn missions(&self) -> &'static [J] { self.st.g("MISSIONS").a() }
    fn m(&self) -> &'static J { &self.missions()[self.mi.min(32)] }
    fn keep(&mut self) { self.save = Some(self.s.save()) }
    fn go(&mut self, s: Scr) { self.scr = s; self.fade = 1.; self.focus = 0; self.scroll = 0.; self.cardt = 0.; self.paused = false; self.stick = None }
    pub fn hero(&self) -> &'static str { match self.m().g("hero").s() { "boy" => "hero_temujin_boy", "young" => "hero_temujin_young", "khan" => "hero_temujin_khan", n => self.st.g("CAST").g(n).g("sheet").s() } }
    fn lines(&self, v: &J) -> Vec<Line> { v.a().iter().filter_map(|l| parse_line(self.st, &self.s.t, l.s())).collect() }

    // ---------- flow ----------
    pub fn open_cine(&mut self, shots: &'static J, after: usize) { self.shots = shots.a().iter().collect(); self.sh = 0; self.after = after; self.go(Scr::Cine); self.shot() }
    fn shot(&mut self) { self.sht = 0.; self.fade = if self.sh == 0 { 1. } else { 0.8 }; let s = self.shots[self.sh]; self.say = self.lines(s.g("say")); self.si = 0; self.shown = 0.; let a = s.g("sound").s(); self.ambient = "wind"; match a { "wolf" => self.sounds.push("wolf"), "drum" => self.sounds.push("drum"), "fiddle" => self.sounds.push(if s.has("final") { "fiddle_full" } else { "fiddle" }), "song" => self.sounds.push("song"), "bells" => self.sounds.push("bells"), "march" => self.sounds.push("march"), "hooves" => self.sounds.push("hooves"), "argue" => self.sounds.push("argue"), _ => {} } }
    pub fn open_mission(&mut self, i: usize) { self.mi = i; self.s.begin(i, self.missions()[i].g("id").s()); self.keep(); self.scene = None; self.ask = None; self.q.clear(); self.sounds.push("motif"); self.go(Scr::Card) }
    fn enter(&mut self) {
        let m = self.m(); let mut sc = Scene::new(self.st, m, &self.s.t, self.hero()); sc.use_heights(&self.d.a); self.scene = Some(sc); self.q = m.g("steps").a().iter().collect(); self.go(Scr::Play); self.say = self.lines(m.g("intro")); self.si = 0; self.shown = 0.; self.mode = Mode::Say; self.ask = None
    }
    fn advance(&mut self) {
        while let Some(x) = self.q.pop_front() {
            if !self.s.t.ok(x.g("if").s()) { continue }
            if x.has("d") { self.s.t.apply(x.g("d").s()) }
            if let Some(sc) = &mut self.scene { sc.stage(self.st, x); if x.has("place") { self.fade = 1.; sc.use_heights(&self.d.a) } }
            if x.has("say") { self.say = self.lines(x.g("say")); if !self.say.is_empty() { self.si = 0; self.shown = 0.; self.mode = Mode::Say; return } }
            if x.has("ask") { self.ask = Some(x); self.mode = Mode::Ask; self.focus = 0; self.cardt = 0.; self.sounds.push("tap"); return }
            if x.has("do") { if let Some(sc) = &mut self.scene { sc.start(self.st, x, &self.s.t) } self.mode = Mode::Do; self.cardt = 0.; return }
        }
        let id = self.m().g("id").s(); self.say = self.lines(self.m().g("result")); let r: Vec<String> = self.say.iter().map(|l| l.text.clone()).collect(); if let Some(x) = r.first() { self.s.t.log.push((id.into(), x.clone())) }
        self.s.finish(self.mi); self.keep(); self.sounds.push("fiddle"); self.go(Scr::Result)
    }
    pub fn choose(&mut self, i: usize) {
        let Some(k) = self.ask else { return }; let o = k.g("o").i(i); if *o == J::Null { return } self.ask = None; self.sounds.push("drum");
        self.s.t.apply(o.g("d").s()); self.s.t.flag(o.g("f").s()); let id = self.m().g("id").s(); self.s.t.log.push((id.into(), o.g("j").s().into()));
        for x in o.g("s").a().iter().rev() { self.q.push_front(x) } self.say = self.lines(o.g("r")); self.si = 0; self.shown = 0.; if self.say.is_empty() { self.advance() } else { self.mode = Mode::Say }
    }
    fn next_line(&mut self) {
        let n = self.say.get(self.si).map_or(0, |l| l.text.chars().count()); if (self.shown as usize) < n { self.shown = n as f32; return } self.sounds.push("tap"); self.si += 1; self.shown = 0.; if self.si >= self.say.len() { self.advance() }
    }
    fn next_shot_line(&mut self) {
        let n = self.say.get(self.si).map_or(0, |l| l.text.chars().count()); if (self.shown as usize) < n { self.shown = n as f32; return } if self.si + 1 < self.say.len() { self.si += 1; self.shown = 0.; return }
        if self.sh + 1 < self.shots.len() { self.sh += 1; self.shot() } else { self.end_cine() }
    }
    fn end_cine(&mut self) { if self.after == 0 { self.open_mission(0) } else { self.go(Scr::EndCard); self.sounds.push("drum") } }
    pub fn play_ending(&mut self, n: usize) { self.s.ended = n; self.keep(); let k = n.to_string(); let shots = self.st.g("ENDINGS").g(&k).g("shots"); self.open_cine(shots, n) }
    fn after_result(&mut self) { if self.mi + 1 >= 33 { let e = self.s.t.ending(); self.play_ending(e) } else { self.open_mission(self.mi + 1) } }

    pub fn act(&mut self, a: Act) {
        if a != Act::None { self.sounds.push("tap") }
        match a {
            Act::None => {} Act::CloseAsk => self.confirm = None,
            Act::Next => match self.scr { Scr::Card => self.enter(), Scr::Play if self.mode == Mode::Say => self.next_line(), Scr::Cine => self.next_shot_line(), Scr::Result => self.after_result(), Scr::EndCard => { self.go(Scr::Menu) } _ => {} },
            Act::Choose(i) => self.choose(i), Act::Pause => { self.paused = true; self.focus = 0 } Act::Resume => self.paused = false,
            Act::New => if self.s.begun { self.confirm = Some(("Start a new story? The one you have now will be lost.".into(), Act::NewYes)) } else { self.act(Act::NewYes) },
            Act::NewYes => { self.confirm = None; self.s.reset(); self.keep(); let o = self.st.g("OPENING"); self.open_cine(o, 0) }
            Act::Continue => { let i = self.s.reached; if i >= 33 { self.go(Scr::Map) } else { self.open_mission(i) } }
            Act::ToMap => { self.from = self.scr; self.go(Scr::Map); let r = self.s.reached.min(32) as f32; self.scroll = (r * 76. * self.u - self.h * 0.35).max(0.) } Act::ToLog => { self.from = self.scr; self.go(Scr::Log) } Act::ToSet => { self.from = self.scr; self.go(Scr::Set) } Act::ToMenu => { self.scene = None; self.go(Scr::Menu) }
            Act::Mission(i) => if i <= self.s.reached { if i < self.s.reached { self.pending = i; self.confirm = Some((format!("Go back to {}? The story after it will be unwritten.", self.missions()[i].g("title").s()), Act::MissionYes)) } else { self.open_mission(i) } },
            Act::MissionYes => { self.confirm = None; self.open_mission(self.pending) }
            Act::Speed => { self.s.set.speed = (self.s.set.speed + 1) % 4; self.keep() } Act::Calm => { self.s.set.calm = !self.s.set.calm; self.keep() } Act::Sound => { self.s.set.sound = !self.s.set.sound; self.keep() }
            Act::Skip => self.end_cine(), Act::SkipScene => { self.paused = false; if self.mode == Mode::Do { if let Some(s) = &mut self.scene { s.skip() } self.advance() } }
            Act::Val(k, n) => { let v = match k { 0 => &mut self.s.t.loyalty, 1 => &mut self.s.t.fear, _ => &mut self.s.t.kin }; *v = Some((v.unwrap_or(50) + n).clamp(0, 100)) }
            Act::Ending(n) => self.play_ending(n), Act::Jump(i) => { let t = self.s.t.clone(); self.s.snaps.clear(); while self.s.snaps.len() <= i { self.s.snaps.push(t.clone()) } self.open_mission(i) }
        }
    }

    // ---------- one frame ----------
    pub fn frame(&mut self, i: &Input) {
        let dt = i.dt.min(0.05); self.t += dt; self.d.clock = self.t; self.cardt += dt; self.sht += dt; (self.w, self.h) = (i.w.max(200.), i.h.max(200.)); self.u = (self.w.min(self.h) / 400.).clamp(0.85, 1.45); self.fade = (self.fade - dt * 1.7).max(0.); self.toast.1 -= dt; self.tapped = false;
        let playing = self.scr == Scr::Play && self.mode == Mode::Do && !self.paused && self.confirm.is_none();
        let mut tap: Option<(f32, f32)> = None;
        for t in &i.touches { match t.phase {
            Phase::Down => { self.press = Some((t.id, t.x, t.y, 0.)); let on_btn = self.hits.iter().any(|(r, a)| *a != Act::None && inside(r, t.x, t.y)); if playing && !on_btn && self.stick.is_none() { self.stick = Some((t.id, t.x, t.y, t.x, t.y)) } }
            Phase::Move => { if let Some(s) = &mut self.stick { if s.0 == t.id { s.3 = t.x; s.4 = t.y; let (dx, dy) = (s.3 - s.1, s.4 - s.2); let l = dx.hypot(dy); let m = 62. * self.u; if l > m { s.1 = s.3 - dx / l * m; s.2 = s.4 - dy / l * m } } } if let Some(p) = &mut self.press { if p.0 == t.id { if !playing { self.drag = p.2 + p.3 - t.y; self.scroll = (self.scroll + (p.2 - p.3 - t.y)).max(0.); } p.3 = p.2 - t.y } } }
            Phase::Up => { if let Some(p) = self.press { if p.0 == t.id { if (t.x - p.1).hypot(t.y - p.2) < 16. { tap = Some((p.1, p.2)) } self.press = None } } if self.stick.map_or(false, |s| s.0 == t.id) { self.stick = None } } } }
        self.scroll = (self.scroll + i.scroll).clamp(0., (self.reach_y - self.h * 0.55).max(0.));
        let live: Vec<Act> = self.hits.iter().map(|h| h.1).filter(|a| *a != Act::None).collect();
        let mut todo = vec![];
        if let Some((x, y)) = tap { if let Some((_, a)) = self.hits.iter().rev().find(|(r, _)| inside(r, x, y)) { todo.push(*a) } else if playing { self.tapped = true } if self.scr == Scr::Menu && y < self.h * 0.3 { self.titletaps += 1; if self.titletaps >= 7 { self.titletaps = 0; self.go(Scr::Dev) } } }
        for k in &i.keys { match k { Key::Dev => if self.scr == Scr::Menu { self.go(Scr::Dev) }, Key::Back => todo.push(if self.confirm.is_some() { Act::CloseAsk } else { match self.scr { Scr::Play => if self.paused { Act::Resume } else { Act::Pause }, Scr::Cine => Act::Skip, Scr::Menu => Act::None, _ => Act::ToMenu } }),
            Key::Up => self.focus = self.focus.saturating_sub(1), Key::Down => self.focus = (self.focus + 1).min(live.len().saturating_sub(1)), Key::Num(n) => if self.ask.is_some() && self.mode == Mode::Ask { todo.push(Act::Choose(n - 1)) },
            Key::Go => if !playing { let a = if self.scr == Scr::Cine || self.scr == Scr::Play && self.mode == Mode::Say && !self.paused { Act::Next } else { live.get(self.focus).copied().unwrap_or(Act::None) }; todo.push(a) } } }
        for a in todo { self.act(a) }
        // letters appear one by one
        if self.scr == Scr::Cine || self.scr == Scr::Play && self.mode == Mode::Say && !self.paused { let cps = [26., 46., 90., 9999.][self.s.set.speed as usize]; self.shown += dt * cps }
        if self.scr == Scr::Cine { let s = self.shots[self.sh]; if self.say.is_empty() && self.sht > s.g("hold").f_or(4.) { self.next_shot_line() } }
        if playing && self.scr == Scr::Play && self.mode == Mode::Do {
            let (mut mx, mut my) = (i.mx, i.my); if let Some(s) = self.stick { let r = 50. * self.u; mx = (s.3 - s.1) / r; my = (s.4 - s.2) / r; if mx.hypot(my) < 0.22 { mx = 0.; my = 0. } }
            let c = Ctl { mx, my, act: i.act || self.tapped }; let ev = self.scene.as_mut().map(|s| s.update(dt, c, self.st, &self.s.t)).unwrap_or_default(); let mut done = false;
            for e in ev { match e { Ev::Snd(s) => self.sounds.push(s), Ev::Caught => { self.toast = ("They saw you. Try again.".into(), 2.2); self.sounds.push("caught"); self.fade = 0.7 } Ev::Fell => { self.toast = ("Get up. Try again.".into(), 2.2); self.sounds.push("caught"); self.fade = 0.7 } Ev::Done => done = true } }
            if self.scene.as_ref().map_or(false, |s| s.high && s.bow && s.goal_kind() == "fight") && !self.seen_high { self.seen_high = true; self.toast = ("High ground. Your arrows hit harder from here.".into(), 3.4) }
            if done { self.sounds.push("done"); self.advance() }
        }
        self.ambient = if !self.s.set.sound { "" } else if self.scr == Scr::Play && self.scene.as_ref().map_or(false, |s| s.time == "night") { "crackle" } else { "wind" }; if !self.s.set.sound { self.sounds.clear() }
        self.render(dt)
    }

    // ---------- screens ----------
    fn hit(&mut self, r: [f32; 4], a: Act) { self.hits.push((r, a)) }
    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32) {
        let u = self.u; self.d.rect(x + 4. * u, y + 6. * u, w, h, [0., 0., 0., 0.32 * a]); self.d.rect(x, y, w, h, rgb(0x241a13, 0.94 * a)); self.d.rect(x, y, w, h * 0.5, rgb(0x5a3a26, 0.05 * a)); self.d.frame(x, y, w, h, 1.6 * u, rgb(GOLD, 0.95 * a)); self.d.frame(x + 4.5 * u, y + 4.5 * u, w - 9. * u, h - 9. * u, 0.8 * u, rgb(GOLD, 0.4 * a));
    }
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, a: Act, strong: bool) {
        let n = self.hits.iter().filter(|h| h.1 != Act::None).count(); let on = n == self.focus; let u = self.u; self.d.rect(x + 2. * u, y + 3. * u, w, h, [0., 0., 0., 0.4]);
        self.d.rect(x, y, w, h, if strong { rgb(BLOOD, 1.) } else { rgb(0x33251b, 0.96) }); self.d.rect(x, y, w, h * 0.5, [1., 0.85, 0.6, 0.02]); self.d.frame(x, y, w, h, if on { 2.2 * u } else { 1.2 * u }, if on { glow(rgb(GOLD, 1.), 1.25) } else { rgb(GOLD, 0.75) }); let fs = (h * 0.42).min(20. * u); let tw = self.d.a.width(1, fs, s); let fs = if tw > w - 20. { fs * (w - 20.) / tw } else { fs }; self.d.centred(1, fs, x + w / 2., y + (h - fs * 1.2) / 2., s, rgb(FELT, 1.)); self.hit([x, y, w, h], a)
    }
    fn render(&mut self, dt: f32) {
        self.d.cmds.clear(); self.hits.clear(); let (w, h, u, t) = (self.w, self.h, self.u, self.t); let calm = self.s.set.calm;
        match self.scr {
            Scr::Menu => {
                let v = cine::View { zoom: 0.55, ..Default::default() }; cine::steppe(&mut self.d, w, h, t, &v, calm); self.d.img("fx/fade", w / 2., h * 0.8, w, h * 0.42, 0., rgb(0x1a100b, 0.82));
                let wide = w > h; let ts = if wide { (h * 0.17).min(w * 0.11) } else { w * 0.185 }; let ty = h * if wide { 0.07 } else { 0.085 }; let title = "Temujin"; self.d.centred(1, ts, w / 2. + ts * 0.03, ty + ts * 0.04, title, rgb(0x2a1410, 0.55)); self.d.centred(1, ts, w / 2., ty, title, rgb(0x3a1712, 1.)); let sub = "Wolf of the Steppe"; self.d.centred(2, ts * 0.36, w / 2., ty + ts * 1.10, sub, rgb(0x4a2218, 1.));
                let mut b: Vec<(&str, Act)> = vec![]; if self.s.begun { b.push(("Continue", Act::Continue)) } b.push(("New game", Act::New)); if self.s.begun { b.push(("Act map", Act::ToMap)); b.push(("Chronicle", Act::ToLog)) } b.push(("Settings", Act::ToSet));
                let (bw, bh, gap) = ((w * 0.72).min(330. * u), 48. * u, 11. * u); if wide { let n = b.len() as f32; let bw = ((w - 60.) / n - 12.).min(210. * u); let x0 = (w - (bw + 12.) * n + 12.) / 2.; for (i, (s, a)) in b.iter().enumerate() { self.button(x0 + i as f32 * (bw + 12.), h - bh - 30. * u, bw, bh, s, *a, i == 0) } } else { let y0 = h - (bh + gap) * b.len() as f32 - 26. * u; for (i, (s, a)) in b.iter().enumerate() { self.button((w - bw) / 2., y0 + i as f32 * (bh + gap), bw, bh, s, *a, i == 0) } }
            }
            Scr::Cine => {
                let s = self.shots[self.sh]; let last = self.si + 1 >= self.say.len(); let p = (self.sht / 9.).min(1.); cine::shot(&mut self.d, self.st, s, w, h, t, self.sht, p, calm); self.hit([0., 0., w, h], Act::Next);
                let pw = (w - 32.).min(680. * u); let x = (w - pw) / 2.; let see = s.g("see").i(0).s(); let note = s.g("note").s(); let mut y = 14. * u;
                if !note.is_empty() { let nw = pw - 92. * u; let nh = self.d.height(2, 15. * u, nw - 16. * u, note); let tw = if nh > 24. * u { nw } else { self.d.a.width(2, 15. * u, note) + 18. * u }; self.d.rect(x, y, tw, nh + 10. * u, rgb(0x241a13, 0.72)); self.d.para(2, 15. * u, x + 8. * u, y + 5. * u, nw - 16. * u, note, rgb(FELT, 0.95), false, 999); y += 0. } let _ = y;
                let line = self.say.get(self.si).cloned(); let fs = 22. * u; let ss = 16. * u; let sh_ = if see.is_empty() || self.si > 0 { 0. } else { self.d.height(2, ss, pw - 40. * u, see) + 10. * u };
                if line.is_some() || sh_ > 0. { let lh = line.as_ref().map_or(0., |l| self.d.height(0, fs, pw - 40. * u, &l.text) + if l.who.is_empty() { 0. } else { 26. * u }); let ph = lh + sh_ + 34. * u; let py = h - ph - 20. * u; self.panel(x, py, pw, ph, 1.); let mut yy = py + 17. * u;
                    if sh_ > 0. { yy = self.d.para(2, ss, x + 20. * u, yy, pw - 40. * u, see, rgb(0xd9b98c, 1.), false, 999) + 10. * u } if let Some(l) = line { if !l.who.is_empty() { self.d.text(1, 18. * u, x + 20. * u, yy, &l.who, glow(rgb(GOLD, 1.), 1.1)); yy += 26. * u } self.d.para(0, fs, x + 20. * u, yy, pw - 40. * u, &l.text, rgb(FELT, 1.), false, self.shown as usize); if self.shown as usize >= l.text.chars().count() { let b = (t * 3.).sin() * 2.5; self.d.img("fx/chevron", x + pw - 20. * u, h - 36. * u + b, 13. * u, 13. * u, if last { 0. } else { 1.571 }, rgb(GOLD, 1.)) } } }
                self.button(w - 84. * u, 12. * u, 72. * u, 40. * u, "Skip", Act::Skip, false)
            }
            Scr::Card => {
                let m = self.m(); let act = &self.st.g("ACTS").a()[(m.g("id").s().as_bytes()[0] - b'1') as usize]; let z = 1.12 + if calm { 0. } else { self.cardt * 0.006 }; self.d.cover(&format!("maps/{}", m.g("map").s()), [0., 0., w, h], m.g("start").i(0).f() / 100., m.g("start").i(1).f() / 100., z, [1.; 4]); self.d.rect(0., 0., w, h, rgb(0x20120c, 0.46)); self.d.img("fx/fade", w / 2., h * 0.62, w, h * 0.78, 0., rgb(0x170d08, 0.92));
                let pw = (w - 40.).min(640. * u); let x = (w - pw) / 2.; let n = m.g("id").s()[2..].to_string(); let ttl = m.g("title").s(); let mut ts = 44. * u; while self.d.a.wrap(1, ts, ttl, pw).len() > 2 { ts *= 0.92 }
                let (gs, es) = (19. * u, 17. * u); let hh = 60. * u + self.d.height(1, ts, pw, ttl) + self.d.height(0, gs, pw, m.g("goal").s()) + self.d.height(2, es, pw, m.g("enemies").s()) + self.d.height(2, es, pw, m.g("where").s()) + 130. * u; let mut y = (h - hh - 10. * u).max(16. * u).min(h * 0.42);
                let age = m.g("age").f() as i32; let l1 = format!("Act {}: {}{}", &m.g("id").s()[..1], act.g("n").s(), if age > 0 { format!(", age {age}") } else { String::new() }); y = self.d.para(1, 17. * u, x, y, pw, &l1, glow(rgb(GOLD, 1.), 1.1), false, 999); y = self.d.para(1, 17. * u, x, y, pw, &format!("Mission {n}"), rgb(FELT, 0.85), false, 999) + 2. * u; y = self.d.para(1, ts, x, y, pw, ttl, rgb(FELT, 1.), false, 999); y = self.d.para(2, es, x, y + 2. * u, pw, m.g("where").s(), rgb(DUSK, 1.), false, 999) + 8. * u; self.d.rect(x, y, 64. * u, 2.4 * u, rgb(BLOOD, 1.)); y += 14. * u;
                y = self.d.para(0, gs, x, y, pw, m.g("goal").s(), rgb(FELT, 1.), false, 999) + 9. * u; self.d.para(2, es, x, y, pw, m.g("enemies").s(), rgb(0xd9b98c, 1.), false, 999); let bw = (pw).min(260. * u); self.button(x, h - 74. * u, bw, 52. * u, "Begin", Act::Next, true); self.button(w - 84. * u, 12. * u, 72. * u, 40. * u, "Menu", Act::ToMenu, false)
            }
            Scr::Play => self.play(dt),
            Scr::Result => {
                let m = self.m(); self.d.cover(&format!("maps/{}", m.g("map").s()), [0., 0., w, h], 0.5, 0.45, 1.1, [1.; 4]); self.d.rect(0., 0., w, h, rgb(0x1a0f0a, 0.70)); self.d.img("fx/vignette", w / 2., h / 2., w, h, 0., [0., 0., 0., 0.7]); let pw = (w - 40.).min(620. * u); let x = (w - pw) / 2.; let fs = 23. * u; let ls = self.say.clone(); let hh: f32 = ls.iter().map(|l| self.d.height(0, fs, pw, &l.text) + 12. * u).sum(); let mut y = ((h - hh) * 0.42).max(70. * u); self.d.para(1, 18. * u, x, y - 36. * u, pw, m.g("title").s(), glow(rgb(GOLD, 1.), 1.1), true, 999);
                for (i, l) in ls.iter().enumerate() { let a = ((self.cardt - i as f32 * 0.9) * 1.5).clamp(0., 1.); y = self.d.para(0, fs, x, y, pw, &l.text, rgb(FELT, a), true, 999) + 12. * u } let bw = (w * 0.72).min(300. * u); self.button((w - bw) / 2., h - 134. * u, bw, 52. * u, if self.mi == 32 { "See what you left behind" } else { "Next mission" }, Act::Next, true); self.button((w - bw) / 2., h - 72. * u, bw, 46. * u, "Act map", Act::ToMap, false)
            }
            Scr::Map => {
                self.d.cover("maps/map_06_great_gathering", [0., 0., w, h], 0.5, 0.4, 1.05, [1.; 4]); self.d.rect(0., 0., w, h, rgb(0x20140d, 0.78)); let pw = (w - 28.).min(620. * u); let x = (w - pw) / 2.; let mut y = 74. * u - self.scroll; let ms = self.missions(); let mut last = ' ';
                for (i, m) in ms.iter().enumerate() { let a = m.g("id").s().chars().next().unwrap_or('1'); if a != last { last = a; let k = &self.st.g("ACTS").a()[a as usize - 49]; y += 14. * u; if y > -80. && y < h { self.d.text(1, 27. * u, x, y, &format!("Act {a}: {}", k.g("n").s()), glow(rgb(GOLD, 1.), 1.05)); self.d.text(2, 16. * u, x, y + 33. * u, k.g("line").s(), rgb(0xd9b98c, 1.)) } y += 62. * u }
                    let rh = 60. * u; if y > -rh && y < h { let open = i <= self.s.reached; let now = i == self.s.reached; self.d.rect(x, y, pw, rh - 6. * u, if now { rgb(BLOOD, 0.92) } else { rgb(0x35261b, if open { 0.95 } else { 0.5 }) }); let th = rh - 6. * u; if open { self.d.cover(&format!("maps/{}", m.g("map").s()), [x, y, 82. * u, th], m.g("start").i(0).f() / 100., 0.5, 1.7, [1.; 4]) } self.d.frame(x, y, pw, th, 1. * u, rgb(GOLD, if open { 0.7 } else { 0.25 })); self.d.text(1, 19. * u, x + 94. * u, y + 7. * u, m.g("title").s(), rgb(FELT, if open { 1. } else { 0.55 })); self.d.text(2, 14.5 * u, x + 94. * u, y + 30. * u, if now { "You are here" } else if open { "Lived. Tap to go back." } else { "Not yet written" }, rgb(if now { FELT } else { 0xd9b98c }, if open { 1. } else { 0.6 })); if open && y > 40. * u { self.hit([x, y, pw, th], Act::Mission(i)) } } y += rh }
                self.reach_y = y + self.scroll; self.top("Act map")
            }
            Scr::Log => {
                self.d.cover("maps/map_01_steppe_hunt", [0., 0., w, h], 0.5, 0.5, 1.05, [1.; 4]); self.d.rect(0., 0., w, h, rgb(0x20140d, 0.84)); let pw = (w - 40.).min(620. * u); let x = (w - pw) / 2.; let mut y = 84. * u - self.scroll; let log = self.s.t.log.clone(); let mut last = String::new(); if log.is_empty() { self.d.para(2, 20. * u, x, y, pw, "Nothing is written yet.", rgb(FELT, 1.), true, 999); }
                for (id, s) in log { if id != last { if let Some(m) = self.missions().iter().find(|m| m.g("id").s() == id) { y += 12. * u; self.d.text(1, 22. * u, x, y, m.g("title").s(), glow(rgb(GOLD, 1.), 1.05)); y += 31. * u } last = id } let hh = self.d.height(0, 18. * u, pw, &s); if y > -hh && y < h { self.d.para(0, 18. * u, x, y, pw, &s, rgb(FELT, 1.), false, 999); } y += hh + 6. * u } self.reach_y = y + self.scroll; self.top("Chronicle")
            }
            Scr::Set => {
                let v = cine::View { zoom: 0.2, ..Default::default() }; cine::steppe(&mut self.d, w, h, t, &v, calm); self.d.rect(0., 0., w, h, rgb(0x20140d, 0.62)); let pw = (w - 40.).min(480. * u); let x = (w - pw) / 2.; let mut y = 96. * u; let sp = ["slow", "normal", "fast", "instant"][self.s.set.speed as usize]; let (c, s) = (self.s.set.calm, self.s.set.sound); for (l, a) in [(format!("Text speed: {sp}"), Act::Speed), (format!("Reduced motion: {}", if c { "on" } else { "off" }), Act::Calm), (format!("Sound: {}", if s { "on" } else { "off" }), Act::Sound)] { self.button(x, y, pw, 54. * u, &l, a, false); y += 66. * u }
                self.d.para(2, 17. * u, x, y + 10. * u, pw, "Touch: drag anywhere to move, tap to strike or talk. Keys: WASD or arrows to move, E or Space to act, Esc to pause.", rgb(FELT, 0.95), false, 999); self.top("Settings")
            }
            Scr::Dev => {
                self.d.rect(0., 0., w, h, rgb(MENU, 1.)); let pw = (w - 30.).min(560. * u); let x = (w - pw) / 2.; let mut y = 70. * u; let v = [self.s.t.loyalty, self.s.t.fear, self.s.t.kin]; for (i, n) in ["Loyalty", "Fear", "Family trust"].iter().enumerate() { self.d.text(1, 18. * u, x, y + 10. * u, &format!("{n}: {}", v[i].unwrap_or(50)), rgb(FELT, 1.)); self.button(x + pw - 116. * u, y, 52. * u, 42. * u, "-15", Act::Val(i, -15), false); self.button(x + pw - 56. * u, y, 52. * u, 42. * u, "+15", Act::Val(i, 15), false); y += 50. * u } let mut q = self.s.t.clone(); q.loyalty = q.loyalty.or(Some(50)); q.fear = q.fear.or(Some(50)); q.kin = q.kin.or(Some(50)); let e = q.ending(); self.d.text(2, 17. * u, x, y, &format!("These values lead to: {}", self.st.g("ENDINGS").g(&e.to_string()).g("name").s()), rgb(GOLD, 1.)); y += 30. * u;
                let c = pw / 6.; for i in 1..=6 { self.button(x + (i - 1) as f32 * c, y, c - 5. * u, 42. * u, &format!("End {i}"), Act::Ending(i), i == e) } y += 54. * u; let c = pw / 6.; for i in 0..33 { self.button(x + (i % 6) as f32 * c, y + (i / 6) as f32 * 48. * u, c - 5. * u, 42. * u, self.missions()[i].g("id").s(), Act::Jump(i), false) } self.top("Tester")
            }
            Scr::EndCard => {
                let n = self.after.max(1); let e = self.st.g("ENDINGS").g(&n.to_string()); let shots = e.g("shots").a(); if let Some(s) = shots.last() { cine::shot(&mut self.d, self.st, s, w, h, t, 20., 1., calm) } self.d.rect(0., 0., w, h, rgb(0x1a0f0a, (self.cardt * 0.5).min(0.55))); let a = (self.cardt * 0.8 - 0.3).clamp(0., 1.); let ts = (w * 0.15).min(h * 0.16); self.d.centred(1, ts, w / 2., h * 0.24, "TEMUJIN", rgb(FELT, a)); self.d.centred(1, ts * 0.40, w / 2., h * 0.24 + ts * 1.12, "WOLF OF THE STEPPE", glow(rgb(GOLD, a), 1.1)); self.d.centred(2, 23. * u, w / 2., h * 0.24 + ts * 1.95, e.g("name").s(), rgb(FELT, a)); let bw = (w * 0.7).min(280. * u); self.button((w - bw) / 2., h - 134. * u, bw, 50. * u, "Read the chronicle", Act::ToLog, false); self.button((w - bw) / 2., h - 74. * u, bw, 50. * u, "Main menu", Act::ToMenu, true)
            }
        }
        if let Some((s, a)) = self.confirm.clone() { self.hits.clear(); self.d.rect(0., 0., w, h, [0., 0., 0., 0.6]); self.hit([0., 0., w, h], Act::None); let pw = (w - 40.).min(440. * u); let x = (w - pw) / 2.; let hh = self.d.height(0, 21. * u, pw - 44. * u, &s) + 116. * u; let y = (h - hh) / 2.; self.panel(x, y, pw, hh, 1.); self.d.para(0, 21. * u, x + 22. * u, y + 22. * u, pw - 44. * u, &s, rgb(FELT, 1.), true, 999); let bw = (pw - 54. * u) / 2.; self.button(x + 20. * u, y + hh - 70. * u, bw, 48. * u, "Go back", Act::CloseAsk, false); self.button(x + 34. * u + bw, y + hh - 70. * u, bw, 48. * u, "Yes", a, true) }
        if self.fade > 0. { self.d.rect(0., 0., w, h, rgb(0x140c08, self.fade.min(1.))) }
    }
    fn top(&mut self, s: &str) { let (w, u) = (self.w, self.u); self.d.rect(0., 0., w, 60. * u, rgb(0x20140d, 0.97)); self.d.rect(0., 59. * u, w, 1.4 * u, rgb(GOLD, 0.8)); self.d.centred(1, 25. * u, w / 2., 14. * u, s, rgb(FELT, 1.)); self.button(10. * u, 10. * u, 74. * u, 40. * u, "Back", Act::ToMenu, false) }

    fn play(&mut self, dt: f32) {
        let (w, h, u, t) = (self.w, self.h, self.u, self.t); let calm = self.s.set.calm; let Some(mut sc) = self.scene.take() else { return }; sc.draw(&mut self.d, w, h, if self.paused { 0. } else { dt }, &self.s.t, calm, if self.mode == Mode::Do { 0. } else { h * 0.20 });
        match self.mode {
            Mode::Do => {
                let txt = sc.label(); let fs = 19. * u; let tw = self.d.a.width(1, fs, txt).min(w - 150. * u); let lines = self.d.height(1, fs, w - 150. * u, txt); let pr = sc.progress(); let ph = lines + 16. * u + if pr.is_some() { 20. * u } else { 0. }; let bx = 10. * u; self.d.rect(bx, 10. * u, tw + 30. * u, ph, rgb(0x241a13, 0.84)); self.d.rect(bx, 10. * u, 4. * u, ph, rgb(BLOOD, 1.)); let y = self.d.para(1, fs, bx + 15. * u, 17. * u, w - 150. * u, txt, rgb(FELT, 1.), false, 999);
                if let Some((p, s)) = pr { if p >= 0. { self.d.rect(bx + 15. * u, y + 5. * u, 100. * u, 7. * u, rgb(0x0f0a07, 0.9)); self.d.rect(bx + 15. * u, y + 5. * u, 100. * u * p, 7. * u, glow(rgb(GOLD, 1.), 1.2)); self.d.text(0, 15. * u, bx + 124. * u, y - 2. * u, &s, rgb(FELT, 1.)) } else { self.d.text(0, 15. * u, bx + 15. * u, y - 2. * u, &s, rgb(FELT, 1.)) } }
                if sc.ents.iter().any(|e| e.foe) || sc.me.hp < sc.me.max { for i in 0..sc.me.max { let on = i < sc.me.hp; self.d.img("fx/heart", bx + 13. * u + i as f32 * 24. * u, 26. * u + ph, 20. * u, 20. * u, 0., if on { glow(rgb(0xd0392b, 1.), 1.2) } else { rgb(0x1a100b, 0.7) }) } }
                self.d.rect(w - 58. * u, 10. * u, 48. * u, 48. * u, rgb(0x241a13, 0.84)); self.d.frame(w - 58. * u, 10. * u, 48. * u, 48. * u, 1.2 * u, rgb(GOLD, 0.8)); self.d.img("fx/pause", w - 34. * u, 34. * u, 30. * u, 30. * u, 0., rgb(FELT, 1.)); self.hit([w - 58. * u, 10. * u, 48. * u, 48. * u], Act::Pause);
                if let Some(s) = self.stick { let k = 62. * u; self.d.img("fx/ring", s.1, s.2, k * 2.3, k * 2.3, 0., rgb(FELT, 0.55)); self.d.img("fx/disc", s.3, s.4, 54. * u, 54. * u, 0., rgb(FELT, 0.5)) }
                let foes = sc.ents.iter().any(|e| e.foe && e.dead == 0.); if let Some(s) = sc.hint.or(if foes && sc.label().len() > 0 && !matches!(sc.goal_kind(), "reach") { Some("Tap to strike") } else { None }) { let s = if s == "Talk" { "Tap to talk" } else { s }; let show = s == "Tap to talk" || self.cardt < 6.; if show { let fw = self.d.a.width(1, 18. * u, s) + 34. * u; let y = h - 74. * u; self.d.rect((w - fw) / 2., y, fw, 40. * u, rgb(BLOOD, 0.94)); self.d.frame((w - fw) / 2., y, fw, 40. * u, 1.2 * u, rgb(GOLD, 0.9)); self.d.centred(1, 18. * u, w / 2., y + 9. * u, s, rgb(FELT, 1.)) } }
                if sc.hidden() { self.d.centred(2, 18. * u, w / 2., h - 104. * u, "Hidden", rgb(FELT, 1.)) }
            }
            Mode::Say => if let Some(l) = self.say.get(self.si).cloned() {
                self.hit([0., 0., w, h], Act::Next); self.d.img("fx/fade", w / 2., h * 0.78, w, h * 0.46, 0., rgb(0x170d08, 0.75)); let pw = (w - 24.).min(720. * u); let x = (w - pw) / 2.; let fs = 22. * u; let own = self.st.g("CAST").g(&l.who); let sheet = if l.who == "Temujin" { if self.hero().starts_with("hero") { self.hero() } else { "hero_temujin_khan" } } else { own.g("sheet").s() }; let face = own.g("face").on() || l.who == "Temujin"; let ps = if face { 112. * u } else { 0. };
                let tx = x + 18. * u + if face { ps + 2. * u } else { 0. }; let tw = pw - 36. * u - if face { ps + 2. * u } else { 0. }; let th = self.d.height(0, fs, tw, &l.text) + if l.who.is_empty() { 0. } else { 28. * u }; let ph = (th + 34. * u).max(if face { ps + 14. * u } else { 0. }); let y = h - ph - 16. * u; self.panel(x, y, pw, ph, 1.);
                if face { // the mood of the light behind a face shows the hidden value
                    let c = match own.g("mood").s() { "" => rgb(DUSK, 1.), m => match self.s.t.band_of(m) { Band::High => if m == "F" { rgb(0x8f3326, 1.) } else { rgb(0xe0a45c, 1.) }, Band::Low => if m == "F" { rgb(0x9aa06a, 1.) } else { rgb(0x51637a, 1.) }, _ => rgb(0xb38a66, 1.) } }; let (cx, cy) = (x + 8. * u + ps / 2., y + ph - ps / 2. - 7. * u); self.d.rect(cx - ps / 2., cy - ps / 2., ps, ps, c); self.d.img("fx/soft", cx, cy, ps, ps, 0., [1.2, 1.05, 0.8, 0.45]); self.d.bust(sheet, cx, cy, ps, [1.; 4]); self.d.frame(cx - ps / 2., cy - ps / 2., ps, ps, 1.6 * u, rgb(GOLD, 1.)) }
                let mut yy = y + 16. * u; if !l.who.is_empty() { self.d.text(1, 19. * u, tx, yy, &l.who, glow(rgb(GOLD, 1.), 1.12)); yy += 28. * u } self.d.para(if l.who.is_empty() { 2 } else { 0 }, fs, tx, yy, tw, &l.text, rgb(FELT, 1.), false, self.shown as usize); if self.shown as usize >= l.text.chars().count() { self.d.img("fx/chevron", x + pw - 19. * u, y + ph - 19. * u + (t * 4.).sin() * 2.5, 14. * u, 14. * u, 1.571, rgb(GOLD, 1.)) }
            },
            Mode::Ask => if let Some(k) = self.ask {
                self.d.rect(0., 0., w, h, rgb(0x170d08, 0.5)); self.d.img("fx/fade", w / 2., h * 0.7, w, h * 0.62, 0., rgb(0x170d08, 0.8)); let os = k.g("o").a(); let pw = (w - 28.).min(600. * u); let x = (w - pw) / 2.; let q = pick(&self.s.t, k.g("ask").s()); let (qs, cs) = (23. * u, 19. * u); let qh = self.d.height(0, qs, pw, &q); let hs: Vec<f32> = os.iter().map(|o| self.d.height(1, cs, pw - 44. * u, o.g("t").s()) + 30. * u).collect(); let tot = qh + 20. * u + hs.iter().sum::<f32>() + 12. * u * os.len() as f32; let mut y = (h - tot - 24. * u).max(12.);
                self.d.para(0, qs, x + 1.5, y + 1.5, pw, &q, rgb(0x120904, 0.9), true, 999); y = self.d.para(0, qs, x, y, pw, &q, rgb(FELT, 1.), true, 999) + 20. * u; for (i, o) in os.iter().enumerate() { let on = i == self.focus; let e = (1. - ((self.cardt - i as f32 * 0.07) * 5.).clamp(0., 1.)) * if calm { 0. } else { 22. }; let yy = y + e; self.panel(x, yy, pw, hs[i], 1.); self.d.rect(x, yy, 6. * u, hs[i], rgb(BLOOD, 1.)); if on { self.d.frame(x - 1.5 * u, yy - 1.5 * u, pw + 3. * u, hs[i] + 3. * u, 2.2 * u, glow(rgb(GOLD, 1.), 1.3)) } self.d.para(1, cs, x + 24. * u, yy + 14. * u, pw - 44. * u, o.g("t").s(), rgb(FELT, 1.), false, 999); self.hit([x, yy, pw, hs[i]], Act::Choose(i)); y += hs[i] + 12. * u }
            }
        }
        if self.toast.1 > 0. { let s = self.toast.0.clone(); let fs = 21. * u; let a = self.toast.1.min(1.); let tw = self.d.a.width(1, fs, &s).min(w - 60.) + 34. * u; let hh = self.d.height(1, fs, tw - 30. * u, &s); self.d.rect((w - tw) / 2., h * 0.17, tw, hh + 18. * u, rgb(0x241a13, 0.92 * a)); self.d.para(1, fs, (w - tw) / 2. + 15. * u, h * 0.17 + 9. * u, tw - 30. * u, &s, rgb(FELT, a), true, 999); }
        if self.paused { self.hits.clear(); self.d.rect(0., 0., w, h, [0.06, 0.03, 0.02, 0.68]); self.hit([0., 0., w, h], Act::None); let bw = (w * 0.74).min(320. * u); let x = (w - bw) / 2.; let mut y = h * 0.26; self.d.centred(1, 34. * u, w / 2., y - 58. * u, "Paused", rgb(FELT, 1.)); let mut v = vec![("Go on", Act::Resume)]; if self.mode == Mode::Do { v.push((if sc.fails() > 1 { "Let the story carry on" } else { "Skip this part" }, Act::SkipScene)) } v.push(("Sound on or off", Act::Sound)); v.push(("Leave for the menu", Act::ToMenu)); for (i, (s, a)) in v.into_iter().enumerate() { self.button(x, y, bw, 52. * u, s, a, i == 0); y += 64. * u } }
        self.scene = Some(sc)
    }
    pub fn mode_name(&self) -> &'static str { match self.mode { Mode::Say => "say", Mode::Ask => "ask", Mode::Do => "do" } }
}
fn inside(r: &[f32; 4], x: f32, y: f32) -> bool { x >= r[0] && y >= r[1] && x <= r[0] + r[2] && y <= r[1] + r[3] }
