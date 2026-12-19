"""uv run --with playwright python -I web/map/probe.py (after scripts/map-spike.ps1)."""

from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from sys import argv
from threading import Thread

from playwright.sync_api import Error as PlaywrightError, sync_playwright

ROOT = Path(__file__).resolve().parents[2] / 'target' / 'map-probe'


class Static(SimpleHTTPRequestHandler):
    extensions_map = {'.wasm': 'application/wasm', '.js': 'text/javascript'}

    def __init__(self, *args):
        super().__init__(*args, directory=str(ROOT))

    def log_message(self, *_):
        pass

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        super().end_headers()


TRACE = """async mode => {
  const target = document.querySelector('canvas');
  function send(type, pointerId, x, y) {
    const event = new PointerEvent(type, {pointerId, pointerType: 'touch', clientX: x,
      clientY: y, isPrimary: pointerId === 1, bubbles: true, cancelable: true, buttons: 1});
    // Chrome divides synthetic offsets (but not CDP touch offsets) by the process scale.
    Object.defineProperties(event, {offsetX: {value: x}, offsetY: {value: y}});
    target.dispatchEvent(event);
  }
  const tick = () => new Promise(resolve => requestAnimationFrame(() => resolve(performance.now())));
  function timings(intervals) {
    intervals.sort((a,b) => a-b);
    const q = p => +intervals[Math.floor((intervals.length - 1) * p)].toFixed(1);
    return {samples: intervals.length, median: q(.5), p90: q(.9), max: q(1), over33: intervals.filter(x => x > 33).length};
  }
  if (Array.isArray(mode)) {
    send(...mode);
    await tick();
    await tick();
    return;
  }
  const settle = async () => {
    const deadline = performance.now() + 15000;
    do {
      const state = mapStats();
      if (state.errors || state.failed || state.retries) throw Error('tile request, decode or paint failed');
      if (!state.pending && !state.loading) return state;
      await tick();
    } while (performance.now() < deadline);
    throw Error('tile drain timed out');
  };
  const start = await settle();
  if (mode === 'outside') {
    send('pointerdown', 1, 135, 835);
    send('pointerdown', 2, 255, 835);
    send('pointermove', 2, 255, 865);
    send('pointerup', 2, 255, 865);
    await tick();
    await tick();
    const turned = await settle();
    send('pointerup', 1, 165, 835);
    await tick();
    await tick();
    const pan = await settle();
    const travel = Math.hypot(pan.x - turned.x, pan.y - turned.y) * pan.span;
    if (turned.pinches <= start.pinches || Math.abs(travel - 30) > .1) throw Error('missed release outside canvas');
    return 'outside release and terminal pan passed';
  }
  if (mode === 'interrupt') {
    send('pointerdown', 1, 135, 400);
    send('pointerdown', 2, 255, 400);
    send('pointerdown', 3, 300, 600);
    send('pointermove', 3, 120, 540);
    send('pointerup', 3, 120, 540);
    send('pointerup', 2, 255, 400);
    send('lostpointercapture', 2, 255, 400);
    await tick();
    send('pointermove', 1, 160, 420);
    send('pointerup', 1, 160, 420);
    await tick();
    await tick();
    const pan = await settle();
    if (pan.pinches !== start.pinches || Math.abs((start.x-pan.x)*start.span - 25) > .05 ||
        Math.abs((start.y-pan.y)*start.span - 20) > .05) throw Error('incorrect survivor pan');
    send('pointerdown', 1, 160, 420);
    send('pointerdown', 2, 255, 400);
    send('lostpointercapture', 2, 255, 400);
    send('pointercancel', 2, 255, 400);
    send('pointermove', 1, 235, 510);
    send('pointerup', 1, 235, 510);
    send('pointerdown', 1, 160, 420);
    send('pointermove', 1, 135, 400);
    send('pointerup', 1, 135, 400);
    await tick();
    const end = await settle();
    if (end.pinches !== start.pinches || Math.abs(start.x-end.x) + Math.abs(start.y-end.y) > .00001)
      throw Error('capture loss left a gesture active');
    return 'third contact, survivor pan and capture loss passed';
  }
  send('pointerdown', 1, 135, 400);
  send('pointerdown', 2, 255, 400);
  let last = await tick(), frame = start.frames, x = 0;
  const intervals = [];
  for (let i=1; i<=90; i++) {
    const t = i * Math.PI / 45;
    const r = mode === 'churn' ? 36 + 24 * Math.cos(t) : 60 + 9 * Math.sin(t);
    x = (mode === 'churn' ? 110 : 35) * Math.sin(t);
    // Keep the centroid moving through zoom extrema: identical rounded coordinates don't request a frame.
    const cy = 400 + 35 * (1 - Math.cos(t)), y = r * .27 * Math.sin(t);
    send('pointermove', 1, 195 + x - r, cy - y);
    send('pointermove', 2, 195 + x + r, cy + y);
    const now = await tick(), state = mapStats();
    if (state.frames !== frame) {intervals.push(now-last); last=now; frame=state.frames;}
  }
  const stop = performance.now(), input = mapStats();
  send('pointercancel', 1, 135 + x, 400);
  send('pointercancel', 2, 255 + x, 400);
  const end = await settle();
  if (input.pinches <= start.pinches || !intervals.length || !input.markers) throw Error('no valid gesture/markers');
  return {mode, draws: input.frames - start.frames, ...timings(intervals), decoded: input.decoded - start.decoded,
    drainDecoded: end.decoded - input.decoded, drainMs: input.pending || input.loading ? +(performance.now() - stop).toFixed(1) : 0,
    cached: end.cached, memoryMiB: end.wasmBytes / 1048576};
}"""


