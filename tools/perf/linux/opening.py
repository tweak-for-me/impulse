#!/usr/bin/env python3
"""opening.py <times>: ms from the overlay's hotkey to its first picture on the screen, and back to the game's."""
import ctypes, sys, time
x = ctypes.CDLL('libX11.so.6'); t = ctypes.CDLL('libXtst.so.6')
x.XOpenDisplay.restype = ctypes.c_void_p; x.XDefaultRootWindow.restype = ctypes.c_ulong; x.XGetImage.restype = ctypes.c_void_p
x.XGetPixel.restype = ctypes.c_ulong; x.XDestroyImage.argtypes = [ctypes.c_void_p]
x.XGetPixel.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
x.XStringToKeysym.restype = ctypes.c_ulong; x.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
x.XKeysymToKeycode.restype = ctypes.c_ubyte
x.XGetImage.argtypes = [ctypes.c_void_p, ctypes.c_ulong] + [ctypes.c_int] * 2 + [ctypes.c_uint] * 2 + [ctypes.c_ulong, ctypes.c_int]
x.XFlush.argtypes = [ctypes.c_void_p]; x.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
t.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
d = x.XOpenDisplay(None); root = x.XDefaultRootWindow(d)
keys = [x.XKeysymToKeycode(d, x.XStringToKeysym(k)) for k in (b'Control_L', b'Shift_L', b'o')]
def pixel():
    image = x.XGetImage(d, root, 700, 140, 1, 1, 0xffffffff, 2)
    value = x.XGetPixel(image, 0, 0) & 0xffffff; x.XDestroyImage(image); return value
def send(down):
    for k in keys if down else reversed(keys): t.XTestFakeKeyEvent(d, k, down, 0)
    x.XFlush(d)
def game(): return pixel() == 0xffffff
took = {'open': [], 'close': []}; missed = 0
for i in range(2 * int(sys.argv[1])):
    was, start, up = game(), time.monotonic(), False; send(1)
    while game() == was and time.monotonic() - start < 3:
        if not up and time.monotonic() - start > 0.03: send(0); up = True
        time.sleep(0.001)
    ms = (time.monotonic() - start) * 1000
    if not up: time.sleep(0.03); send(0)
    if ms > 2900: missed += 1
    else: took['open' if was else 'close'].append(ms)
    time.sleep(2.5)
for name, ms in took.items(): print(name, 'median %.0f ms' % (sorted(ms) or [0])[len(ms) // 2], ' '.join('%.0f' % m for m in ms), 'missed %d' % missed)
