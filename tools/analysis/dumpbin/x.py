"""x.py RVA... : functions with a rel32 (call/jmp/lea) to RVA, plus 8-byte pointers to it in data."""
import sys,struct
from d import raw,secs,func,nat,BASE
va,vs,rp,rs,_=[s for s in secs if s[4]=='.text'][0]
def xrefs(targets):
    T=set(targets); out={t:{} for t in T}; b=raw[rp:rp+rs]
    for o in range(4):
        m=memoryview(b[o:o+(len(b)-o)//4*4]).cast('i'); k=o+va+4
        for i,v in enumerate(m):
            if v+k in T:
                a=k-4; op=b[a-va-1]; f=func(a)[0]
                out[v+k].setdefault(f,[]).append((hex(a),{0xe8:'call',0xe9:'jmp'}.get(op,'ref')))
            k+=4
    return out
def ptrs(t):
    p=struct.pack('<Q',BASE+t); r=[]; i=raw.find(p)
    while i>=0:
        for va2,vs2,rp2,rs2,n in secs:
            if rp2<=i<rp2+rs2: r.append((n,hex(i-rp2+va2)))
        i=raw.find(p,i+1)
    return r
def show(v,x):
    print(f'## {v:#x} {nat.get(v,"")}: {len(x)} functions; ptrs {ptrs(v)[:6]}')
    for f,l in sorted(x.items())[:50]: print('  ',hex(f),nat.get(f,''),l[:3])
if __name__=='__main__':
    t=[int(a,16) for a in sys.argv[1:]]
    X=xrefs(t)
    for v in t: show(v,X[v])
