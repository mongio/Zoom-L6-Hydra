# LFO 0.12: ogni destinazione letta nei guadagni; tutto torna com'era.
from emu import *
import struct
BB=0x20010a48; c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300)
X=lambda *a:r.midi(0x1f,*a,ms=30); S=lambda n,i,v:X(1,3,n,i,v)
for m,n in (('level',60),('efx',70),('aux1',70),('aux2',50)):
    r.press('mode.'+m); r.wait(200)
    for ch in (1,3):
        for _ in range(3): r.enc(ch,20)
    r.wait(300)
r.midi(0x11,0,1); r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.wait(2500)
def look(): return dict(g=r.mem(BB+0x5e34,160),e=r.mem(BB+0x60f4,80),h=r.mem(BB+0x5ac8,96),m=r.mem(BB+0x5bb8,160),l=r.mem(BB+0x5d48,96))
base=look(); L=[]
S(0,3,100); S(0,5,100)

ST=r.midi(0x10,ms=200)
def go(n,ch,d,extra=()):
    S(0,0,ch); S(0,1,d)
    for a in extra: r.midi(*a,ms=30)
    r.wait(400); b=look(); S(0,6,1); r.wait(300); a=[]
    for _ in range(6): r.wait(90); a.append(look())
    S(0,6,0); r.wait(500); L.append((n,ch,b,a,look()))
go('EFX',2,4); go('GIRO',0,6); go('AUX2 stereo = posizione',0,3)
r.wait(200); EF=[]
r.midi(0x19,1,1,1); r.wait(500)
d=runx(r,'t135',c,s)

F=lambda n:struct.unpack('<%df'%(len(get(d,n)['bytes'])//4),bytes(get(d,n)['bytes']))
print(d['error'])
for n,ch,b,a,z in L:
    print(n,ch+1)
    for k in ('g','e'):
        B=F(b[k]); A=[F(x[k]) for x in a]; Z=F(z[k])
        for i in range(len(B)):
            v=[x[i] for x in A]
            if max(v)-min(v)>1e-3: print('  ',(['L','R','aux1','aux2'][i//10]+str(i%10)) if k=='g' else 'efx%d.%d'%(i//2,i%2),'fermo %.3f'%B[i],['%.3f'%x for x in v],'dopo %.3f'%Z[i])
