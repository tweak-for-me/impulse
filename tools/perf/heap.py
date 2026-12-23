"""Live blocks of a `.heap` dump by owner: heap.py <exe> <dump> [<dump to subtract>]. Needs llvm-symbolizer and the PDB."""
import collections, os, re, subprocess, sys

exe, dump, *older = sys.argv[1:]
SKIP = re.compile(r'^(alloc|core|std|hashbrown|<?&?mut|smallvec|__rust|impulse::audit|<alloc|<core|<std|<hashbrown|<smallvec|\?\?|_RNv|taffy::util::sys)')

def read(path):
    total = collections.Counter()
    for line in open(path):
        size, *stack = line.split()
        total[tuple(stack)] += int(size)
    return total

now = read(dump)
for stack, size in (read(older[0]) if older else {}).items():
    now[stack] -= size
now = {stack: size for stack, size in now.items() if size > 0}
offsets = sorted({at for stack in now for at in stack})
# A return address is past its call.
asked = ''.join(f'{int(at, 16) - 1:#x}\n' for at in offsets)
text = subprocess.run(['llvm-symbolizer', f'--obj={exe}', '--relative-address', '--demangle', '--inlines'], input=asked, capture_output=True, text=True).stdout
names = {at: [(a, b) for a, b in zip(*[iter(block.splitlines())] * 2)] for at, block in zip(offsets, text.split('\n\n'))}
by = collections.Counter()
for stack, size in now.items():
    ours = [f'{name} ({"/".join(where.split("/")[-2:])})' for at in stack for name, where in names.get(at, []) if not SKIP.match(name)]
    by['\n      < '.join(ours[:int(os.environ.get('DEEP', 7))])] += size
print(f'{sum(by.values()) / 1048576:.2f} MB in blocks of 16 KB and more')
for stack, size in by.most_common(22):
    print(f'{size / 1048576:6.2f} MB  {stack}')
