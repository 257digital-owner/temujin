//! Hidden values, flags, bands, ending check, chronicle, save and load.
use crate::json::J;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Band { None, Low, Middle, High }
pub fn band(v: Option<i32>) -> Band { match v { None => Band::None, Some(n) if n >= 65 => Band::High, Some(n) if n >= 35 => Band::Middle, _ => Band::Low } }

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Tale { pub loyalty: Option<i32>, pub fear: Option<i32>, pub kin: Option<i32>, pub flags: Vec<String>, pub log: Vec<(String, String)> }
#[derive(Clone, Debug, PartialEq)]
pub struct Settings { pub speed: u8, pub calm: bool, pub sound: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct State { pub t: Tale, pub reached: usize, pub snaps: Vec<Tale>, pub ended: usize, pub begun: bool, pub set: Settings }

impl Tale {
    pub fn apply(&mut self, d: &str) {
        for w in d.split_whitespace() {
            let (k, n) = w.split_at(1); let Ok(n) = n.parse::<i32>() else { continue };
            let v = match k { "L" => &mut self.loyalty, "F" => &mut self.fear, "K" => &mut self.kin, _ => continue };
            if let Some(x) = v { *x = (*x + n).clamp(0, 100) }
        }
    }
    pub fn flag(&mut self, f: &str) { for x in f.split_whitespace() { if !self.has(x) { self.flags.push(x.into()) } } }
    pub fn has(&self, f: &str) -> bool { self.flags.iter().any(|x| x == f) }
    pub fn band_of(&self, k: &str) -> Band { band(match k { "L" => self.loyalty, "F" => self.fear, _ => self.kin }) }
    /// "L.high !kindness" - all must hold. "a | b" - either side.
    pub fn ok(&self, c: &str) -> bool {
        c.trim().is_empty() || c.split('|').any(|p| p.split_whitespace().all(|t| {
            let (no, t) = match t.strip_prefix('!') { Some(r) => (true, r), None => (false, t) };
            let yes = match t.split_once('.') { Some((k, b)) if k.len() == 1 => self.band_of(k) == match b { "high" => Band::High, "middle" => Band::Middle, _ => Band::Low }, _ => self.has(t) };
            yes != no
        }))
    }
    /// First match wins. The order is fixed by the script.
    pub fn ending(&self) -> usize {
        use Band::*; let (l, f, k) = (band(self.loyalty), band(self.fear), band(self.kin));
        if l == High && k == High { 1 } else if f == High && k == Low { 2 } else if l == High && k == Low { 3 }
        else if l == Low && k == Low && f != High { 4 } else if f == High && k == High { 5 } else { 6 }
    }
    fn js(&self) -> J {
        let n = |v: Option<i32>| v.map_or(J::Null, |x| J::Num(x as f64));
        J::Obj(vec![("L".into(), n(self.loyalty)), ("F".into(), n(self.fear)), ("K".into(), n(self.kin)), ("flags".into(), J::Arr(self.flags.iter().map(|s| J::str(s)).collect())),
            ("log".into(), J::Arr(self.log.iter().map(|(a, b)| J::Arr(vec![J::str(a), J::str(b)])).collect()))])
    }
    fn from(j: &J) -> Tale {
        let n = |k: &str| if let J::Num(x) = j.g(k) { Some((*x as i32).clamp(0, 100)) } else { None };
        Tale { loyalty: n("L"), fear: n("F"), kin: n("K"), flags: j.g("flags").a().iter().map(|x| x.s().into()).collect(), log: j.g("log").a().iter().map(|x| (x.i(0).s().into(), x.i(1).s().into())).collect() }
    }
}
impl Default for State { fn default() -> Self { State { t: Tale::default(), reached: 0, snaps: vec![], ended: 0, begun: false, set: Settings { speed: 1, calm: false, sound: true } } } }
impl State {
    pub fn reset(&mut self) { let set = self.set.clone(); *self = State { set, ..Default::default() } }
    /// Entering a mission stores (or restores) a snapshot, so replaying one rewinds the story and never counts a choice twice.
    pub fn begin(&mut self, i: usize, id: &str) {
        self.begun = true; self.ended = 0;
        if i < self.snaps.len() { self.t = self.snaps[i].clone(); self.snaps.truncate(i + 1) } else { while self.snaps.len() <= i { self.snaps.push(self.t.clone()) } }
        match id { "2-1" => self.t.loyalty = Some(50), "3-1" => self.t.fear = Some(0), "3-9" => self.t.kin = Some(50), _ => {} }
        self.reached = i;
    }
    pub fn finish(&mut self, i: usize) { self.reached = i + 1; while self.snaps.len() <= i + 1 { self.snaps.push(self.t.clone()) } }
    pub fn save(&self) -> String {
        J::Obj(vec![("v".into(), J::Num(1.0)), ("tale".into(), self.t.js()), ("reached".into(), J::Num(self.reached as f64)), ("snaps".into(), J::Arr(self.snaps.iter().map(|t| t.js()).collect())), ("ended".into(), J::Num(self.ended as f64)), ("begun".into(), J::Bool(self.begun)),
            ("speed".into(), J::Num(self.set.speed as f64)), ("calm".into(), J::Bool(self.set.calm)), ("sound".into(), J::Bool(self.set.sound))]).write()
    }
    pub fn load(s: &str) -> Option<State> {
        let j = J::parse(s).ok()?; if j.g("v").f() != 1.0 { return None }
        Some(State { t: Tale::from(j.g("tale")), reached: (j.g("reached").f() as usize).min(33), snaps: j.g("snaps").a().iter().map(Tale::from).collect(), ended: j.g("ended").f() as usize, begun: j.g("begun").on(), set: Settings { speed: (j.g("speed").f() as u8).min(3), calm: j.g("calm").on(), sound: j.g("sound").on() } })
    }
}
