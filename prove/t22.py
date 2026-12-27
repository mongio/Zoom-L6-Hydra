from emu import *
import sys
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
root=r.mem(0x800e0008,4)
q.append(('converti lungo',r.midi(0x18,4,1,packed='CD 44.WAV'.encode('utf-16le'),ms=300),conv))
r.press('sound-pad-1'); r.wait(300); q.append(('durante',r.midi(0x10,ms=300),status))
r.press('rec-record'); r.wait(1500); st1=r.midi(0x10,ms=40000); q+= [('risposta conv',st1,lambda b: conv(b) if b[1]==0x18 or b[0]==0x18 else status(b))]
r.press('rec-record'); r.wait(3000); q.append(('dopo',r.midi(0x10),status)); q.append(('file',r.midi(0x14,0,0,ms=700),filemsg))
base=int(sys.argv[1],0) if len(sys.argv)>1 else None
D=[r.mem(base+4096*i,4096) for i in range(-2,14)] if base else []
d=r.run('t22','tests/emulator/fixtures/cards/l6z.toml',wall=3000); print(d['error'])
for t,n,f in q: print(t,[list(x)[:4] if 0 else x.hex()[:60] for x in replies(d,n)])
a=int.from_bytes(bytes(get(d,root)['bytes']),'little'); print('root',hex(a))
if base:
    m=b''.join(bytes(get(d,n)['bytes']) for n in D); b0=base-8192; i=m.find(b'L6Extended'); print('nome',hex(b0+i) if i>=0 else i)
    s=int.from_bytes(m[i-4:i],'little'); o=s-b0; k=0
    while m[o+k]==0xa5: k+=1
    print('stack',hex(s),'libero mai usato',k,'byte su 12288', m[o:o+8].hex())
