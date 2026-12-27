from emu import *
import random; random.seed(6)
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
btn=['scene-a','scene-b','scene-c','sound-pad-1','sound-pad-2','sound-pad-3','sound-pad-4','mode.aux1','mode.aux2','mode.pan','mode.efx','channel.1.mute','channel.4.mute','efx-type']
F=[['UNO A.WAV','UNO B.WAV','VECCHIO.WAV','X'*64+'Z'],['DUE A.WAV','DUE B.WAV'],['TRE.WAV'],['QUATTRO.WAV','NO.WAV']]
for n in range(330):
    k=random.random()
    if k<.35: r.press(random.choice(btn),random.choice((40,60,120,1200)))
    elif k<.6:
        p=random.randrange(4); wslot(r,random.randrange(4),p,random.randrange(3),random.choice(F[p]),random.randrange(60),random.randrange(4),random.choice((0,20,300)),random.choice((0,50,400)),random.randrange(101),ms=30)
    elif k<.68: r.midi(0x11,random.randrange(3),random.randrange(3),ms=20)
    elif k<.76: r.enc(random.randrange(1,7),random.choice((-20,-3,4,25)))
    elif k<.84: r.midi(0x15,random.randrange(5),random.randrange(2),ms=20)
    elif k<.9: r.midi(0x17,random.randrange(8),random.randrange(3),random.randrange(128),ms=20)
    else: r.midi(0,raw=[0xf0,0x52,0,0,0x4d]+[random.randrange(128) for _ in range(random.choice((0,1,2,5,60,240,300)))]+[0xf7],ms=20)
r.wait(1500); q.append(('vivo',r.midi(0x10,ms=1500),status)); a=r.mem(0x800e6060,4,'tick'); r.wait(500); b=r.mem(0x800e6060,4,'tick'); h=r.heap()
r.press('scene-a'); r.wait(1000); q.append(('ancora vivo',r.midi(0x10,ms=800),status))
d=r.run('t12','tests/emulator/fixtures/cards/l6x.toml',wall=3000); print(d['error']); pr(d,q)
t=[int.from_bytes(bytes(get(d,x)['bytes']),'little') for x in(a,b)]; print('tick',t,get(d,h)['heap'])
