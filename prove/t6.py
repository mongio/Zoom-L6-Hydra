from emu import *
import struct
c,s=fresh()
G={}
r=R(); r.wait(9000); r.usb(); r.wait(300)
def gains(t): G[t]=(r.mem(0x200168cc,80),r.mem(0x20016f68+0x110,0xa8),r.mem(0x8032ddc8,0xd8),r.midi(0x10,ms=150),r.mem(0x20014000,512))
r.step('audio-input-transport',command='play'); r.wait(200); r.enc(1,60); r.wait(300); r.enc(3,60); r.wait(300)           # livelli
r.press('mode.aux1'); r.wait(200); r.enc(1,60); r.wait(300); r.enc(3,60); r.wait(300)
r.press('mode.aux2'); r.wait(200); r.enc(1,25); r.wait(400)
gains('mono')
r.hold('mode.aux1',True); r.wait(100); r.hold('mode.aux2',True); r.wait(1900); r.hold('mode.aux2',False); r.hold('mode.aux1',False); r.wait(500)
gains('stereo da AUX1+AUX2')
r.wait(1800); sn1=r.snap('dopo')
r.press('mode.aux2'); r.wait(200); r.enc(1,-90); r.wait(500); gains('pan aux 1 a sinistra'); sn2=r.snap('pan')
r.enc(3,90); r.wait(500); gains('ch3 tutto a destra')
r.hold('mode.aux2',True); r.wait(200); r.press('channel.1.mute'); r.wait(100); r.hold('mode.aux2',False); r.wait(400); gains('mute da AUX2')
r.hold('mode.aux1',True); r.wait(200); r.press('channel.1.mute'); r.wait(100); r.hold('mode.aux1',False); r.wait(400); gains('unmute da AUX1')
r.press('scene-a',1500); r.wait(500); r.midi(0x11,0,0); r.wait(300); gains('mono dall editor')
r.press('scene-a'); r.wait(500); r.midi(0x11,0,1); r.wait(300); gains('stereo di nuovo')
r.midi(0x17,0,1,64); r.wait(200); gains('editor pan 64')
L=[]
for st in (1,0):
  r.midi(0x11,0,st); r.midi(0x17,0,1,0 if st else 0); r.midi(0x17,2,0,0); r.wait(300); L.append((st,r.mem(0x20016ca8,0x60),r.mem(0x20014000,512)))
env={'L6_AUDIO_RAW_CAPTURE':'/home/claude/t/raw6.s32','L6_AUDIO_INPUT_DIR':'/home/claude/t/in'}
d=runx(r,'t6',c,s,env=env)
def dump(d,G):
  for t,(a,b,m,q,pl) in G.items():
    g=struct.unpack('<20f',bytes(get(d,a)['bytes'])); x=struct.unpack('<42f',bytes(get(d,b)['bytes'])); mm=bytes(get(d,m)['bytes'])
    P=struct.unpack('<128f',bytes(get(d,pl)['bytes']))
    st=[status(x) for x in replies(d,q)]
    print(t); print('   ch1 L%.3f R%.3f | ch3 lane2 L%.3f R%.3f lane3 L%.3f R%.3f'%(g[0],g[10],g[2],g[12],g[3],g[13]),'picco AUX1 %.3g AUX2 %.3g'%(max(map(abs,P[:64])),max(map(abs,P[64:]))))
    print('   rec ch1',list(mm[8:0x13]),'ch3',list(mm[0x15*2+8:0x15*2+0x13]),st and (st[0]['stereo'],st[0]['aux'][:3]))
dump(d,G)
for n in (sn1,sn2): print(n,get(d,n)['ring_levels'][:3],get(d,n)['indicators'])

for st,a,p in L:
    x=struct.unpack('<24f',bytes(get(d,a)['bytes'])); P=struct.unpack('<128f',bytes(get(d,p)['bytes']))
    print('limiter stereo=%d inviluppi %.4g %.4g picchi %.4g %.4g'%(st,x[3],x[15],max(map(abs,P[:64])),max(map(abs,P[64:]))))
