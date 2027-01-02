import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'

const beside = (name) => new URL(name, import.meta.url)
const engine = await WebAssembly.compile(await readFile(beside('engine.wasm')))
const fixture = await readFile(beside('fixture.js'), 'utf8')

const TEXT = 'quote " slash \\ line \n nul \0 separator \u2028 é 漢字 😀'

/** One call in a fresh instance, as Impulse makes it; `answer` plays the host: a string, bytes or `{ error }`. */
function call(input, answer = () => '') {
  const requests = []
  const lines = []
  let pending
  const view = (at, length) => new Uint8Array(instance.exports.memory.buffer, at, length)
  const text = (at, length) => new TextDecoder('utf-8', { fatal: true }).decode(view(at, length))
  const instance = new WebAssembly.Instance(engine, {
    impulse: {
      host(at, length) {
        requests.push(JSON.parse(text(at, length)))
        const reply = answer(requests.at(-1))
        pending = Buffer.from(reply.error ? JSON.stringify(reply) : reply)
        return BigInt(reply.error ? -pending.length : pending.length)
      },
      take: (into) => view(into, pending.length).set(pending),
      log: (at, length) => lines.push(text(at, length)),
    },
  })
  const at = instance.exports.impulse_alloc(input.length)
  view(at, input.length).set(input)
  const packed = BigInt.asUintN(64, instance.exports.impulse_call(at, input.length))
  const reply = JSON.parse(text(Number(packed >> 32n), Number(packed & 0xffffffffn)))
  return { reply, requests, lines }
}

const run = (script, request, answer) => call(Buffer.from(`${script}\0${JSON.stringify(request)}`), answer)

function fault(script) {
  const { reply } = run(script, {})
  assert.deepEqual(Object.keys(reply), ['error'])
  assert.deepEqual(Object.keys(reply.error), ['kind', 'message'])
  assert.equal(reply.error.kind, 'internal')
  assert.ok(Buffer.byteLength(reply.error.message) <= 1100)
  return reply.error.message
}

test('the module imports impulse alone and speaks api 2', () => {
  const imports = WebAssembly.Module.imports(engine)
  assert.ok(imports.every(({ module, kind }) => module === 'impulse' && kind === 'function'))
  assert.deepEqual(imports.map(({ name }) => name).sort(), ['host', 'log', 'take'])

  const exports = WebAssembly.Module.exports(engine).map(({ name }) => name)
  for (const name of ['memory', 'impulse_api', 'impulse_alloc', 'impulse_call']) assert.ok(exports.includes(name), name)

  const unused = () => assert.fail('impulse_api called the host')
  const { exports: abi } = new WebAssembly.Instance(engine, { impulse: { host: unused, take: unused, log: unused } })
  assert.equal(abi.impulse_api(), 2)
})

test('text crosses every border unchanged', () => {
  assert.deepEqual(run(fixture, { call: 'echo', value: { [TEXT]: TEXT } }).reply, { ok: { [TEXT]: TEXT } })

  const { reply, requests } = run(fixture, { call: 'host', request: { url: TEXT } }, () => TEXT)
  assert.deepEqual(reply, { ok: TEXT })
  assert.deepEqual(requests, [{ url: TEXT }])

  assert.deepEqual(run(fixture, { call: 'log', lines: [TEXT, 7] }).lines, [TEXT, '7'])
  assert.deepEqual(run(`function main() { return ${JSON.stringify(TEXT)} }`, {}).reply, { ok: TEXT })
})

test('a string cut inside an emoji costs one character, not the reply', () => {
  const { reply, requests } = run(`function main() { return '\\\\ud83d' + host({ url: '😀'.slice(0, 1) }) + '😀'.slice(1) }`, {})
  assert.deepEqual(requests, [{ url: '\ufffd' }])
  assert.deepEqual(reply, { ok: '\\ud83d\ufffd' })
})

test('megabytes of text and bytes come through whole', () => {
  const page = 'é漢😀 '.repeat(200_000)
  assert.equal(run(fixture, { call: 'host', request: {} }, () => page).reply.ok, page)

  const body = Buffer.alloc(8 << 20, 1)
  body[body.length - 1] = 255
  assert.deepEqual(run(fixture, { call: 'bytes', request: {} }, () => body).reply, {
    ok: { typed: true, length: body.length, first: 1, last: 255 },
  })
})

test('an empty answer is an empty string and no bytes', () => {
  assert.deepEqual(run(fixture, { call: 'host', request: {} }).reply, { ok: '' })
  assert.deepEqual(run(fixture, { call: 'bytes', request: {} }).reply, { ok: { typed: true, length: 0 } })
})

test("a script catches the host's error with its kind", () => {
  const error = { kind: 'network', message: TEXT }
  for (const by of ['host', 'bytes'])
    assert.deepEqual(run(fixture, { call: 'caught', by, request: {} }, () => ({ error })).reply, { ok: { error: true, ...error } })
})

test('a request JSON cannot hold never reaches the host', () => {
  const { reply, requests } = run('function main() { return host() }', {})
  assert.match(reply.error.message, /^TypeError: JSON cannot hold this value/)
  assert.deepEqual(requests, [])
})

test('no result is null', () => {
  assert.deepEqual(run('function main() {}', {}).reply, { ok: null })
  assert.deepEqual(run('function main() { return main }', {}).reply, { ok: null })
})

test('a failure is one internal error that says why', () => {
  assert.match(fault('function main( {'), /^SyntaxError: .*plugin\.js:1/)
  assert.match(fault('const main = () => 1'), /no function main/)
  assert.match(fault('async function main() {}'), /promise/)
  assert.match(fault('function main() { throw new Error("no such game") }'), /^Error: no such game .*main \(plugin\.js:1/)
  assert.match(fault('function main() { return 1n }'), /BigInt/i)
  assert.match(fault('function main() { throw null }'), /^null was thrown/)
  assert.match(fault('function main() { throw { toString() { throw 1 } } }'), /has no text/)
  assert.match(call(Buffer.from('function main() {}')).reply.error.message, /no NUL/)
})

test('only the approved script runs', () => {
  for (const code of ['eval("1")', '(0, eval)("1")', 'new Function("return 1")()', '(async () => {}).constructor("1")'])
    assert.match(fault(`function main() { return ${code} }`), /eval is not supported/, code)
})

test('a runaway script is refused', () => {
  assert.match(fault('function main(n) { return main(n) + 1 }'), /^RangeError/)
  assert.match(fault('function main() { const kept = []; for (;;) kept.push(new Uint8Array(1 << 20)) }'), /memory/)
})

test('a long message is cut between characters, on one line', () => {
  const message = fault(`function main() { throw new Error('"\\\\\\n' + '😀'.repeat(1000)) }`)
  assert.match(message, /^Error: "\\ 😀+ /u)
  assert.doesNotMatch(message, /[\n\ufffd]/)
})

test('the clock stands still and chance repeats', () => {
  const script = 'function main() { return [Date.now(), Math.random()] }'
  const { ok } = run(script, {}).reply
  assert.equal(ok[0], 0)
  assert.deepEqual(run(script, {}).reply.ok, ok)
})
