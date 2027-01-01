from emu import *
from t132 import lf
from t121 import orb
import random; random.seed(sys.argv[1]+'v')
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
wslot(r,3,0,2,'UNO A.WAV',49,1,0,0,100); r.midi(0x1b,0,1); r.midi(0x19,1,1,1)
btn=['mode.eq-high','mode.eq-high','mode.aux1','mode.aux1','mode.aux1']+['mode.pan','mode.efx','mode.aux1','mode.freq','mode.low','mode.level','channel.1.mute','channel.3.mute','channel.6.mute','scene-a','scene-b','tap','tap','sound-pad-1','efx-type','play']
for n in range(170):
    k=random.random()
    if k<.4: r.press(random.choice(btn),random.choice((40,60,60,500,1300)))
    elif k<.6: r.enc(random.randrange(1,7),random.choice((-12,-2,-1,1,2,12)))
    elif k<.80: r.midi(0x1f,*random.choice(([1,3,random.randrange(6),random.randrange(7),random.randrange(128)],[1,3,random.randrange(6),6,1],[1,3,random.randrange(6),0,random.randrange(10)],[1,3,random.randrange(6),1,random.randrange(11)],[1,random.randrange(5),random.randrange(8),random.randrange(9),random.randrange(128)],[2,random.randrange(5),random.randrange(5)],[3,random.randrange(128),random.randrange(128)],[4,random.randrange(4)],[random.randrange(128) for _ in range(random.randrange(6))])),ms=30)
    elif k<.93: r.midi(0x1e,*random.choice(([7,9],[0,1],[0,1],[8,random.randrange(8),random.randrange(128)],[1,random.randrange(6),1,0],[1,random.randrange(6),0,64+50],[2,random.randrange(4)],[4,random.randrange(6),random.randrange(2)])),ms=30)
    elif k<.945: r.midi(0x1b,0,random.randrange(2),ms=30)
    elif k<.96: r.midi(0x11,0,random.randrange(2),ms=30)
    else: r.midi(random.choice((0x1d,0x1e)),0,random.randrange(2),ms=30)
r.wait(1500); q.append(('vivo',r.midi(0x1f,ms=800),lf)); q.append(('st',r.midi(0x10,ms=1000),status)); h=r.heap(); z=r.mem(0x20010a48,16)
d=r.run('t141_'+sys.argv[1],'tests/emulator/fixtures/cards/l6y.toml',wall=2400); print(d['error']); pr(d,q); print(get(d,h)['heap'],bytes(get(d,z)['bytes']).hex())
