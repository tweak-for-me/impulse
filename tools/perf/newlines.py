"""newlines.py <old rev> <new rev> <path>...: the lines of the new tree that the old one had nowhere (moves and re-indents left out)."""
import subprocess, sys, re
old, new, paths = sys.argv[1], sys.argv[2], sys.argv[3:]
git = lambda *a: subprocess.run(['git', *a], capture_output=True, text=True, errors='replace').stdout
def files(rev, roots): return [f for f in git('ls-tree', '-r', '--name-only', rev, *roots).splitlines() if f.endswith('.rs')]
root = {p.split('/')[0] + '/' + p.split('/')[1] if '/' in p else p for p in paths}
known = set()
for f in files(old, ['crates']):
    for l in git('show', f'{old}:{f}').splitlines(): known.add(re.sub(r'\s+', '', l))
for f in files(new, paths):
    if f.endswith('tests.rs') or '/tests/' in f: continue
    text = git('show', f'{new}:{f}').splitlines()
    out, last, test = [], -5, False
    for n, l in enumerate(text, 1):
        if l.startswith('#[cfg(test)]'): break
        key = re.sub(r'\s+', '', l)
        if not key or key in known or key.startswith('use') or len(key) < 4: continue
        if n > last + 1: out.append('   ...')
        out.append(f'{n:4} {l}'); last = n
    if out: print(f'##### {f} ({sum(not o.startswith("   ...") for o in out)} new of {len(text)})'); print('\n'.join(out))
