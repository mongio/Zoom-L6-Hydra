from emu import *
import struct,numpy as np
c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); X=lambda *a:r.midi(0x1e,*a,ms=30)
r.midi(0x19,1,0,0); r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.wait(2500)
for n in range(6): X(1,n,7,0)
X(1,5,1,4); X(1,5,0,64+45); X(1,5,3,90); X(1,5,2,127); L=[]
def b(t): L.append((t,[r.mem(0x20010a48+0x29b8,256) for _ in range(12)]))
b('prima'); X(1,5,7,1); X(0,1); r.wait(2000); b('lancio'); X(0,0); r.wait(9000); b('fermo')
d=runx(r,'t124',c,s)
for t,m in L: print(t,['%.3f'%(np.abs(np.frombuffer(bytes(get(d,x)['bytes']),'<f4')).max()/2**31) for x in m])
