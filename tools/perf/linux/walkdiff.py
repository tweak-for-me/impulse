"""walkdiff.py <label a> <label b>: how many pixels of each picture of two walks differ, and where, the session clock left out;
of the overlay's only the list, the rest moves with the player."""
import os, sys
from PIL import Image, ImageChops
root = os.path.join(os.environ.get('SP', os.path.expanduser('~/impulse-audit')), 'walk')
a, b = sys.argv[1:3]
for name in sorted(os.listdir(f'{root}/{a}')):
    pair = [Image.open(f'{root}/{x}/{name}').convert('RGB') for x in (a, b)]
    for image in pair:
        image.paste((0, 0, 0), (1290, 478, 1500, 526))
    if '-hud' in name:
        pair = [image.crop((24, 410, 584, 1056)) for image in pair]
    diff = ImageChops.difference(*pair).convert('L').point(lambda v: 255 if v else 0)
    count = diff.histogram()[255]
    print(name, count, diff.getbbox() or '')
