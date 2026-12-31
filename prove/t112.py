# 0.10: FREQ tenuto piu' volte; TAP troppo vicini; comandi a caso con i filtri; registrazione.
from emu import *
import random; random.seed(sys.argv[2]); V=sys.argv[1]
def flt(b): b=b[2:]; return dict(on=b[0],w=b[1:4].hex(),k=[(b[4+2*i],b[5+2*i]) for i in range(6)])
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
F=lambda t,*a:q.append((t,r.midi(0x1d,*a,ms=120),flt))
for n in range(6):
    r.press('mode.pan'); r.wait(200); r.press('mode.freq',1000); r.wait(400); F(f'giro {n}')
r.press('mode.freq',300); r.wait(300); F('breve')
r.midi(0x19,1,1,1); r.wait(500)
def tap(gap,n=4):
    for _ in range(n): r.press('tap',70); r.wait(gap-70)
tap(500); r.wait(300); q.append(('tap 500',r.midi(0x19),efx)); tap(110,6); r.wait(300); q.append(('tap 110',r.midi(0x19),efx)); r.wait(2500); tap(600); r.wait(300); q.append(('tap 600',r.midi(0x19),efx))
if V!='noocto': r.midi(0x1b,0,1)
btn=['mode.freq']*4+['mode.pan','mode.level','mode.eq-high','channel.1.mute','channel.4.mute','channel.6.mute','scene-a','scene-b','tap','sound-pad-1']
for n in range(130):
    k=random.random()
    if k<.4: r.press(random.choice(btn),random.choice((40,60,60,60) if V=='nofil' else (40,60,900,1300)))
    elif k<.7: r.enc(random.randrange(1,7),random.choice((-12,-2,-1,1,2,12)))
    else: r.midi(0x1d,*random.choice(([0,0 if V=='nofil' else 1],[1,random.randrange(7),random.randrange(128),random.randrange(2)],[2,random.randrange(4),random.randrange(4)],[3,random.randrange(2)],[random.randrange(128) for _ in range(random.randrange(6))])),ms=30)
r.wait(1500); F('vivo'); q.append(('st',r.midi(0x10,ms=1000),status)); h=r.heap(); z=r.mem(0x20010a48,16)
d=r.run('t112'+V+sys.argv[2],'tests/emulator/fixtures/cards/l6y.toml',wall=2400); print(d['error']); pr(d,q); print(get(d,h)['heap'])

print('testa',bytes(get(d,z)['bytes']).hex())
