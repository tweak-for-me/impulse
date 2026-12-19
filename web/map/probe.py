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
  if (mode === 'list') {
    const start = modsStats(), intervals = [];
    let last = await tick(), offset = start.offset, builds = start.builds;
    for (let stroke = 0; stroke < 5; stroke++) {
      send('pointerdown', 1, 45, 750);
      for (let y = 718; y >= 174; y -= 32) {
        send('pointermove', 1, 45, y);
        const now = await tick(), state = modsStats();
        if (state.offset !== offset && state.builds > builds) {
          intervals.push(now-last);
          builds = state.builds;
          offset = state.offset;
          last = now;
        }
      }
      send('pointercancel', 1, 45, 174);
    }
    await tick();
    const end = modsStats();
    if (end.offset - start.offset < 2000 || intervals.length < 60 || end.builds === start.builds ||
        end.peak > 24 || end.passes !== start.passes || end.writes !== start.writes)
      throw Error(`invalid scroll ${JSON.stringify({start,end,samples:intervals.length})}`);
    return {count: end.count, distance: end.offset-start.offset, peak: end.peak, builds: end.builds-start.builds,
      passes: end.passes-start.passes, editors: end.editors-start.editors, ...timings(intervals)};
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


def measure_sheet(browser, url, cpu, count):
    page = phone(browser)
    errors, tiles = [], []
    page.on('pageerror', lambda error: errors.append(str(error)[:350]))
    page.on('console', lambda msg: errors.append(msg.text[:320]) if msg.type == 'error' else None)
    page.on('request', lambda req: tiles.append(req.url) if '/tiles/' in req.url else None)
    cdp = page.context.new_cdp_session(page)
    cdp.send('Emulation.setCPUThrottlingRate', {'rate': cpu})
    page.set_default_timeout(12000)
    page.goto(url + ('?mods&small' if count == 100 else '?mods'))
    try:
        page.wait_for_function("document.querySelector('output').hidden")
        state = page.evaluate('modsStats()')
        assert state['count'] == count == state['matches'] and 5 < state['mounted'] <= 24, state
        assert page.evaluate('''() => {
            const canvas = document.querySelector('canvas');
            window.firstCanvas = canvas;
            return !isSecureContext && canvas.width === 780 && canvas.height === 1688 && !mapStats().frames;
        }''')
        page.screenshot(path=ROOT.parent / f'mods-{count}.png', scale='css')
        print('list cpu', cpu, 'ready', page.evaluate("performance.getEntriesByName('mods-ready')[0].startTime"),
              'MiB', page.evaluate('mapStats().wasmBytes / 1048576'), page.evaluate(TRACE, 'list'))
        assert not tiles, tiles[:2]
    except Exception:
        page.screenshot(path=ROOT.parent / 'mods-failed.png', scale='css')
        print('sheet failure', errors[:2], page.evaluate('window.modsStats?.()'))
        raise
    finally:
        page.close()
    assert not errors, errors[:2]


def rail(page):
    return page.screenshot(clip=dict(x=25, y=443, width=340, height=16), scale='css')


def check_slider(page, cdp):
    def pointer(kind, x, finger=1):
        page.evaluate(TRACE, [kind, finger, x, 451])

    writes = page.evaluate('modsStats().writes')
    touch(cdp, 'touchStart', (70, 451))
    touch(cdp, 'touchMove', (80, 310))
    touch(cdp, 'touchEnd')
    page.wait_for_function('modsStats().offset > 100')
    assert page.evaluate('modsStats().writes') == writes
    # Stop any fling before resetting the viewport.
    touch(cdp, 'touchStart', (10, 280))
    touch(cdp, 'touchCancel')
    page.mouse.move(100, 280)
    page.mouse.wheel(0, -8000)
    page.wait_for_function('modsStats().offset === 0')
    touch(cdp, 'touchStart', (70, 451))
    touch(cdp, 'touchMove', (220, 456))
    touch(cdp, 'touchMove', (320, 465))
    assert page.evaluate('modsStats().writes') == writes
    touch(cdp, 'touchEnd')
    page.wait_for_function('modsStats().values[3] === 88')
    assert page.evaluate('modsStats().writes') == writes + 1
    before = rail(page)
    for ending in ['pointercancel', 'lostpointercapture', 'pinch', 'pointerup']:
        pointer('pointerdown', 90)
        assert rail(page) == before
        pointer('pointermove', 175)
        assert rail(page) != before and page.evaluate('modsStats().writes') == writes + 1
        if ending == 'pinch':
            pointer('pointerdown', 245, 2)
            pointer('pointerup', 245, 2)
        elif ending != 'pointerup':
            pointer(ending, 175)
        if ending != 'pointerup':
            assert rail(page) == before, ending
        pointer('pointerup', 195)
        expected = writes + 1 + (ending == 'pointerup')
        assert page.evaluate('modsStats().writes') == expected and page.evaluate('modsStats().offset') == 0, ending
    page.wait_for_function('modsStats().values[3] === 50')
    print('slider scroll, preview, terminal position, cancel, capture loss and pinch passed')


def check_controls(browser, url):
    page = phone(browser)
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)[:350]))
    page.on('console', lambda msg: errors.append(msg.text[:320]) if msg.type == 'error' else None)
    page.set_default_timeout(6000)
    page.add_init_script('''
        const load = window.fetch;
        window.blocked = window.aborted = 0;
        window.fetch = function (url, options) {
          if (!window.hold || !String(url).includes('/tiles/')) return load.apply(this, arguments);
          ++blocked;
          return new Promise((_, reject) => options.signal.addEventListener('abort', () => {
            ++aborted;
            reject(new DOMException('aborted', 'AbortError'));
          }, {once: true}));
        };
    ''')
    page.goto(url + '?mods')
    tap = page.touchscreen.tap
    wait = page.wait_for_function
    link, replace, switch = (145, 33), (235, 33), (345, 34)
    search, section, group = (92, 89), (80, 144), (80, 191)
    toggle, press, apply = (340, 245), (313, 305), (332, 385)

    def state():
        return page.evaluate('modsStats()')

    def edit(value):
        tap(157, 385)
        page.keyboard.press('Control+a')
        page.keyboard.type(value)
        wait(f'modsStats().draft === "{value}"')

    def filter_last():
        page.keyboard.press('Control+a')
        page.keyboard.type('2000')
        wait('modsStats().matches === 1 && modsStats().lines === 3')
        page.keyboard.press('Control+a')
        page.keyboard.press('Backspace')
        wait('modsStats().matches === 2000')

    try:
        wait('window.modsStats?.()?.mounted > 0')
        wait("document.querySelector('output').hidden")
        page.evaluate('window.firstCanvas = document.querySelector("canvas"); true')
        tap(*group)
        wait('modsStats().lines === 2100')
        tap(*section)
        wait('modsStats().lines === 2015')
        tap(*section)
        wait('modsStats().lines === 2100')
        tap(*group)
        wait('modsStats().lines === 2120')
        tap(*search)
        cdp = page.context.new_cdp_session(page)
        cdp.send('Input.imeSetComposition', {'text': 'ちず', 'selectionStart': 2, 'selectionEnd': 2})
        wait('modsStats().query === "ちず"')
        cdp.send('Input.imeSetComposition', {'text': '地図', 'selectionStart': 2, 'selectionEnd': 2})
        wait('modsStats().query === "地図"')
        cdp.send('Input.insertText', {'text': '地図'})
        wait('modsStats().query === "地図" && !modsStats().matches')
        filter_last()
        tap(*toggle)
        wait('modsStats().pending === 1')
        tap(*press)
        tap(345, 500)
        page.mouse.click(195, 451)
        wait('modsStats().values[0] === 1 && modsStats().values[1] === 1 && modsStats().values[3] > 0 && modsStats().values[4] === 2')
        edit('37')
        tap(*apply)
        wait('modsStats().pending === 1')
        edit('91')
        wait('modsStats().values[2] === 37')
        assert state()['draft'] == '91'
        tap(*search)
        filter_last()
        tap(*apply)
        wait('modsStats().values[2] === 91')
        before = state()
        edit('42')
        tap(*apply)
        wait('modsStats().pending === 1')
        edit('63')
        tap(*apply)
        assert state()['values'][2] == 91 and state()['writes'] == before['writes'] + 2
        wait('modsStats().values[2] === 63')
        assert state()['replies'] == before['replies'] + 1
        print('folds, search, controls, delayed and superseded reports and remounted draft passed')
        check_slider(page, cdp)
        tap(*press)
        wait('modsStats().pending === 1')
        tap(*link)
        wait('!modsStats().online && !modsStats().pending')
        before = state()
        tap(*press)
        tap(*toggle)
        tap(*apply)
        assert before['writes'] == state()['writes']
        tap(*link)
        wait(f'modsStats().ticks >= {before["ticks"] + 2}')
        assert state()['values'] == before['values'] and before['replies'] == state()['replies']
        resting = rail(page)
        tap(*press)
        wait('modsStats().pending === 1')
        writes = state()['writes']
        touch(cdp, 'touchStart', (75, 451))
        touch(cdp, 'touchMove', (245, 451))
        assert rail(page) != resting and state()['writes'] == writes and state()['pending'] == 1
        page.mouse.click(*replace)
        wait('modsStats().edition === 1 && modsStats().mounted')
        touch(cdp, 'touchEnd')
        wait('modsStats().ticks >= 2')
        fresh = state()
        assert fresh['writes'] == writes and not fresh['replies'] and not fresh['draft'] and not any(fresh['values'])
        print('disconnect, reconnect and replacement with same IDs passed')
        tap(*toggle)
        wait('modsStats().values[0] === 1')
        tap(274, 384)
        wait('modsStats().draft === "1"')
        tap(*press)
        wait('modsStats().pending === 1')
        for _ in range(3):
            tap(*switch)
            wait('!modsStats() && mapStats().markers > 40 && !mapStats().pending && !mapStats().loading')
            tap(*switch)
            wait('modsStats()?.mounted > 0')
            assert page.evaluate('document.querySelectorAll("canvas").length === 1 && firstCanvas === document.querySelector("canvas")')
            assert state()['draft'] == '1' and state()['values'][:2] == [1, 0]
        page.route('**/map/tiles/4-7-7.jpg', lambda route: route.fulfill(body='invalid JPEG'), times=1)
        tap(*switch)
        wait("mapStats().failed && !document.querySelector('output').hidden")
        touch(cdp, 'touchStart', switch)
        touch(cdp, 'touchMove', (270, 140))
        touch(cdp, 'touchMove', (170, 310))
        touch(cdp, 'touchCancel')
        page.evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))')
        assert page.evaluate('mapStats().x === .5 && mapStats().y === .5')
        page.mouse.move(190, 420)
        page.mouse.wheel(0, 800)
        wait("!mapStats().failed && !mapStats().pending && document.querySelector('output').hidden")
        tap(*switch)
        wait("modsStats()?.mounted && document.querySelector('output').hidden")
        page.evaluate('window.hold = true')
        tap(*switch)
        wait('blocked === 4')
        tap(*switch)
        wait('aborted === 4 && modsStats()?.ticks >= 2')
        assert state()['values'][:2] == [1, 0]
        print('one canvas, retained values, cancelled write and 4 fetches, MiB', page.evaluate('mapStats().wasmBytes / 1048576'))
        edit('14')
        focused = page.evaluate(TRACE, 'list')
        page.keyboard.type('9')
        wait('modsStats().draft === "149"')
        assert state()['writes'] == 0
        print('focused editor retained, peak', focused['peak'])
    except Exception:
        page.screenshot(path=ROOT.parent / 'mods-failed.png', scale='css')
        print('controls failure', errors[:2], page.evaluate('window.modsStats?.()'), page.evaluate('window.mapStats?.()'))
        raise
    finally:
        page.close()
    assert not errors, errors[:2]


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
                check_controls(browser, url)
                for cpu in (1, 4):
                    for count in (100, 2000, 100, 2000):
                        measure_sheet(browser, url, cpu, count)
            if '--mods' not in argv:
                measure(browser, url, 1, False)
                measure(browser, url, 4, False)
                measure(browser, url, 1, True)
                check_retry(browser, url)
        finally:
            browser.close()
            server.shutdown()
