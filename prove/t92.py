from emu import *
import random,struct; random.seed(99)
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
wslot(r,3,0,2,'UNO A.WAV',49,1,0,0,100); wslot(r,3,1,2,'DUE A.WAV',59,1,0,0,100); r.press('sound-pad-1'); r.press('sound-pad-2')
btn=['mode.pan','mode.efx','mode.aux1','mode.aux2','mode.level','channel.1.mute','channel.2.mute','channel.5.mute']*2+['efx-type']*5+['scene-a','scene-b','scene-c','tap','tap','sound-pad-3','mode.efx','mode.aux1','rec-record']
for n in range(260):
    k=random.random()
    if random.random()<.15: r.midi(0x1c,*random.choice(([],[1,random.randrange(34),65,66],[2,random.randrange(34)],[3,random.randrange(18)],[random.randrange(128) for _ in range(random.randrange(12))])),ms=200)
    if random.random()<.15: r.midi(0,raw=[random.choice((0x97,0x87,0xb7,0xc7,0xe7,0x90)),random.randrange(128),random.randrange(128)],ms=20,cable=1)
    if random.random()<.3: r.enc(random.randrange(1,7),random.choice((-9,-2,-1,1,2,9)))
    if random.random()<.25: r.midi(0x1b,*random.choice(([0,1],[0,1],[0,0],[2,random.randrange(9)],[3,random.randrange(5),random.randrange(2)],[4,1],[4,random.randrange(2)],[5,random.randrange(2)],[6,random.randrange(128),random.randrange(2)],[7,random.randrange(5)],[1,random.randrange(26),random.randrange(128),random.randrange(8)],[random.randrange(128) for _ in range(random.randrange(6))])),ms=20)
    if k<.45: r.press(random.choice(btn),random.choice((40,60,120,1200)))
    elif k<.6: r.midi(0x19,1,random.randrange(6),random.randrange(2),ms=random.choice((20,300)))
    elif k<.68: r.midi(0x19,0,random.randrange(3),random.randrange(4),ms=30)
    elif k<.92: v=random.randrange(4000); r.midi(0x19,2,random.randrange(3),random.randrange(9),v&127,v>>7,ms=20)
    else: r.midi(0x19,*[random.randrange(128) for _ in range(random.randrange(7))],ms=20)
r.midi(0x1b,2,7); r.midi(0x1b,0,1); r.midi(0x19,1,2,1); r.wait(3000); q.append(('vivo',r.midi(0x10,ms=1500),status)); q.append(('efx',r.midi(0x19),efx)); r.press('efx-type',120); r.wait(1500); q.append(('SEL',r.midi(0x19),efx)); r.midi(0x19,1,1,1); r.press('sound-pad-1'); r.wait(2500); h=r.heap(); b=r.mem(0x20010a48+0x29b8,512)
D=[r.mem(0x807d0000+4096*i,4096) for i in range(126)]
d=r.run('t92','tests/emulator/fixtures/cards/l6y.toml',wall=3000); print(d['error']); pr(d,q); print(get(d,h)['heap'])
import numpy as np; print('bus',abs(np.array(struct.unpack('<128f',bytes(get(d,b)['bytes'])))).max()/2**31)
m=b''.join(bytes(get(d,n)['bytes']) for n in D); B0=0x807d0000
for o in range(0,len(m)-0x60,4):
    nm=m[o+0x34:o+0x44]; top,=struct.unpack_from('<I',m,o); st,=struct.unpack_from('<I',m,o+0x30); pr_,=struct.unpack_from('<I',m,o+0x2c)
    if B0<st<=top<B0+len(m) and pr_<32 and nm[:1].isalpha() and top-st<0x8000 and st%4==0:
        k=0
        while m[st-B0+k]==0xa5: k+=1
        s=nm.split(b'\0')[0].decode('latin1')
        if s.startswith(('Audio','L6','Main','Mid','Usb')): print(s,'mai usati',k,end=' | ')
