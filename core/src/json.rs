//! A small JSON reader and writer, so the core needs no other crates.
#[derive(Debug, Clone, PartialEq)]
pub enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
pub static NULL: J = J::Null;

impl J {
    pub fn g(&self, k: &str) -> &J { if let J::Obj(v) = self { for (a, b) in v { if a == k { return b; } } } &NULL }
    pub fn has(&self, k: &str) -> bool { *self.g(k) != J::Null }
    pub fn i(&self, n: usize) -> &J { if let J::Arr(v) = self { v.get(n).unwrap_or(&NULL) } else { &NULL } }
    pub fn s(&self) -> &str { if let J::Str(s) = self { s } else { "" } }
    pub fn f(&self) -> f32 { if let J::Num(n) = self { *n as f32 } else { 0.0 } }
    pub fn f_or(&self, d: f32) -> f32 { if let J::Num(n) = self { *n as f32 } else { d } }
    pub fn on(&self) -> bool { match self { J::Bool(b) => *b, J::Num(n) => *n != 0.0, J::Str(s) => !s.is_empty(), J::Null => false, _ => true } }
    pub fn a(&self) -> &[J] { if let J::Arr(v) = self { v } else { &[] } }
    pub fn o(&self) -> &[(String, J)] { if let J::Obj(v) = self { v } else { &[] } }
    pub fn str(s: &str) -> J { J::Str(s.into()) }
    pub fn num(n: f32) -> J { J::Num(n as f64) }

    pub fn write(&self) -> String { let mut o = String::new(); self.w(&mut o); o }
    fn w(&self, o: &mut String) {
        match self {
            J::Null => o.push_str("null"), J::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            J::Num(n) => o.push_str(&n.to_string()), J::Str(s) => esc(s, o),
            J::Arr(v) => { o.push('['); for (i, x) in v.iter().enumerate() { if i > 0 { o.push(',') } x.w(o) } o.push(']') }
            J::Obj(v) => { o.push('{'); for (i, (k, x)) in v.iter().enumerate() { if i > 0 { o.push(',') } esc(k, o); o.push(':'); x.w(o) } o.push('}') }
        }
    }
    pub fn parse(t: &str) -> Result<J, String> {
        let c: Vec<char> = t.chars().collect(); let mut p = P { c, i: 0 }; let v = p.val()?; p.ws();
        if p.i == p.c.len() { Ok(v) } else { Err(format!("extra text at {}", p.i)) }
    }
}
fn esc(s: &str, o: &mut String) { o.push('"'); for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } } o.push('"') }
struct P { c: Vec<char>, i: usize }
impl P {
    fn ws(&mut self) { while self.i < self.c.len() && self.c[self.i].is_whitespace() { self.i += 1 } }
    fn peek(&self) -> char { *self.c.get(self.i).unwrap_or(&'\0') }
    fn err<T>(&self, m: &str) -> Result<T, String> { Err(format!("{m} at {}", self.i)) }
    fn val(&mut self) -> Result<J, String> {
        self.ws();
        match self.peek() {
            '{' => { self.i += 1; let mut v = vec![]; loop { self.ws(); if self.peek() == '}' { self.i += 1; return Ok(J::Obj(v)) } if !v.is_empty() { if self.peek() != ',' { return self.err("expected ,") } self.i += 1; self.ws() } let k = self.string()?; self.ws(); if self.peek() != ':' { return self.err("expected :") } self.i += 1; v.push((k, self.val()?)) } }
            '[' => { self.i += 1; let mut v = vec![]; loop { self.ws(); if self.peek() == ']' { self.i += 1; return Ok(J::Arr(v)) } if !v.is_empty() { if self.peek() != ',' { return self.err("expected ,") } self.i += 1 } v.push(self.val()?) } }
            '"' => Ok(J::Str(self.string()?)),
            't' => { self.i += 4; Ok(J::Bool(true)) } 'f' => { self.i += 5; Ok(J::Bool(false)) } 'n' => { self.i += 4; Ok(J::Null) }
            _ => { let a = self.i; while matches!(self.peek(), '0'..='9' | '-' | '+' | '.' | 'e' | 'E') { self.i += 1 } let s: String = self.c[a..self.i].iter().collect(); s.parse().map(J::Num).or_else(|_| self.err("bad value")) }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if self.peek() != '"' { return self.err("expected string") } self.i += 1; let mut o = String::new();
        loop { let c = self.peek(); if self.i >= self.c.len() { return self.err("open string") } self.i += 1; match c { '"' => return Ok(o), '\\' => { let e = self.peek(); self.i += 1; match e { 'n' => o.push('\n'), 't' => o.push('\t'), 'u' => { let h: String = self.c.get(self.i..self.i + 4).unwrap_or(&[]).iter().collect(); self.i += 4; o.push(u32::from_str_radix(&h, 16).ok().and_then(char::from_u32).unwrap_or('?')) } x => o.push(x) } } c => o.push(c) } }
    }
}