def phone(browser):
    return browser.new_page(viewport={'width': 390, 'height': 844}, device_scale_factor=2, has_touch=True, is_mobile=True)


def touch(cdp, kind, *points):
    cdp.send('Input.dispatchTouchEvent', {'type': kind, 'touchPoints': [dict(id=i, x=x, y=y) for i, (x, y) in enumerate(points)]})


def check_drawer(browser, url):
    page = phone(browser)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)[:350]))
    page.on('console', lambda msg: errors.append(msg.text[:320]) if msg.type == 'error' else None)
    cdp = page.context.new_cdp_session(page)
    page.goto(url)
    page.wait_for_function("document.querySelector('output').hidden", timeout=20000)
    page.set_default_timeout(4000)
    tap = page.touchscreen.tap
    state = lambda: page.evaluate('mapStats()')
    camera = lambda: page.evaluate('((s) => [s.x,s.y,s.span,s.angle])(mapStats())')
    pointer = lambda event, x, y, finger=1: page.evaluate(TRACE, [event, finger, x, y])
    opened = lambda: page.wait_for_function('mapStats().selected && mapStats().drawer === 0 && history.state?.pin')
    closed = lambda: page.wait_for_function('!mapStats().selected && mapStats().drawer > 220 && !history.state?.pin')
    try:
        start = state()
        x, y = start['pin']
        print('map', start['markers'], 'drawn from', start['candidates'], 'cells; pin', x, y)
        for end in ('lostpointercapture', 'pointercancel'):
            pointer('pointerdown', x, y)
            pointer(end, x, y)
            pointer('pointerup', x, y)
            closed()
        pointer('pointerdown', x, y)
        pointer('pointermove', x+35, y)
        pointer('pointerup', x, y)
        closed()
        assert abs(state()['x'] - start['x']) < 1e-6, 'pan back to origin did not return'
        pointer('pointerdown', x-25, y)
        pointer('pointerup', x, y)
        closed()
        assert abs((start['x']-state()['x'])*start['span'] - 25) < .1
        pointer('pointerdown', x+25, y)
        pointer('pointerup', x, y)
        pointer('pointerdown', x, y)
        pointer('pointerdown', x+90, y, 2)
        pointer('pointerup', x+90, y, 2)
        pointer('pointerup', x, y)
        closed()
        tap(x, y)
        opened()
        pin = state()['selected']
        baseline = camera()
        page.screenshot(path=ROOT.parent / 'map-drawer.png', scale='css')
        tap(95, 799)
        page.wait_for_function('mapStats().found')
        tap(289, 799)
        page.wait_for_function('mapStats().tracked')
        page.screenshot(path=ROOT.parent / 'map-drawer-active.png', scale='css')
        touch(cdp, 'touchStart', (195, 636))
        touch(cdp, 'touchMove', (195, 726))
        page.wait_for_function('mapStats().drawer > 80')
        touch(cdp, 'touchCancel')
        opened()
        pointer('pointerdown', 195, 636)
        pointer('pointermove', 195, 680)
        pointer('pointerdown', 195, 180, 2)
        pointer('pointermove', 90, 270, 2)
        pointer('pointerup', 90, 270, 2)
        pointer('pointerup', 195, 590)
        opened()
        assert camera() == baseline
        touch(cdp, 'touchStart', (195, 636))
        touch(cdp, 'touchMove', (195, 739))
        touch(cdp, 'touchEnd')
        closed()
        assert camera() == baseline
        tap(x, y)
        opened()
        assert state()['selected'] == pin and state()['found'] and state()['tracked']
        tap(*state()['pin'])
        page.wait_for_function('id => mapStats().selected && mapStats().selected !== id', arg=pin)
        assert not state()['found'] and not state()['tracked']
        page.go_back()
        closed()
        page.mouse.click(x, y)
        opened()
        assert page.evaluate('window.impulseBack() === true')
        closed()
        tap(x, y)
        opened()
        tap(349, 666)
        closed()
        tap(x, y)
        opened()
        page.keyboard.press('Escape')
        closed()
        tap(x, y)
        opened()
        tap(300, 132)
        closed()
        assert camera() == baseline
        # This fixture pin starts behind the area the drawer will occupy.
        tap(204, 756)
        opened()
        assert (state()['y'] - baseline[1]) * start['span'] > 160
        page.screenshot(path=ROOT.parent / 'map-drawer-lifted.png', scale='css')
        tap(*state()['cluster'])
        closed()
        page.wait_for_function('mapStats().span > 4608 && !mapStats().selected')
        page.set_viewport_size({'width': 844, 'height': 390})
        page.wait_for_function('document.querySelector("canvas").width === 1688 && mapStats().pin')
        tap(*state()['pin'])
        opened()
        page.screenshot(path=ROOT.parent / 'map-drawer-wide.png', scale='css')
        page.go_back()
        closed()
        page.set_viewport_size({'width': 320, 'height': 568})
        page.reload()
        page.wait_for_function("document.querySelector('output').hidden && mapStats().pin", timeout=20000)
        tap(*state()['pin'])
        opened()
        page.screenshot(path=ROOT.parent / 'map-drawer-narrow.png', scale='css')
        tap(232, 517)
        page.wait_for_function('mapStats().tracked')
        tap(232, 517)
        page.wait_for_function('!mapStats().tracked')
        assert not errors, errors[:2]
        print('drawer: touch, mouse, interruptions, actions, swipe, Back, close, Escape, cluster and rotation passed')
    except Exception:
        print('drawer failure:', state(), errors[:2])
        page.screenshot(path=ROOT.parent / 'map-drawer-failure.png', scale='css')
        raise
    finally:
        page.close()


