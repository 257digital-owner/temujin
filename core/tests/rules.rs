use steppe_core::{json::J, state::*, *};
fn t(l: i32, f: i32, k: i32) -> Tale { Tale { loyalty: Some(l), fear: Some(f), kin: Some(k), ..Default::default() } }
#[test] fn endings_follow_the_script_order() {
    for (l, f, k, e) in [(65, 0, 65, 1), (100, 100, 100, 1), (100, 65, 34, 2), (0, 65, 0, 2), (65, 64, 34, 3), (34, 64, 34, 4), (64, 65, 65, 5), (50, 50, 50, 6), (34, 0, 35, 6), (64, 64, 100, 6)] { assert_eq!(t(l, f, k).ending(), e, "{l} {f} {k}") }
}
#[test] fn bands_and_clamps() { assert_eq!([34, 35, 64, 65].map(|n| band(Some(n))), [Band::Low, Band::Middle, Band::Middle, Band::High]); let mut x = t(95, 3, 50); x.apply("L+15 F-10 K-15"); assert_eq!((x.loyalty, x.fear, x.kin), (Some(100), Some(0), Some(35))); let mut y = Tale::default(); y.apply("L+10 F+10"); assert_eq!(y.loyalty, None) }
#[test] fn mission_counts_and_start_values() {
    let g = Game::new(None); let m = g.missions(); assert_eq!([1, 2, 3, 4].map(|a| m.iter().filter(|x| x.g("id").s().starts_with(&a.to_string())).count()), [7, 8, 9, 9]);
    let mut s = State::default(); for (i, x) in m.iter().enumerate() { s.begin(i, x.g("id").s()); let v = (s.t.loyalty, s.t.fear, s.t.kin); let id = x.g("id").s(); assert_eq!(v, (if i >= 7 { Some(50) } else { None }, if i >= 15 { Some(0) } else { None }, if i >= 23 { Some(50) } else { None }), "{id}"); s.finish(i) }
}
#[test] fn replaying_a_mission_never_counts_twice() { let mut s = State::default(); for i in 0..8 { s.begin(i, if i == 7 { "2-1" } else { "1-1" }); s.finish(i) } s.begin(7, "2-1"); s.t.apply("L+10"); s.finish(7); s.begin(7, "2-1"); assert_eq!(s.t.loyalty, Some(50)) }
#[test] fn save_survives_a_reload() { let mut s = State::default(); s.begin(0, "1-1"); s.t.flag("kindness ally"); s.t.log.push(("1-1".into(), "You said \"yes\" \u{2014} once.".into())); s.finish(0); assert_eq!(State::load(&s.save()).unwrap(), s); assert!(State::load("{broken").is_none()) }
#[test] fn no_numbers_reach_the_player_in_the_chronicle() { fn walk(j: &J) { for o in j.g("o").a() { assert!(!o.g("j").s().is_empty()); assert!(!o.g("j").s().chars().any(|c| c.is_ascii_digit())); assert!(!o.g("r").a().is_empty()); for s in o.g("s").a() { walk(s) } } } for m in Game::new(None).missions() { for s in m.g("steps").a() { walk(s) } } }
#[test] fn every_picture_the_story_names_exists() { let g = Game::new(None); for m in g.missions() { assert!(g.d.a.id(&format!("maps/{}", m.g("map").s())).is_some(), "{}", m.g("id").s()) } for (n, c) in g.st.g("CAST").o() { let s = c.g("sheet").s(); assert!(s == "hero" || g.d.a.id(&format!("sprites/{s}")).is_some(), "{n}") } }

#[test] fn nobody_walks_on_water_or_through_a_tent() {
    use steppe_core::scene::{Ctl, Scene};
    let st: &'static J = Box::leak(Box::new(J::parse(STORY).unwrap()));
    let tale = Tale::default();
    for m in Game::new(None).missions() {
        for a in 0..24 {
            let mut s = Scene::new(st, m, &tale, "hero_temujin_boy");
            let t = a as f32 * std::f32::consts::TAU / 24.;
            for _ in 0..600 {
                s.update(1. / 30., Ctl { mx: t.cos(), my: t.sin(), act: false }, st, &tale);
                let me = (s.me.x, s.me.y);
                assert!(!s.wet(me) && !s.hard(me, 6.), "{} heading {a}: stood on blocked ground at {me:?}", m.g("id").s());
            }
        }
    }
}
