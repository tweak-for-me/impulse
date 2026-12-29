# smaps.py <seconds>: which mappings of the demo's game grow.
import sys,time,subprocess,re,collections
def game():
    for l in subprocess.run(['ps','-eo','pid,args'],capture_output=True,text=True).stdout.splitlines():
        if 'demo.exe' in l and ' pick ' in l and 'pw.sh' not in l and 'timeout' not in l and 'stress' not in l:
            pid=int(l.split()[0])
            if 'python' not in l and int(open(f'/proc/{pid}/statm').read().split()[1])>20000: return pid
def look(pid):
    out={}; cur=None
    for l in open(f'/proc/{pid}/smaps'):
        m=re.match(r'^([0-9a-f]+)-([0-9a-f]+) (\S+) \S+ \S+ \S+\s*(.*)$',l)
        if m: cur=(m[1],m[3],m[4].strip() or 'anon'); out[cur]=[0,(int(m[2],16)-int(m[1],16))//1024]
        elif l.startswith('Rss:'): out[cur][0]=int(l.split()[1])
    return out
pid=game(); print('pid',pid)
a=look(pid); time.sleep(float(sys.argv[1])); b=look(pid)
rows=[(b[k][0]-a.get(k,[0,0])[0],k,a.get(k),b[k]) for k in b]
rows+=[(-a[k][0],k,a[k],None) for k in a if k not in b]
print('total',sum(v[0] for v in a.values()),'->',sum(v[0] for v in b.values()))
for r in sorted(rows,key=lambda r:-abs(r[0]))[:12]:
    if r[0]: print(r)
