from emu import *
from t121 import orb
import random; random.seed(sys.argv[1])
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
wslot(r,3,0,2,'UNO A.WAV',49,1,0,0,100); r.midi(0x1e,7,1); r.midi(0x1e,0,1)
btn=['mode.pan','mode.efx','mode.aux1','mode.aux2','mode.eq-high','mode.mid','mode.low','mode.freq','mode.level','channel.1.mute','channel.3.mute','channel.6.mute','scene-a','scene-b','scene-c','tap','play','sound-pad-1','efx-type']
for n in range(170):
    k=random.random()
    if k<.4: r.press(random.choice(btn),random.choice((40,60,60,500,1300)))
    elif k<.65: r.enc(random.randrange(1,7),random.choice((-12,-2,-1,1,2,12)))
    elif k<.9: r.midi(0x1e,*random.choice(([0,1],[0,1],[1,random.randrange(7),random.randrange(9),random.randrange(128)],[1,random.randrange(6),0,random.randrange(100,128)],[2,random.randrange(4)],[3],[4,random.randrange(7),random.randrange(2)],[5,random.randrange(6),random.randrange(128),random.randrange(128)],[6,random.randrange(5),random.randrange(40)],[7,random.randrange(9)],[random.randrange(128) for _ in range(random.randrange(6))])),ms=30)
    else: r.midi(random.choice((0x1b,0x1d)),*random.choice(([0,1],[0,0],[1,random.randrange(6),random.randrange(128),1])),ms=30)
r.wait(1500); q.append(('vivo',r.midi(0x1e,ms=800),orb)); q.append(('st',r.midi(0x10,ms=1000),status)); h=r.heap(); z=r.mem(0x20010a48,16)
d=r.run('t123_'+sys.argv[1],'tests/emulator/fixtures/cards/l6y.toml',wall=2400); print(d['error']); pr(d,q); print(get(d,h)['heap'],bytes(get(d,z)['bytes']).hex())