def check_retry(browser, url):
    page = phone(browser)
    page.route('**/map/tiles/0-0-0.jpg', lambda route: route.abort(), times=1)
    page.goto(url)
    page.wait_for_function("document.querySelector('output').hidden")
    assert page.evaluate('mapStats().retries === 1 && !mapStats().errors')
    try:
        page.evaluate(TRACE, 'warm')
    except PlaywrightError as error:
        assert 'tile request, decode or paint failed' in str(error)
    else:
        raise AssertionError('benchmark accepted a retry')
    page.close()
    print('interrupted tile recovered and measurement rejected')


def measure(browser, url, cpu, whole):
    page = phone(browser)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)[:350]))
    page.on('console', lambda msg: errors.append(msg.text[:320]) if msg.type == 'error' else None)
    cdp = page.context.new_cdp_session(page)
    cdp.send('Emulation.setCPUThrottlingRate', {'rate': cpu})
    page.set_default_timeout(20000)
    page.goto(url + ('?whole' if whole else ''))
    page.wait_for_function("document.querySelector('output').hidden || !document.querySelector('output').textContent.startsWith('Loading')")
    print('cpu', cpu, 'whole', whole, page.evaluate('''() => ({secure: isSecureContext, ready: performance.getEntriesByName('map-ready')[0]?.startTime, ...window.mapStats?.()})'''))
    assert page.locator('output').is_hidden(), page.locator('output').text_content()
    assert page.evaluate('''() => {
        const canvas = document.querySelector('canvas');
        return !isSecureContext && canvas.width === innerWidth * devicePixelRatio &&
          canvas.height === innerHeight * devicePixelRatio && mapStats().markers > 40;
    }''')
    page.screenshot(path=ROOT.parent / f'map-{cpu}-{int(whole)}.png', scale='css')
    if not whole:
        touch(cdp, 'touchStart', (120, 380))
        touch(cdp, 'touchMove', (165, 390))
        page.wait_for_function('mapStats().x < 0.5 && mapStats().y < 0.5')
        assert page.evaluate('Math.abs((.5-mapStats().x)*4608-45) < .1 && Math.abs((.5-mapStats().y)*4608-10) < .1')
        touch(cdp, 'touchStart', (165, 390), (260, 390))
        touch(cdp, 'touchMove', (130, 356), (285, 425))
        page.wait_for_function('mapStats().span > 5000 && Math.abs(mapStats().angle) > 0.1')
        touch(cdp, 'touchCancel')
        page.screenshot(path=ROOT.parent / f'map-turned-{cpu}.png', scale='css')
        page.reload()
        page.wait_for_function("document.querySelector('output').hidden")
        print('reload ms', page.evaluate("performance.getEntriesByName('map-ready')[0].startTime"))
        for mode in ['interrupt', 'warmup', 'warm', 'warm', 'churn', 'outside']:
            print(page.evaluate(TRACE, mode))
        if cpu == 1:
            with page.expect_navigation():
                page.evaluate('''() => {
                  const canvas = document.querySelector('canvas');
                  const ext = canvas.getContext('webgl2').getExtension('WEBGL_lose_context');
                  canvas.addEventListener('webglcontextlost', () => requestAnimationFrame(() => ext.restoreContext()), {once:true});
                  ext.loseContext();
                }''')
            page.wait_for_function("document.querySelector('output').hidden")
            print('context restored')
    assert not errors, errors[:2]
    page.close()


if __name__ == '__main__':
    assert (ROOT / 'map' / 'index.html').is_file()
    with ThreadingHTTPServer(('127.0.0.1', 0), Static) as server, sync_playwright() as p:
        Thread(target=server.serve_forever, daemon=True).start()
        # ResizeObserver's device-pixel box follows Chrome's process scale, not the emulated viewport.
        browser = p.chromium.launch(channel='chrome', args=['--force-device-scale-factor=2', '--host-resolver-rules=MAP map.test 127.0.0.1', '--no-proxy-server'])
        try:
            url = f'http://map.test:{server.server_port}/map/'
            if '--map' not in argv:
                check_drawer(browser, url)
            if '--drawer' not in argv:
                measure(browser, url, 1, False)
                measure(browser, url, 4, False)
                measure(browser, url, 1, True)
                check_retry(browser, url)
        finally:
            browser.close()
            server.shutdown()
