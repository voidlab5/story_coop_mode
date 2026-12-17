"""d.py RVA|NAME... [-d DEPTH] [-n MAX]  : disassemble functions of the 1.0.2.1 image with dumpbin, naming natives."""
import sys,struct,subprocess,json,re,bisect,glob,os
IMG=r"H:\Downloads\Larp\cache\images\larp-image-b99f876b74d4a77f.dll"
NAT=r"C:\Users\Rasputkin\Downloads\larp-v1.4-rc.1\radio-mod\share\GTA6-Radio-Stations\files\vise\profiles\natives.1.0.2.1.json"
DB=glob.glob(r"C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe")[0]
BASE=0x140000000
raw=open(IMG,'rb').read()
pe=struct.unpack_from('<I',raw,0x3c)[0]; ns=struct.unpack_from('<H',raw,pe+6)[0]; so=struct.unpack_from('<H',raw,pe+20)[0]
secs=[]
for i in range(ns):
    o=pe+24+so+40*i
    n=raw[o:o+8].rstrip(b'\0').decode(); vs,va,rs,rp=struct.unpack_from('<IIII',raw,o+8); secs.append((va,max(vs,rs),rp,rs,n))
def off(r):
    for va,vs,rp,rs,n in secs:
        if va<=r<va+vs and r-va<rs: return rp+r-va
def rd(r,n):
    o=off(r); return raw[o:o+n] if o is not None else None
pd=struct.unpack_from('<II',raw,pe+24+112+8*3)
b=rd(pd[0],pd[1]); funcs=sorted((x,y) for x,y,_ in struct.iter_unpack('<III',b[:len(b)//12*12]) if x and y>x)
starts=[f[0] for f in funcs]
def func(r):
    i=bisect.bisect_right(starts,r)-1
    if i>=0 and funcs[i][0]<=r<funcs[i][1]: return funcs[i]
    nx=starts[i+1] if i+1<len(starts) else r+0x100
    return (r,min(nx,r+0x200))
nat={int(n['rva'],16):n['name'] for n in json.load(open(NAT,encoding='utf-8'))['natives'] if n.get('rva')}
byname={v.split('::')[1]:k for k,v in nat.items()}
def dis(r,mx=400):
    s,e=func(r)
    t=subprocess.run([DB,'/nologo','/disasm:nobytes',f'/range:{BASE+s:#x},{BASE+e-1:#x}',IMG],capture_output=True,text=True).stdout
    calls=[];out=[]
    for l in t.splitlines():
        m=re.match(r'\s+([0-9A-F]{16}): (.*)',l)
        if not m: continue
        a=int(m[1],16)-BASE; ins=m[2]; note=''
        for h in re.findall(r'\b(00000001[4][0-9A-F]{7})h?',ins):
            v=int(h,16)-BASE
            if v in nat: note+=f' <{nat[v]}>'
            elif re.match(r'(call|jmp)',ins):
                if not s<=v<e: calls.append(v); note+=f' fn {v:#x}'
            else:
                d=rd(v,48); 
                if d and re.match(rb'[ -~]{4,}\0',d): note+=' "'+d.split(b'\0')[0].decode()+'"'
        out.append(f'{a:08x} {ins.replace("00000001","")}{note}')
        if len(out)>=mx: out.append('...'); break
    print(f'=== {s:#x}..{e:#x} {nat.get(s,"")}'); print('\n'.join(out)); return calls
if __name__=='__main__':
    a=sys.argv[1:]; depth=0; mx=400; t=[]
    while a:
        x=a.pop(0)
        if x=='-d': depth=int(a.pop(0))
        elif x=='-n': mx=int(a.pop(0))
        else: t.append(int(x,16) if x.startswith('0x') else byname[x])
    seen={0x4b40,0x4d9dab0}
    def go(r,d):
        if r in seen: return
        seen.add(r); c=dis(r,mx)
        if d>0:
            for v in c: go(v,d-1)
    for r in t: go(r,depth)
