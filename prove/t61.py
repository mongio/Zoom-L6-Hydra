# Fade dei pad comandati dall'editor (0x15), dalla pagina Live (0x1a) e dai tasti: inviluppo nel tempo.
from emu import *
import struct
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]; M=[]
wslot(r,3,0,2,'UNO A.WAV',49,1,1000,1000,0); wslot(r,3,1,2,'DUE A.WAV',49,3,1000,1000,0,dir=1); r.wait(500)
def m(t,pad=0,n=7,gap=150):
    for i in range(n): M.append((f'{t} {i}',pad,r.mem(0x20015e4c,240))); r.wait(gap)
P=lambda p,on:r.midi(0x15,p,on,ms=30)
r.press('sound-pad-1',60); m('tasto parte'); r.wait(300); r.press('sound-pad-1',60); m('tasto ferma'); r.wait(500)
P(0,1); m('editor parte'); r.wait(300); P(0,0); m('editor ferma'); r.wait(500)
P(0,1); r.wait(1200); P(0,0); r.wait(300); P(0,1); m('editor riparte durante la sfumata',n=4); r.wait(1000); P(0,0); r.wait(1500); q.append(('fermo',r.midi(0x10),status))
P(1,1); m('pausa: editor parte',1); r.wait(300); P(1,0); m('pausa: editor ferma',1); r.wait(500); q.append(('fermo',r.midi(0x10),status))
P(1,1); r.wait(1300); r.press('sound-pad-2',60); r.wait(1400); q.append(('in pausa',r.midi(0x10),status)); P(1,0); r.wait(300); q.append(('editor ferma da pausa',r.midi(0x10),status))
P(0,1); r.wait(1200); r.midi(0x1a,1,0,1,ms=60); r.midi(0x1a,1,0,0,ms=30); m('Live ferma'); r.wait(500)
wslot(r,3,2,2,'MARE.WAV',49,0,0,800,0,dir=4); r.wait(500); P(2,1); r.wait(500); P(2,0); m('una volta: editor ferma',2,8); r.wait(300)
wslot(r,3,3,2,'MARE.WAV',49,2,0,0,0,dir=4); r.wait(500); P(3,1); r.wait(400); P(3,0); m('tieni senza fade: editor ferma',3,3)
P(0,0); P(0,1); P(0,0); P(0,0); r.wait(1500); q.append(('comandi doppi',r.midi(0x10),status)); h=r.heap()
d=r.run('t61','tests/emulator/fixtures/cards/l6y.toml'); print(d['error'])
last=''
for t,p,n in M:
    w=bytes(get(d,n)['bytes'])[60*p:60*p+60]; k=t.rsplit(' ',1)[0]
    if k!=last: print(); print(k,end=': '); last=k
    print(('%.2f'%struct.unpack('<f',w[0x24:0x28]) if w[0] else 'fermo'),end='  ')
print()
for t,n,f in q: print(t,[f(x)['pads'] for x in replies(d,n)])
print(get(d,h)['heap'])
