from emu import *
import sys,struct
tag,O=sys.argv[1],int(sys.argv[2]); r=R(); r.wait(9000); r.usb(); r.wait(300); Q=[]
r.midi(0x19,1,1,O); r.wait(900)
if O: r.midi(0x19,2,0,0,500&127,500>>7); r.midi(0x19,2,0,1,80,0)
for n in range(8):
    r.midi(0x19,1,2 if n%2==0 else 1,O); r.wait(700)
    if O: r.midi(0x19,2,1,0,(250+n)&127,(250+n)>>7)
    s='abc'[n%3]; r.hold('scene-'+s,True); L=[]
    for k in range(7): r.wait(120); L.append((r.mem(0x800e6060,4),r.mem(0x804fb278,0xd8)))
    r.wait(1500); r.hold('scene-'+s,False); r.wait(600); Q.append((s,L,r.midi(0x10)))
d=r.run('t46_'+tag,'tests/emulator/fixtures/cards/l6y.toml',wall=3000)
for s,L,z in Q:
    o=[]
    for t,m in L:
        w=struct.unpack('<54I',bytes(get(d,m)['bytes'])); tk=int.from_bytes(bytes(get(d,t)['bytes']),'little')
        e=[w[i+1] for i in range(0,54,3) if w[i]==1000]; o.append((tk,e[0] if e else None))
    v=[x for x in o if x[1] is not None]
    print(tag,O,s,'scena',status(replies(d,z)[-1])['scene'],'orologio/tick %.2f'%((v[-1][1]-v[0][1])/(v[-1][0]-v[0][0])) if len(v)>1 else o)
