"""Installs finished art at FULL NATIVE RESOLUTION. Nothing is ever resized, moved, recompressed or recoloured.
  python3 tools/art.py sheet in.jpg npc_name     4x2 green-screen character sheet: only the green is removed
  python3 tools/art.py map   in.jpg map_09_otrar the file is copied byte for byte
  python3 tools/art.py height in.png map_09_otrar  grayscale height map: white is high ground
  python3 tools/art.py                           rewrite core/assets.json
"""
import sys, json, glob, os, shutil
import numpy as np
from PIL import Image
from scipy import ndimage as nd
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); A = ROOT + '/assets/'

def key(path):
    """Alpha matte from the green screen. Pixels more than 3px inside the drawing are left exactly as drawn."""
    src = np.asarray(Image.open(path).convert('RGB')); a = src.astype(float); r, g, b = a[..., 0], a[..., 1], a[..., 2]
    ex = g - np.maximum(r, b); bg = nd.binary_opening(ex > 120, iterations=1) | (ex > 190)
    screen = np.median(a[bg], axis=0); near = (nd.binary_dilation(bg, iterations=3) | nd.binary_dilation(ex > 42, iterations=1)) & ~bg   # the second part catches small gaps
    full = screen[1] - max(screen[0], screen[2]); al = np.ones(ex.shape); al[bg] = 0
    al[near] = np.clip(1 - (ex[near] - 12) / (full - 12), 0, 1)
    out = a.copy(); q = np.maximum(al, .3)[..., None]; un = np.clip((a - (1 - q) * screen) / q, 0, 255)
    un[..., 1] = np.minimum(un[..., 1], np.maximum(un[..., 0], un[..., 2]) + 4); out[near] = un[near]
    out[bg] = 0; al[al < .06] = 0
    return Image.fromarray(np.dstack([np.rint(out), np.rint(al * 255)]).astype('uint8'), 'RGBA')

def boxes(im):
    """Where each figure sits in its cell: box and head centre. The engine aligns frames with this, so pixels never move."""
    W, H = im.size; al = np.asarray(im)[..., 3]; out = []
    for ro in range(2):
        for co in range(4):
            x0, y0 = co * W // 4, ro * H // 2; lab, k = nd.label(al[y0:y0 + H // 2, x0:x0 + W // 4] > 60)
            ys, xs = np.where(lab == int(np.argmax(nd.sum(lab > 0, lab, range(1, k + 1)))) + 1); a, b, c, d = xs.min(), ys.min(), xs.max() + 1, ys.max() + 1
            hx = xs[ys < b + (d - b) // 3].mean(); out.append([int(a), int(b), int(c), int(d), round(float(hx * .6 + (a + c) * .2), 1)])
    return out

def build():
    from fontTools.ttLib import TTFont
    fonts = []; chars = ''.join(map(chr, range(32, 127))) + '—’“”…·'
    for f in ('body', 'bold', 'italic'):
        t = TTFont(A + f'fonts/{f}.ttf'); cm, hm, u = t.getBestCmap(), t['hmtx'], t['head'].unitsPerEm
        fonts.append({'path': f'fonts/{f}.ttf', 'w': {c: round(hm[cm[ord(c)]][0] / u, 4) for c in chars if ord(c) in cm}, 'asc': t['hhea'].ascent / u, 'desc': -t['hhea'].descent / u})
    imgs, sheets = [], {}
    for p in sorted(glob.glob(A + '**/*.png', recursive=True) + glob.glob(A + '**/*.jpg', recursive=True)):
        r = os.path.relpath(p, A)
        if r.endswith('.jpg') and os.path.exists(p[:-4] + '.png'): continue
        im = Image.open(p); imgs.append([r, *im.size])
        if r.startswith('sprites/') and im.size[0] == 2 * im.size[1]: sheets[r[8:-4]] = boxes(im)
    heights = json.load(open(A + 'maps/heights.json')) if os.path.exists(A + 'maps/heights.json') else {}
    json.dump({'heights': heights, 'images': imgs, 'sheets': sheets, 'fonts': fonts, 'sounds': sorted(os.path.basename(p)[:-4] for p in glob.glob(A + 'audio/*.wav'))}, open(ROOT + '/core/assets.json', 'w'), ensure_ascii=False)
    print(len(imgs), 'images,', len(sheets), 'character sheets')

if __name__ == '__main__':
    v = sys.argv[1:]
    if v and v[0] == 'sheet': key(v[1]).save(A + f'sprites/{v[2]}.png')
    if v and v[0] == 'map':
        ext = '.png' if open(v[1], 'rb').read(4) == b'\x89PNG' else '.jpg'
        shutil.copyfile(v[1], A + f'maps/{v[2]}{ext}')   # a .png wins over a .jpg of the same name
        d = open(A + 'maps/.done').read(); open(A + 'maps/.done', 'w').write(d if v[2] in d else d + '\n' + v[2])
    if v and v[0] == 'height':   # only the numbers for walking and light are sampled from it; the painting itself is not touched
        f = A + 'maps/heights.json'; d = json.load(open(f)) if os.path.exists(f) else {}
        g = np.asarray(Image.open(v[1]).convert('L').resize((96, 64), Image.BOX)) / 255; d[v[2]] = [[round(float(x), 2) for x in r] for r in g]; json.dump(d, open(f, 'w'))
    build()
