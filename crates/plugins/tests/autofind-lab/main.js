function main({ call }) {
  return call.input.observations.map(pin => ({
    kind: 'when', within: pin.within / 2, dwell_ms: pin.exact ? 500 : 3000
  }))
}
