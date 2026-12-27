from emu import *
c='tests/emulator/fixtures/cards/l6x.toml'
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
raw=lambda b,ms=700: r.midi(0,raw=b,ms=ms)
Z=[]
Z.append(('identita',raw([0xf0,0x7e,0,6,1,0xf7])));Z.append(('dump',raw([0xf0,0x52,0,0,0x2b,0xf7])));Z.append(('versione 2.1.0.0',raw([0xf0,0x52,0,0,0x45,5,2,0,1,0,0,0,0,0,0xf7])))
Z.append(('sd info',raw([0xf0,0x52,0,0,0x67,1,0xf7]))); Z.append(('pad1 file',raw([0xf0,0x52,0,0,0x46,2,0,0xf7]))); Z.append(('modo pad1 = 0',raw([0xf0,0x52,0,0,0x31,6,0,0,0xf7])))
q.append(('ora 1 dopo Zoom',r.midi(0x12,3,0),slot)); wslot(r,0,0,2,'UNO B.WAV',49,1,0,0,0)
Z.append(('file transfer on',raw([0xf0,0x52,0,0,0x31,9,1,0xf7],2500)))
r.wait(1500)
d=r.run('t11',c); 
for t,n in Z: print(t,bytes.fromhex(''.join(x['bytes'] for x in get(d,n).get('messages',get(d,n).get('received',[])))).hex()[:150], get(d,n).get('detached'))
pr(d,q)
