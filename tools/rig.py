"""Cuts the painted horse into jointed pieces. Pixels are copied as they are; only the alpha outside a piece is cleared."""
import os
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'sprites')
src = np.asarray(Image.open(A + '/props_horses.png').convert('RGBA')); H, W = src.shape[:2]

def mask(poly):
    m = Image.new('L', (W, H), 0); ImageDraw.Draw(m).polygon(poly, fill=255); return np.asarray(m) > 0

# each leg: (upper, lower). Uppers reach up behind the body so no gap opens when they swing.
LEGS = {
    'fn': ([(122,112),(158,112),(152,150),(146,172),(148,186),(125,186),(126,150)], [(123,171),(148,171),(152,234),(121,236)]),
    'ff': ([(154,112),(182,112),(176,150),(174,182),(153,182),(156,145)],           [(151,167),(176,167),(182,222),(153,224)]),
    'hn': ([(22,78),(60,78),(55,108),(43,130),(41,156),(21,156),(21,115)],          [(20,141),(43,141),(47,196),(21,197)]),
    'hf': ([(56,90),(88,90),(77,125),(73,152),(55,152),(53,120)],                   [(54,137),(76,137),(90,182),(64,183)]),
}
TAIL = [(0,148),(2,70),(18,34),(33,33),(24,62),(23,104),(20,148)]
# what the body gives up: everything below the belly where the legs are, and the tail
CUT = [[(116,142),(190,142),(190,235),(116,235)], [(18,130),(58,118),(94,128),(94,235),(18,235)], TAIL]

def save(name, m):
    lab, n = nd.label(m & (src[..., 3] > 8))   # drop specks a cut leaves behind
    if n: m = lab == 1 + int(np.argmax(nd.sum(np.ones(lab.shape), lab, range(1, n + 1))))
    out = src.copy(); out[..., 3] = np.where(m, src[..., 3], 0); Image.fromarray(out, 'RGBA').save(f'{A}/rig_{name}.png')

body = np.ones((H, W), bool)
for p in CUT: body &= ~mask(p)
save('body', body); save('tail', mask(TAIL))
for k, (u, l) in LEGS.items(): save(k + '_u', mask(u) & ~mask(TAIL)); save(k + '_l', mask(l) & ~mask(TAIL))
