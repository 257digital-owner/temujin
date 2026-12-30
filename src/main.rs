//! The Bevy shell: window, input, sprites, text, bloom, sound and the save file.
//! Everything else (story, rules, screens, drawing) is in `core`, which has no dependencies and is fully tested.
use bevy::asset::{AssetMetaCheck, LoadState};
use bevy::audio::Volume;
use bevy::core_pipeline::tonemapping::Tonemapping;
#[cfg(not(target_arch = "wasm32"))] use bevy::core_pipeline::{bloom::Bloom, tonemapping::DebandDither};
use bevy::input::{mouse::{MouseScrollUnit, MouseWheel}, touch::{TouchInput, TouchPhase}};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;
use steppe_core::{draw::Cmd, Game, Input, Key, Phase, Touch};

struct Core(Game);
#[derive(Resource)] struct Lib { images: Vec<Handle<Image>>, fonts: Vec<Handle<Font>>, sounds: Vec<(String, Handle<AudioSource>)>, ready: bool }
#[derive(Resource, Default)] struct Pool { sprites: Vec<Entity>, texts: Vec<Entity> }
#[derive(Component)] struct Pic;
#[derive(Component)] struct Word;
#[derive(Component)] struct Ambient(&'static str);

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.078, 0.047, 0.031)))
        .add_plugins(DefaultPlugins
            .set(WindowPlugin { primary_window: Some(Window { title: "Temujin: Wolf of the Steppe".into(), canvas: Some("#game".into()), fit_canvas_to_parent: true, prevent_default_event_handling: true, ..default() }), ..default() })
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }))
        .insert_non_send_resource(Core(Game::new(load_save().as_deref())))
        .init_resource::<Pool>()
        .add_systems(Startup, setup)
        .add_systems(Update, (tick, paint, sound).chain())
        .run();
}

fn setup(mut commands: Commands, server: Res<AssetServer>, core: NonSend<Core>) {
    // Desktop: HDR and bloom, so any colour above 1.0 in the draw list glows. No tone curve: the paintings keep their own colours.
    #[cfg(not(target_arch = "wasm32"))]
    commands.spawn((Camera2d, Camera { hdr: true, ..default() }, Tonemapping::None, DebandDither::Enabled, Bloom { intensity: 0.16, ..Bloom::NATURAL }));
    // Web: Bevy's bloom is not compatible with WebGL2. The halos in the draw list carry the light there.
    #[cfg(target_arch = "wasm32")]
    commands.spawn((Camera2d, Tonemapping::None));
    let a = &core.0.d.a;
    commands.insert_resource(Lib {
        images: a.images.iter().map(|i| server.load(i.path.clone())).collect(),
        fonts: a.fonts.iter().map(|f| server.load(f.path.clone())).collect(),
        sounds: a.sounds.iter().map(|s| (s.clone(), server.load(format!("audio/{s}.wav")))).collect(),
        ready: false,
    });
}

#[allow(clippy::too_many_arguments)]
fn tick(mut core: NonSendMut<Core>, mut lib: ResMut<Lib>, server: Res<AssetServer>, time: Res<Time>, window: Query<&Window, With<PrimaryWindow>>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, mut wheel: EventReader<MouseWheel>, mut touch: EventReader<TouchInput>) {
    let Ok(win) = window.single() else { return };
    if !lib.ready {
        lib.ready = lib.images.iter().all(|h| matches!(server.load_state(h), LoadState::Loaded | LoadState::Failed(_)));
        touch.clear(); wheel.clear();
        return;
    }
    let held = |a: KeyCode, b: KeyCode| (keys.pressed(a) || keys.pressed(b)) as i32 as f32;
    let mut i = Input { dt: time.delta_secs(), w: win.width(), h: win.height(), ..default() };
    i.mx = held(KeyCode::KeyD, KeyCode::ArrowRight) - held(KeyCode::KeyA, KeyCode::ArrowLeft);
    i.my = held(KeyCode::KeyS, KeyCode::ArrowDown) - held(KeyCode::KeyW, KeyCode::ArrowUp);
    i.act = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Space);
    for (codes, k) in [
        (&[KeyCode::Enter, KeyCode::Space, KeyCode::KeyE][..], Key::Go), (&[KeyCode::Escape][..], Key::Back), (&[KeyCode::KeyD][..], Key::Dev),
        (&[KeyCode::ArrowUp, KeyCode::KeyW][..], Key::Up), (&[KeyCode::ArrowDown, KeyCode::KeyS][..], Key::Down),
        (&[KeyCode::Digit1][..], Key::Num(1)), (&[KeyCode::Digit2][..], Key::Num(2)), (&[KeyCode::Digit3][..], Key::Num(3)),
    ] { if codes.iter().any(|c| keys.just_pressed(*c)) { i.keys.push(k) } }
    for e in wheel.read() { i.scroll -= e.y * if e.unit == MouseScrollUnit::Line { 48.0 } else { 1.0 } }
    for e in touch.read() {
        let phase = match e.phase { TouchPhase::Started => Phase::Down, TouchPhase::Moved => Phase::Move, _ => Phase::Up };
        i.touches.push(Touch { id: e.id + 1, x: e.position.x, y: e.position.y, phase });
    }
    if let Some(p) = win.cursor_position() {
        let b = MouseButton::Left;
        for (on, phase) in [(mouse.just_pressed(b), Phase::Down), (mouse.pressed(b) && !mouse.just_pressed(b), Phase::Move), (mouse.just_released(b), Phase::Up)] {
            if on { i.touches.push(Touch { id: 0, x: p.x, y: p.y, phase }) }
        }
    }
    core.0.frame(&i);
    if let Some(s) = core.0.save.take() { store_save(&s) }
}

