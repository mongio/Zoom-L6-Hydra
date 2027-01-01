from emu import *
import struct
n=3400*48+512
A=0x809c5500
c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.midi(0x19,1,1,1); r.wait(1500); S=lambda n,i,v:r.midi(0x1f,1,3,n,i,v,ms=20); L=[]
def k(t,m=7):
    for _ in range(m): L.append((t,r.mem(A,80),r.mem(A+4*n,160))); r.wait(150)
k('ferma',2)
for d in (1,0,2,6): S(0,0,7); S(0,1,d); S(0,3,90); S(0,5,100); S(0,6,1); r.wait(300); k('param %d'%d); S(0,6,0); r.wait(400); k('dopo',1)
d=runx(r,'t139',c,s); print(d['error'],n)
for t,a,b in L: print(t,*[' '.join('%.3g'%x for x in struct.unpack('<%df'%(len(get(d,y)['bytes'])//4),bytes(get(d,y)['bytes']))[:w]) for y,w in((a,0),(b,20))])
