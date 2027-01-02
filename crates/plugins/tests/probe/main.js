function main({ call }) {
  const { message } = call.input;
  if (message.kind === 'work') {
    return { data: [message.input, host({ kind: 'http', url: 'https://index.example.org/' })] };
  }
  if (message.kind === 'done') return { state: message.data ?? message.error };
  switch (message.id ?? message.kind) {
    case 'exception': throw new Error('guest failure');
    case 'topics': return { state: Object.keys(call.input.topics) };
    case 'loop': while (true) {}
    case 'memory': return { state: new ArrayBuffer(80 * 1024 * 1024) };
    case 'authority': return { operations: [{ kind: 'set-setting', setting: 'banner', on: false }] };
    case 'save':
      host({ kind: 'storage-put', key: 'data', value: message.value });
      return { state: JSON.parse(host({ kind: 'asset', path: 'assets/words.json' })) };
    case 'network': return { state: host({ kind: 'http', url: 'https://index.example.org/' }) };
    case 'later': return { work: { id: 'fetch', input: message.value } };
    case 'tick':
    case 'read': return { state: host({ kind: 'storage-get', key: 'data' }) };
    case 'mount':
      host({ kind: 'storage-put', key: 'data', value: 42 });
      if (call.input.item === 'results') {
        host({ kind: 'http', url: 'https://index.example.org/' });
        return { results: [] };
      }
      return { again_seconds: 1 };
    case 'tree': return { view: { kind: 'column', key: 'root', children: Array.from({length: 2001}, (_, i) => ({kind: 'text', key: `k${i}`, text: 'x'})) } };
    default: return { state: message.id };
  }
}
