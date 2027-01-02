const calls = {
  echo: ({ value }) => value,
  host: ({ request }) => host(request),
  bytes: ({ request }) => {
    const body = bytes(request)
    return { typed: body instanceof Uint8Array, length: body.length, first: body[0], last: body.at(-1) }
  },
  caught: ({ by, request }) => {
    try {
      globalThis[by](request)
    } catch (error) {
      return { error: error instanceof Error, kind: error.kind, message: error.message }
    }
  },
  log: ({ lines }) => lines.forEach((line) => log(line)),
}

function main(request) {
  return calls[request.call](request)
}
