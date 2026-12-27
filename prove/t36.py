from emu import *
import struct
r=R(); r.wait(9000); r.usb(); r.wait(300); N=[]
for k,o in ((2,1),(3,0)):
    r.midi(0x19,1,k,o); r.wait(900); T=[]
    for _ in range(6): r.press('tap',60); T.append(r.mem(0x800e5bf4,0x18)); r.wait(340)
    r.wait(300); N.append((k,r.midi(0x19),r.mem(0x8032dea8,0x28),T))
d=r.run('t36','tests/emulator/fixtures/cards/l6y.toml')
for k,m,c,T in N: print(k,[efx(x)['SC'][0] for x in replies(d,m)],struct.unpack('<20h',bytes(get(d,c)['bytes'])),[struct.unpack('<BBHHH4I',bytes(get(d,t)['bytes'])) for t in T])
