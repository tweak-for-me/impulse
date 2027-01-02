const forum = 'https://forum.example.org';
const code = 'https://code.example.org';

function topics(start) {
  const links = host({ kind: 'scan', url: `${forum}/list?start=${start}`, pattern: '(?is:<a class="topic"[^>]*>.*?</a>)' });
  const rows = [...links.matchAll(/href="([^"]+)">([^<]+)/g)].map(([, page, title]) => ({ title, page: forum + page }));
  return { rows, next: String(start + rows.length) };
}

function files(project) {
  const { tree } = JSON.parse(host({ kind: 'paths', url: `${code}/tree`, extensions: ['ct'] }));
  return { rows: tree.map(({ path, size }) => ({ name: path, url: `${project}/${path}`, size })) };
}

function main({ call }) {
  const { site, group, cursor } = call.input;
  try {
    if (site === 'forum') return topics(Number(cursor ?? 0));
    return group ? files(group) : { rows: [{ title: 'Demo', page: `${code}/demo` }] };
  } catch (error) {
    const wait = /HTTP 429 Retry-After: (\d+)/.exec(error.message);
    if (!wait) throw error;
    return { status: 'busy', retry_after: Number(wait[1]) };
  }
}