/// The core mixes colours the way a painter's screen does; the GPU blends in linear light.
/// Dark washes need more cover there to look the same.
fn colour(c: [f32; 4]) -> Color {
    let lum = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11).clamp(0.0, 1.0);
    let a = c[3].clamp(0.0, 1.0);
    Color::srgba(c[0], c[1], c[2], 1.0 - (1.0 - a).powf(1.0 + 1.2 * (1.0 - lum)))
}

fn paint(mut commands: Commands, core: NonSend<Core>, lib: Res<Lib>, mut pool: ResMut<Pool>, mut pics: Query<(&mut Sprite, &mut Transform, &mut Visibility), (With<Pic>, Without<Word>)>, mut words: Query<(&mut Text2d, &mut TextFont, &mut TextColor, &mut Transform, &mut Visibility), (With<Word>, Without<Pic>)>) {
    if !lib.ready { return }
    let g = &core.0; let (hw, hh) = (g.w / 2.0, g.h / 2.0); let (mut np, mut nw) = (0, 0);
    for (n, c) in g.d.cmds.iter().enumerate() {
        let z = n as f32 * 0.01;
        match c {
            Cmd::Img { id, src, x, y, w, h, rot, flip, col } => {
                if *w <= 0.0 || *h <= 0.0 { continue }
                let sprite = Sprite { image: lib.images[*id].clone(), color: colour(*col), flip_x: *flip, custom_size: Some(Vec2::new(*w, *h)), rect: Some(Rect::new(src[0], src[1], src[0] + src[2], src[1] + src[3])), ..default() };
                let at = Transform::from_xyz(x - hw, hh - y, z).with_rotation(Quat::from_rotation_z(-rot));
                let slot = pool.sprites.get(np).copied();
                match slot.and_then(|e| pics.get_mut(e).ok()) {
                    Some((mut s, mut t, mut v)) => { *s = sprite; *t = at; *v = Visibility::Visible }
                    None => if np >= pool.sprites.len() { let e = commands.spawn((Pic, sprite, at)).id(); pool.sprites.push(e) },
                }
                np += 1;
            }
            Cmd::Txt { font, size, x, y, col, s } => {
                let at = Transform::from_xyz(x - hw, hh - y, z); let color = TextColor(colour(*col));
                let slot = pool.texts.get(nw).copied();
                match slot.and_then(|e| words.get_mut(e).ok()) {
                    Some((mut t, mut f, mut k, mut p, mut v)) => { // touch only what changed, so text is not laid out again every frame
                        if t.0 != *s { t.0 = s.clone() }
                        if f.font != lib.fonts[*font] || f.font_size != *size { f.font = lib.fonts[*font].clone(); f.font_size = *size }
                        if k.0 != color.0 { *k = color }
                        *p = at; *v = Visibility::Visible
                    }
                    None => if nw >= pool.texts.len() { let e = commands.spawn((Word, Text2d::new(s.clone()), TextFont { font: lib.fonts[*font].clone(), font_size: *size, ..default() }, color, Anchor::TopLeft, at)).id(); pool.texts.push(e) },
                }
                nw += 1;
            }
        }
    }
    for e in pool.sprites.iter().skip(np) { if let Ok((_, _, mut v)) = pics.get_mut(*e) { if *v != Visibility::Hidden { *v = Visibility::Hidden } } }
    for e in pool.texts.iter().skip(nw) { if let Ok((_, _, _, _, mut v)) = words.get_mut(*e) { if *v != Visibility::Hidden { *v = Visibility::Hidden } } }
}

fn sound(mut commands: Commands, mut core: NonSendMut<Core>, lib: Res<Lib>, playing: Query<(Entity, &Ambient)>) {
    let find = |n: &str| lib.sounds.iter().find(|(k, _)| k == n).map(|(_, h)| h.clone());
    let mut heard: Vec<&'static str> = vec![];
    for s in core.0.sounds.drain(..) {
        if heard.contains(&s) { continue } heard.push(s);
        if let Some(h) = find(s) { commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8)))); }
    }
    let want = core.0.ambient; let mut have = false;
    for (e, a) in &playing { if a.0 == want { have = true } else { commands.entity(e).despawn() } }
    if !have && !want.is_empty() { if let Some(h) = find(want) { commands.spawn((Ambient(want), AudioPlayer::new(h), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.45)))); } }
}

#[cfg(target_arch = "wasm32")] fn storage() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
#[cfg(target_arch = "wasm32")] fn load_save() -> Option<String> { storage()?.get_item("temujin-save").ok()? }
#[cfg(target_arch = "wasm32")] fn store_save(s: &str) { if let Some(k) = storage() { let _ = k.set_item("temujin-save", s); } }
#[cfg(not(target_arch = "wasm32"))] fn load_save() -> Option<String> { std::fs::read_to_string("temujin-save.json").ok() }
#[cfg(not(target_arch = "wasm32"))] fn store_save(s: &str) { if let Err(e) = std::fs::write("temujin-save.json", s) { warn!("could not save: {e}") } }
