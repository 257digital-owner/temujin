// Paints the effects and small props. Maps and characters are never made here: those are the finished paintings.
// Run: node tools/bake.mjs   (needs playwright).
import { chromium } from 'playwright';
import fs from 'fs';
const R = new URL('..', import.meta.url).pathname + 'assets/';
const b = await chromium.launch(); const p = await b.newPage();
const out = await p.evaluate(() => {
  const res = {};
  let seed = 7; const rnd = (a = 1, b) => { seed = (seed * 16807) % 2147483647; const r = seed / 2147483647; return b === undefined ? r * a : a + r * (b - a); };
  const cv = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const g = c.getContext('2d'); g.lineJoin = g.lineCap = 'round'; return [c, g]; };
  const save = (n, c, jpg) => res[n] = c.toDataURL(jpg ? 'image/jpeg' : 'image/png', .9);
  const INK = '#2b1d14';
  const P = (g, pts, fill, lw = 3, close = 1) => { g.beginPath(); pts.forEach((q, i) => i ? (q.length > 2 ? g.quadraticCurveTo(...q) : g.lineTo(...q)) : g.moveTo(...q)); if (close) g.closePath(); if (fill) { g.fillStyle = fill; g.fill(); } if (lw) { g.lineWidth = lw; g.strokeStyle = INK; g.stroke(); } };
  const E = (g, x, y, rx, ry, fill, lw = 3) => { g.beginPath(); g.ellipse(x, y, rx, ry, 0, 0, 7); g.fillStyle = fill; g.fill(); if (lw) { g.lineWidth = lw; g.strokeStyle = INK; g.stroke(); } };
  const lin = (g, y0, y1, a, b) => { const l = g.createLinearGradient(0, y0, 0, y1); l.addColorStop(0, a); l.addColorStop(1, b); return l; };

  // ---------- effects ----------
  let c, g;
  [c, g] = cv(8, 8); g.fillStyle = '#fff'; g.fillRect(0, 0, 8, 8); save('fx/white.png', c);
  const rad = (n, s, stops) => { [c, g] = cv(s, s); const q = g.createRadialGradient(s / 2, s / 2, 0, s / 2, s / 2, s / 2); stops.forEach(x => q.addColorStop(x[0], `rgba(255,255,255,${x[1]})`)); g.fillStyle = q; g.fillRect(0, 0, s, s); save(n, c); };
  rad('fx/soft.png', 256, [[0, 1], [.25, .62], [.5, .28], [.75, .08], [1, 0]]);
  rad('fx/disc.png', 128, [[0, 1], [.94, 1], [1, 0]]);
  rad('fx/hole.png', 512, [[0, 0], [.35, 0], [.62, .55], [.86, 1], [1, 1]]);
  rad('fx/ring.png', 256, [[0, 0], [.78, 0], [.84, .9], [.9, .9], [.96, 0], [1, 0]]);
  [c, g] = cv(256, 256); { const q = g.createRadialGradient(0, 128, 0, 0, 128, 250); q.addColorStop(0, 'rgba(255,255,255,.95)'); q.addColorStop(.7, 'rgba(255,255,255,.45)'); q.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = q; g.beginPath(); g.moveTo(0, 128); g.arc(0, 128, 250, -.52, .52); g.fill(); save('fx/cone.png', c); }
  [c, g] = cv(128, 128); g.strokeStyle = '#fff'; for (let i = 0; i < 14; i++) { g.lineWidth = 14 - i; g.globalAlpha = .12 + i * .06; g.beginPath(); g.arc(50, 64, 34 + i * 1.6, -1.1 + i * .02, 1.1 - i * .03); g.stroke(); } save('fx/slash.png', c);
  [c, g] = cv(96, 24); P(g, [[4, 12], [74, 12]], 0, 5, 0); g.strokeStyle = '#9a7048'; g.lineWidth = 3; g.beginPath(); g.moveTo(4, 12); g.lineTo(74, 12); g.stroke(); P(g, [[72, 5], [92, 12], [72, 19]], '#cfd6dc', 2); P(g, [[2, 4], [16, 12], [2, 20], [9, 12]], '#efe6d2', 2); save('fx/arrow.png', c);
  [c, g] = cv(512, 256); for (let i = 0; i < 60; i++) { const x = rnd(90, 420), y = 128 + rnd(-50, 50), r = rnd(30, 85); const q = g.createRadialGradient(x, y, 0, x, y, r); q.addColorStop(0, 'rgba(255,255,255,.16)'); q.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = q; g.fillRect(x - r, y - r, 2 * r, 2 * r); } save('fx/cloud.png', c);
  // sky clouds with lit tops
  for (let k = 0; k < 2; k++) { [c, g] = cv(512, 192); for (let i = 0; i < 70; i++) { const x = rnd(70, 440), y = 118 - Math.abs(Math.sin(x / 70 + k * 2)) * rnd(10, 60) + rnd(-6, 22), r = rnd(18, 52); const q = g.createRadialGradient(x, y - r * .3, 0, x, y, r); const t = y > 110 ? '232,205,190' : '255,248,236'; q.addColorStop(0, `rgba(${t},.55)`); q.addColorStop(1, `rgba(${t},0)`); g.fillStyle = q; g.fillRect(x - r, y - r, 2 * r, 2 * r); } save(`fx/sky${k}.png`, c); }
  [c, g] = cv(64, 1024); { const q = lin(g, 0, 1024, 'rgba(255,236,190,.9)', 'rgba(255,236,190,0)'); g.fillStyle = q; g.fillRect(0, 0, 64, 1024); const h = g.createLinearGradient(0, 0, 64, 0); h.addColorStop(0, 'rgba(0,0,0,1)'); h.addColorStop(.5, 'rgba(0,0,0,0)'); h.addColorStop(1, 'rgba(0,0,0,1)'); g.globalCompositeOperation = 'destination-out'; g.fillStyle = h; g.fillRect(0, 0, 64, 1024); save('fx/shaft.png', c); }
  [c, g] = cv(512, 512); { const q = g.createRadialGradient(256, 256, 170, 256, 256, 362); q.addColorStop(0, 'rgba(0,0,0,0)'); q.addColorStop(1, 'rgba(0,0,0,1)'); g.fillStyle = q; g.fillRect(0, 0, 512, 512); save('fx/vignette.png', c); }
  [c, g] = cv(8, 256); g.fillStyle = lin(g, 0, 256, 'rgba(255,255,255,0)', 'rgba(255,255,255,1)'); g.fillRect(0, 0, 8, 256); save('fx/fade.png', c);
  // reeds: layered, shaded from root to tip, in the muted greens of the painted maps
  [c, g] = cv(240, 260); for (let l = 0; l < 3; l++) for (let i = 0; i < 17; i++) { const x = 66 + i * 6.8 + rnd(-5, 5), h = rnd(110, 226) * (.74 + l * .13), d = rnd(-34, 34), wd = rnd(3.5, 7); const q = lin(g, 256 - h, 256, ['#77793f', '#8b8a49', '#a19c58'][l], ['#2f3419', '#3a4020', '#454b26'][l]); g.fillStyle = q; g.beginPath(); g.moveTo(x - wd / 2, 256); g.quadraticCurveTo(x - wd / 2 + d * .15, 256 - h * .6, x + d, 256 - h); g.quadraticCurveTo(x + wd / 2 + d * .2, 256 - h * .55, x + wd / 2, 256); g.fill(); if (l === 1 && i % 5 === 2) { g.strokeStyle = '#4b2f1c'; g.lineWidth = 11; g.beginPath(); g.moveTo(x + d, 256 - h - 4); g.lineTo(x + d * .92, 256 - h + 26); g.stroke(); g.strokeStyle = '#7a5233'; g.lineWidth = 3; g.beginPath(); g.moveTo(x + d - 2, 256 - h); g.lineTo(x + d * .92 - 2, 256 - h + 22); g.stroke(); } } save('fx/reeds.png', c);
  for (let k = 0; k < 3; k++) { [c, g] = cv(96, 128); const f = (s, col, o) => { g.fillStyle = col; g.beginPath(); g.moveTo(48 - 30 * s, 112); g.bezierCurveTo(48 - 44 * s, 80, 48 - 18 * s + o, 66, 48 - 6 * s + o * 2, 112 - 98 * s); g.bezierCurveTo(48 + 10 * s + o, 70, 48 + 46 * s, 80, 48 + 28 * s, 112); g.closePath(); g.fill(); }; const o = [-6, 2, 8][k]; f(1, '#d9481c', o); f(.74, '#f58a1f', -o * .6); f(.48, '#ffd45a', o * .5); f(.24, '#fff6cf', 0); save(`fx/flame${k}.png`, c); }
  [c, g] = cv(96, 96); g.strokeStyle = g.fillStyle = '#C9A44A'; g.lineWidth = 5; [[8, 92, 8, 20], [20, 8, 92, 8]].forEach(l => { g.beginPath(); g.moveTo(l[0], l[1]); g.lineTo(l[2], l[3]); g.stroke(); }); g.lineWidth = 4; g.beginPath(); g.moveTo(8, 20); g.bezierCurveTo(8, 60, 48, 56, 44, 32); g.bezierCurveTo(42, 18, 24, 22, 28, 34); g.moveTo(20, 8); g.bezierCurveTo(60, 8, 56, 48, 32, 44); g.bezierCurveTo(18, 42, 22, 24, 34, 28); g.stroke(); save('fx/corner.png', c);
  [c, g] = cv(64, 48); [[32, 32, 13, 11], [14, 20, 6, 8], [27, 10, 6, 8], [41, 10, 6, 8], [53, 21, 6, 8]].forEach(q => E(g, ...q, '#fff', 0)); save('fx/print.png', c);
  [c, g] = cv(64, 64); P(g, [[14, 12], [50, 32], [14, 52], [24, 32]], '#fff', 0); save('fx/chevron.png', c);
  [c, g] = cv(64, 64); g.fillStyle = '#fff'; g.beginPath(); g.moveTo(32, 56); g.bezierCurveTo(-6, 30, 8, 4, 32, 20); g.bezierCurveTo(56, 4, 70, 30, 32, 56); g.fill(); save('fx/heart.png', c);
  [c, g] = cv(64, 64); g.fillStyle = '#fff'; g.fillRect(18, 14, 10, 36); g.fillRect(36, 14, 10, 36); save('fx/pause.png', c);

  // ---------- wolf: two running frames and one standing ----------
  for (let k = 0; k < 3; k++) {
    [c, g] = cv(192, 128); const a = [0, 1, -1][k], up = k ? -4 : 0; const B = lin(g, 30, 100, '#8b8d92', '#54565d');
    const leg = (x, y, dx, col) => P(g, [[x - 7, y], [x + 8, y], [x + 6 + dx * .6, y + 18, x + 5 + dx, y + 36], [x + 12 + dx, y + 40], [x - 5 + dx, y + 40], [x - 6 + dx * .5, y + 18, x - 7, y]], col);
    leg(58, 74 + up, a * 20, '#4a4c52'); leg(122, 74 + up, -a * 18, '#4a4c52');
    P(g, [[44, 58 + up], [20, 52 + up - a * 6, 6, 70 + up - a * 8], [18, 80 + up, 46, 74 + up]], '#62646b');
    P(g, [[40, 60 + up], [54, 42 + up, 90, 46 + up], [112, 38 + up, 134, 46 + up], [142, 66 + up, 128, 84 + up], [96, 80 + up, 78, 82 + up], [52, 92 + up, 42, 78 + up]], B);
    leg(66, 78 + up, -a * 22, '#6c6e75'); leg(128, 78 + up, a * 20, '#6c6e75');
    P(g, [[118, 48 + up], [122, 30 + up, 138, 30 + up], [137, 16 + up], [147, 27 + up], [153, 14 + up], [156, 31 + up], [170, 38 + up, 184, 46 + up], [185, 54 + up], [168, 58 + up], [150, 72 + up, 134, 68 + up]], B);
    P(g, [[148, 50 + up], [166, 48 + up, 184, 48 + up], [182, 55 + up], [166, 58 + up], [154, 66 + up, 146, 60 + up]], '#cfcac0', 0); E(g, 184, 47 + up, 4, 4, INK, 0); E(g, 158, 41 + up, 3.4, 2.8, '#ffd257', 1.5);
    g.strokeStyle = 'rgba(255,255,255,.28)'; g.lineWidth = 3; g.beginPath(); g.moveTo(58, 50 + up); g.quadraticCurveTo(90, 50 + up, 128, 46 + up); g.stroke();
    save(`props/wolf${k}.png`, c);
  }
  // ---------- items ----------
  const item = (n, f) => { [c, g] = cv(96, 96); f(); save(`props/item_${n}.png`, c); };
  item('food', () => { E(g, 48, 62, 38, 20, '#7A5A3A'); E(g, 48, 54, 38, 18, '#a97c4e'); E(g, 48, 54, 29, 12, '#5b3a20', 2); E(g, 38, 48, 14, 10, '#b5643a'); E(g, 58, 50, 15, 10, '#c9804a'); E(g, 49, 42, 11, 8, '#d99a5c'); });
  item('bone', () => { P(g, [[26, 62], [16, 60, 18, 72], [28, 82, 34, 72], [66, 42], [80, 42, 78, 30], [70, 18, 60, 30], [28, 62]], '#efe6d2'); });
  item('fish', () => { P(g, [[12, 48], [40, 18, 72, 46], [90, 28], [88, 68], [72, 52], [40, 78, 12, 48]], lin(g, 20, 76, '#9fc3cf', '#4F8FA8')); E(g, 27, 45, 3.5, 3.5, INK, 0); g.strokeStyle = '#dff0f4'; g.lineWidth = 3; g.beginPath(); g.moveTo(30, 38); g.quadraticCurveTo(46, 30, 60, 42); g.stroke(); });
  item('rat', () => { P(g, [[70, 62], [94, 60, 88, 40]], 0, 4, 0); P(g, [[12, 62], [22, 40, 46, 40], [78, 40, 76, 68], [30, 72]], '#8a6f5a'); E(g, 34, 42, 7, 7, '#b08d78'); E(g, 22, 57, 3, 3, INK, 0); });
  item('wood', () => { [[20, 66], [50, 66], [35, 46]].forEach(q => { P(g, [[q[0], q[1] - 11], [q[0] + 32, q[1] - 17], [q[0] + 32, q[1] + 5], [q[0], q[1] + 11]], '#6b472b'); E(g, q[0], q[1], 9, 11, '#c49a66'); E(g, q[0], q[1], 4, 5, '#a97c4e', 1.5); }); });
  item('fire', () => { [[26, 72], [48, 78], [70, 72], [36, 66], [60, 66]].forEach(q => E(g, q[0], q[1], 11, 8, '#7d8087')); P(g, [[28, 72], [70, 62]], 0, 7, 0); P(g, [[28, 62], [70, 72]], 0, 7, 0); });
  item('scroll', () => { P(g, [[24, 24], [76, 18], [76, 70], [24, 76]], '#efe0bb'); E(g, 24, 50, 7, 27, '#c9a773'); E(g, 76, 44, 7, 27, '#c9a773'); g.lineWidth = 3; g.strokeStyle = '#7a5a3a'; [36, 46, 56].forEach(y => { g.beginPath(); g.moveTo(36, y + 2); g.lineTo(64, y - 1); g.stroke(); }); E(g, 52, 66, 8, 8, '#A8382C', 2); });
  item('banner', () => { P(g, [[30, 92], [30, 8]], 0, 8, 0); g.strokeStyle = '#a97c4e'; g.lineWidth = 4; g.beginPath(); g.moveTo(30, 92); g.lineTo(30, 8); g.stroke(); P(g, [[32, 14], [84, 20], [70, 34], [84, 50], [32, 52]], '#A8382C'); E(g, 52, 33, 8, 8, '#C9A44A', 2); });
  item('sack', () => { P(g, [[20, 80], [8, 50, 34, 34], [28, 20, 48, 24], [70, 18, 62, 34], [90, 50, 76, 80], [48, 90, 20, 80]], '#b9986a'); P(g, [[32, 35], [48, 42, 64, 35]], 0, 5, 0); });
  item('water', () => { P(g, [[22, 40], [10, 78, 46, 84], [86, 82, 76, 44], [70, 28, 58, 30], [56, 16], [42, 16], [42, 30], [28, 30, 22, 40]], '#7A5A3A'); E(g, 48, 58, 14, 14, '#4F8FA8', 2); E(g, 44, 53, 4, 4, '#d9f1f7', 0); });
  item('talk', () => { P(g, [[14, 20], [48, 10, 82, 20], [92, 42, 80, 62], [60, 70, 44, 66], [26, 86], [28, 64], [6, 54, 14, 20]], '#EDE6D6'); [32, 48, 64].forEach(x => E(g, x, 42, 5, 5, '#7A5A3A', 0)); });

  // ---------- painted props ----------
  const D = {
    rock(g) { P(g, [[20, 150], [24, 90, 70, 70], [110, 40, 150, 84], [196, 96, 200, 150], [110, 168, 20, 150]], lin(g, 60, 160, '#9a9a98', '#5f6066')); P(g, [[70, 70], [100, 58, 124, 64], [110, 96, 84, 100]], 'rgba(255,255,255,.22)', 0); P(g, [[84, 100], [96, 130, 88, 156]], 0, 2.5, 0); P(g, [[150, 86], [140, 120, 156, 150]], 0, 2.5, 0); },
    tree(g) { P(g, [[96, 210], [104, 150, 92, 110], [128, 110], [120, 150, 134, 210]], '#6b472b'); [[70, 90, 52, '#4d5f2a'], [150, 92, 50, '#566a2e'], [110, 58, 60, '#6f8138'], [90, 66, 30, '#8c9a48'], [134, 48, 24, '#a2ab55']].forEach((q, i) => E(g, q[0], q[1], q[2], q[2] * .78, q[3], i < 3 ? 3 : 0)); },
    banner(g) { P(g, [[100, 210], [100, 14]], 0, 9, 0); g.strokeStyle = '#8f6a42'; g.lineWidth = 5; g.stroke(); P(g, [[62, 30], [138, 30], [136, 130], [118, 116], [100, 138], [82, 116], [64, 130]], lin(g, 30, 130, '#b8402f', '#7f281f')); E(g, 100, 72, 17, 17, '#C9A44A'); E(g, 100, 72, 8, 8, '#7f281f', 2); },
    tent(g) { P(g, [[10, 190], [60, 60], [170, 54], [214, 184], [120, 200]], '#cdbb98'); P(g, [[10, 190], [60, 60], [96, 196]], '#EDE6D6'); P(g, [[40, 192], [60, 110], [74, 194]], '#4A3524'); },
    cart(g) { P(g, [[30, 90], [170, 80], [176, 130], [36, 142]], '#7A5A3A'); P(g, [[33, 108], [172, 98]], 0, 2.5, 0); P(g, [[170, 118], [214, 140]], 0, 8, 0); [60, 140].forEach(x => { E(g, x, 150, 32, 34, '#4A3524'); E(g, x, 150, 22, 24, '#a97c4e'); for (let i = 0; i < 6; i++) { P(g, [[x, 150], [x + 22 * Math.cos(i * 1.047), 150 + 24 * Math.sin(i * 1.047)]], 0, 4, 0); } }); },
    house(g) { P(g, [[34, 104], [186, 104], [186, 196], [34, 196]], lin(g, 100, 196, '#dfc79c', '#b99a6c')); P(g, [[34, 104], [60, 104], [60, 196], [34, 196]], 'rgba(70,40,30,.25)', 0); P(g, [[92, 134], [128, 134], [128, 196], [92, 196]], '#4A3524'); [56, 146].forEach(x => P(g, [[x, 128], [x + 22, 128], [x + 22, 154], [x, 154]], '#5b4631')); P(g, [[10, 108], [48, 50], [172, 50], [210, 108]], lin(g, 50, 108, '#8a4a34', '#5f3024')); for (let x = 40; x < 190; x += 18) P(g, [[x + 6, 52], [x - (110 - x) * .16, 106]], 0, 1.6, 0); },
    dome(g) { P(g, [[40, 110], [180, 110], [186, 204], [34, 204]], lin(g, 110, 204, '#ead2a2', '#bf9a66')); P(g, [[92, 204], [92, 150], [110, 126], [128, 150], [128, 204]], '#4A3524'); P(g, [[46, 112], [40, 60, 84, 40], [106, 26, 110, 8], [114, 26, 136, 40], [180, 60, 174, 112]], lin(g, 20, 112, '#57b3bb', '#1f6f80')); P(g, [[70, 60], [82, 46, 98, 42], [84, 70, 82, 104], [66, 104]], 'rgba(255,255,255,.28)', 0); P(g, [[40, 110], [180, 110], [180, 122], [40, 122]], '#C9A44A'); },
    ger(g) { P(g, [[24, 110], [196, 110], [200, 186], [110, 210, 20, 186]], lin(g, 100, 200, '#f1ead8', '#c5b795')); P(g, [[14, 116], [50, 56, 96, 44], [124, 44], [170, 56, 206, 116], [110, 140, 14, 116]], lin(g, 40, 130, '#fbf6e8', '#d6cab0')); P(g, [[88, 134], [132, 134], [132, 202], [88, 202]], '#A8382C'); E(g, 110, 48, 24, 10, '#4A3524'); [[50, 124, 70, 72], [170, 124, 150, 72]].forEach(q => P(g, [[q[0], q[1]], [q[2], q[3]]], 0, 2.5, 0)); P(g, [[20, 150], [110, 172, 200, 150]], 0, 2.5, 0); },
    well(g) { E(g, 110, 156, 74, 36, '#8b8d92'); E(g, 110, 146, 74, 34, '#aeb0b2'); E(g, 110, 146, 50, 21, '#2f6f88'); E(g, 98, 142, 16, 5, '#9fd4e4', 0); P(g, [[44, 140], [44, 40]], 0, 9, 0); P(g, [[176, 140], [176, 40]], 0, 9, 0); P(g, [[34, 44], [186, 44]], 0, 11, 0); },
    bones(g) { for (let i = 0; i < 5; i++) { g.strokeStyle = INK; g.lineWidth = 11; const s = () => { g.beginPath(); g.moveTo(70 + i * 22, 180); g.quadraticCurveTo(46 + i * 22, 120, 78 + i * 22, 96); g.stroke(); }; s(); g.strokeStyle = '#efe6d2'; g.lineWidth = 6; s(); } E(g, 50, 160, 26, 20, '#efe6d2'); E(g, 42, 158, 6, 6, INK, 0); },
    throne(g) { P(g, [[50, 200], [50, 40], [110, 8, 170, 40], [170, 200]], lin(g, 20, 200, '#d8b257', '#7d5a22')); P(g, [[68, 130], [68, 54], [110, 32, 152, 54], [152, 130]], '#A8382C'); P(g, [[40, 136], [180, 136], [184, 168], [36, 168]], '#c24a38'); E(g, 110, 52, 12, 12, '#ffe39a'); },
    table(g) { P(g, [[12, 90], [208, 90], [216, 140], [4, 140]], '#7A5A3A'); P(g, [[4, 140], [216, 140], [212, 158], [8, 158]], '#4A3524'); P(g, [[36, 96], [184, 96], [190, 134], [30, 134]], '#efdcae', 2); g.strokeStyle = '#a8804c'; g.lineWidth = 2.5; g.beginPath(); g.moveTo(50, 126); g.quadraticCurveTo(90, 98, 120, 118); g.quadraticCurveTo(150, 132, 172, 102); g.stroke(); E(g, 120, 116, 5, 5, '#A8382C', 1); [[24, 158, 24, 196], [196, 158, 196, 196]].forEach(l => P(g, [[l[0], l[1]], [l[2], l[3]]], 0, 12, 0)); },
    brazier(g) { P(g, [[70, 204], [100, 130]], 0, 9, 0); P(g, [[150, 204], [120, 130]], 0, 9, 0); P(g, [[56, 100], [164, 100], [146, 140], [74, 140]], '#6B6E72'); E(g, 110, 100, 54, 16, '#3a2a22'); E(g, 110, 98, 38, 9, '#f58a1f', 0); },
  };
  const big = {}; for (const k in D) { const [c, g] = cv(220, 220); D[k](g); save(`props/${k}.png`, c); big[k] = c; }

  // ---------- parchment map of the empire ----------
  for (let k = 0; k < 2; k++) { [c, g] = cv(900, 560); g.save(); g.beginPath(); for (let i = 0; i <= 60; i++) { const a = i / 60 * 6.283, q = Math.max(Math.abs(Math.cos(a)), Math.abs(Math.sin(a))); g.lineTo(450 + Math.cos(a) / q * (430 + rnd(-9, 9)), 280 + Math.sin(a) / q * (262 + rnd(-8, 8))); } g.closePath(); g.fillStyle = lin(g, 0, 560, '#f1deb0', '#cfae74'); g.fill(); g.clip(); for (let i = 0; i < 500; i++) { g.fillStyle = `rgba(${rnd() > .5 ? '120,80,40' : '255,240,200'},.05)`; g.beginPath(); g.ellipse(rnd(900), rnd(560), rnd(8, 60), rnd(4, 24), rnd(3), 0, 7); g.fill(); }
    const land = [[70, 250], [160, 130, 300, 150], [430, 70, 600, 110], [780, 90, 840, 210], [820, 330, 700, 400], [560, 470, 420, 420], [260, 450, 150, 390], [60, 340, 70, 250]]; P(g, land, 'rgba(168,56,44,.30)', 5); g.strokeStyle = '#8a6a3c'; g.lineWidth = 3; for (let i = 0; i < 26; i++) { const x = rnd(140, 780), y = rnd(170, 380); g.beginPath(); g.moveTo(x - 14, y + 8); g.lineTo(x, y - 12); g.lineTo(x + 14, y + 8); g.stroke(); } g.strokeStyle = '#4F8FA8'; g.lineWidth = 5; [[200, 150, 260, 300, 210, 440], [520, 90, 560, 240, 690, 300]].forEach(q => { g.beginPath(); g.moveTo(q[0], q[1]); g.quadraticCurveTo(...q.slice(2)); g.stroke(); }); [[560, 190], [330, 290], [710, 230], [250, 220], [470, 340]].forEach((q, i) => E(g, q[0], q[1], i ? 9 : 15, i ? 9 : 15, i ? '#4A3524' : '#C9A44A'));
    if (k) { g.lineWidth = 7; g.strokeStyle = INK; [[[300, 130], [330, 220], [290, 300], [320, 440]], [[470, 80], [450, 200], [500, 270], [470, 440]], [[640, 100], [620, 210], [670, 300], [640, 420]]].forEach(l => { g.beginPath(); l.forEach((q, i) => i ? g.lineTo(...q) : g.moveTo(...q)); g.stroke(); }); } g.restore(); save(`props/map${k}.png`, c); }

  return res;
});
let n = 0; for (const k in out) { const f = R + k; fs.writeFileSync(f, Buffer.from(out[k].split(',')[1], 'base64')); n++; }
console.log('wrote', n); await b.close();
