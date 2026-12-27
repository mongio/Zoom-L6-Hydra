from emu import *
import struct,numpy as np
r=R(); r.wait(9000); r.usb(); r.wait(300); N=[]
wslot(r,3,0,2,'UNO A.WAV',49,1,0,0,100)
def st(t): N.append((t,r.mem(0x8042a190,0x24),r.midi(0x19),r.snap(),r.mem(0x20010a48+0x29b8,512)))
r.press('sound-pad-1'); r.wait(500); st('Hall')
for i in range(9): r.press('efx-type',120); r.wait(1500); st(f'SEL {i+1}')
h=r.heap(); 
d=r.run('t31','tests/emulator/fixtures/cards/l6y.toml'); print(d['error'])
for t,c,m,s,b in N:
    cb=bytes(get(d,c)['bytes']); led=get(d,s)['indicator_levels']; x=np.array(struct.unpack('<128f',bytes(get(d,b)['bytes'])))/2**31
    e=[efx(x) for x in replies(d,m)]
    print(t,'cb',cb[8:12][::-1].hex(),{k:e[0][k] for k in('tipo','nostri')} if e else None,'spie',[led[0][12],led[1][13],led[1][12],led[2][13],led[2][12]],'bus L %.3f R %.3f'%(abs(x[:64]).max(),abs(x[64:]).max()))
print(e[0] if e else '',get(d,h)['heap'])
