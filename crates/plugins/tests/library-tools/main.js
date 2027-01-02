function main({ call }) {
  const { item, message, topics, state } = call.input;
  const { games, game, settings } = topics;
  const favorite = game => ({ operations: [{ kind: 'set-favorite', game, on: true }] });
  const banner = on => ({ operations: [{ kind: 'set-setting', setting: 'banner', on }] });
  const initial = name => Array.from(name.trim())[0]?.toUpperCase() ?? '';
  switch (item) {
    case 'index': {
      const counts = Object.create(null);
      for (const row of games) {
        const key = initial(row.name);
        if (/^[A-Z]$/.test(key)) counts[key] = (counts[key] ?? 0) + 1;
      }
      host({ kind: 'storage-put', key: 'initials', value: counts });
      return { again_seconds: 3600 };
    }
    case 'neighbors': {
      const key = initial(game.name);
      const count = games.reduce((total, row) => total + (initial(row.name) === key), 0);
      return { view: { kind: 'text', key: 'count', text: `Titles starting with ${key}: ${count}` } };
    }
    case 'favorites': {
      if (message.kind === 'press' && state?.includes(message.id)) return favorite(Number(message.id));
      const results = games.filter(row => !row.favorite).slice(0, 100).map(row => ({
        id: String(row.game), title: `Favorite ${row.name.slice(0, 36)}`
      }));
      return { results, state: results.map(row => row.id) };
    }
    case 'favorite': return game ? favorite(game.game) : {};
    case 'banner': return banner(!settings.banner);
    case 'options':
      if (message.kind === 'action') return banner(message.value);
      return { view: { kind: 'toggle', key: 'banner', label: 'Game banner', action: 'banner', value: { path: 'settings.banner' } } };
    case 'details': return { view: { kind: 'text', key: 'mods', text: { path: 'game.mods' } } };
    default: return { view: { kind: 'text', key: 'game', text: { path: 'game.name' } } };
  }
}
