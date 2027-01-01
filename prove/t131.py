# LFO 0.12: ogni destinazione letta nei guadagni; tutto torna com'era.
from emu import *
import struct
BB=0x20010a48; c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300)
X=lambda *a:r.midi(0x1f,*a,ms=30); S=lambda n,i,v:X(1,3,n,i,v)
for m,n in (('level',60),('efx',70),('aux1',70),('aux2',50)):
    r.press('mode.'+m); r.wait(200)
    for ch in (1,3): r.enc(ch,n//2)
    r.wait(300)
r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.wait(2500)
def look(): return dict(g=r.mem(BB+0x5e34,160),e=r.mem(BB+0x60f4,80),h=r.mem(BB+0x5ac8,96),m=r.mem(BB+0x5bb8,160),l=r.mem(BB+0x5d48,96))
base=look(); L=[]
S(0,3,100); S(0,5,100)
names=['PAN','LEVEL','AUX1','AUX2','EFX','FILTRO','GIRO','FREQ','MID','HIGH','LOW']
for ch in (0,2):
    S(0,0,ch)
    for d in range(11):
        if d in(5,6): continue
        S(0,1,d); S(0,6,1); r.wait(300); a=[]
        for _ in range(5): r.wait(70); a.append(look())
        S(0,6,0); r.wait(400); L.append((ch,names[d],a,look()))
r.wait(3000); h=r.heap()
d=runx(r,'t131',c,s); print(d['error'],get(d,h)['heap'])
F=lambda n:struct.unpack('<%df'%(len(get(d,n)['bytes'])//4),bytes(get(d,n)['bytes']))
B0={k:F(v) for k,v in base.items()}
def lab(k,i):
    if k=='g': return ['L','R','aux1','aux2'][i//10]+str(i%10)
    if k=='e': return 'efx'+str(i//2)
    return k+('%d.%d'%((i//6,i%6) if k!='m' else (i//10,i%10)))
for ch,n,a,z in L:
    o={}
    for x in a:
        for k in x:
            for i,v in enumerate(F(x[k])):
                if abs(v-B0[k][i])>1e-4*max(1,abs(B0[k][i])): o.setdefault(lab(k,i),[]).append(round(v,3))
    back=max(abs(v-B0[k][i]) for k in z for i,v in enumerate(F(z[k])))
    print('canale',ch+1,n,'| torna',back<1e-4,round(back,5),'|',{k:v for k,v in list(o.items())[:6]})
