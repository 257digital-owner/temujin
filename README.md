# Temujin: Wolf of the Steppe
Rust and Bevy 0.16. Four acts, 33 missions, 86 choices, six endings.

- **Run it:** `cargo run --release` (Linux also needs `libasound2-dev libudev-dev`).
- **Web link:** push to GitHub on `main`. `.github/workflows/build.yml` tests, builds and publishes it to GitHub Pages, and makes a Windows build.
- **Controls:** drag to move, tap to strike or talk. Keys: WASD or arrows, E or Space, Esc, 1-3 for choices.
- **Tester panel:** press D on the main menu, or tap the title seven times.

## Status
`core` is compiled and tested. The Bevy shell (`src/main.rs`) was written against the Bevy 0.16.1 source but had **not been compiled** when this was handed over; the first cloud build is its first compile.

## Where things are
| Path | What |
|---|---|
| `core/story.json` | All story: missions, choices, deltas, flags, endings, map walls and hills |
| `core/src` | Rules, scenes, screens and drawing. No dependencies |
| `src/main.rs` | The Bevy shell: window, input, sprites, bloom, sound, saves |
| `assets/maps`, `assets/sprites` | The finished paintings, at native resolution |

`story.json`: a line is `"Name: words"`; no name means the narrator. `[L.high]` plays only if the condition holds (L Loyalty, F Fear, K Family Trust; high, middle, low; `!` = not; or a flag name). Positions are percentages of the map. `d` holds deltas, `f` flags, `r` the reaction, `j` the chronicle line.

## Adding art (never resized or recompressed)
    python3 tools/art.py sheet  in.jpg npc_friends        # 4x2 green-screen sheet
    python3 tools/art.py map    in.png map_09_otrar       # copied byte for byte
    python3 tools/art.py height in.png map_09_otrar       # optional: white = high ground
A new map also needs an entry under `MAPS` in `story.json` (walls, water, hills), and the mission pointed at it.

## Animation
There are no drawn animation frames. `tools/rig.py` cuts the horse painting into jointed pieces and `core/src/anim.rs` moves them: gallop, rider, wolves, and poses for people (idle, walk, strike, hit, fall). Rerun `tools/rig.py` and `tools/art.py` if the horse art changes; the joint positions are written for that 251x235 picture.

## Readings of the script
- Family Trust starts at Act 3 Mission 9, so the earlier choice about Jamukha's betrayers is remembered as a flag and returns as a line at that feast.
- Jamukha has a third option, to spare him, from the character guide (1.11).
- The promise to Toghrul (Act 2 M3) is called in during M6; breaking it costs the listed Loyalty.
- After the khan's death the player controls Subutai (Act 4 M7-8), then Ogedei (M9).
- "Pride or Milk": giving the horse away sets Pride, keeping it sets Milk.
- Where the script gives only a direction, the opposite of a kind act costs as much as the act gives.
- High Loyalty adds a soldier to your fights in later acts; high Fear weakens enemies.
- Bloom runs on desktop only. Bevy's bloom is not compatible with WebGL2.
- Maps 09-16 have no finished art yet, so those missions use maps 01-08.
