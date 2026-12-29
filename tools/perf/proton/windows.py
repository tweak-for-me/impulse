"""Every window larger than 100x100 that is mapped, the topmost first: its place, whether the window manager leaves it alone, its opacity."""
import re, subprocess
def run(*a): return subprocess.run(a, capture_output=True, text=True).stdout
for line in run('xwininfo', '-root', '-tree').splitlines():
    m = re.match(r'(\s+)(0x[0-9a-f]+) (.*?): \(.*\)\s+(\d+)x(\d+)\+-?\d+\+-?\d+\s+\+(-?\d+)\+(-?\d+)', line)
    if not m: continue
    pad, w, name, W, H, x, y = m.groups()
    if min(int(W), int(H)) < 100: continue
    s = run('xwininfo', '-id', w, '-stats')
    if 'IsViewable' not in s: continue
    o = run('xprop', '-id', w, '_NET_WM_WINDOW_OPACITY', '_NET_WM_STATE')
    opacity = re.search(r'OPACITY.*= (\d+)', o); state = re.search(r'STATE\(ATOM\) = (.*)', o)
    print(f"| {' ' * (len(pad) - 5)}{w} {name[:28]} {W}x{H} at {x},{y}{' unmanaged' if 'Override Redirect State: yes' in s else ''}{' opacity ' + str(round(int(opacity[1]) / 0xffffffff, 2)) if opacity else ''} {state[1].replace('_NET_WM_STATE_', '') if state else ''}")
