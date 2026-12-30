# OCTO nel canale 6: acceso, suono, preset, parametri, spento; puntatore, memoria, uscita.
from emu import *
import struct,numpy as np
def octo(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return dict(acceso=b[0],livello=b[1],totale=w(2),blocco=w(4),peggio=w(6),octo=w(8),preset=b[10],suono=list(b[11:31]),note=[w(31+2*i) for i in range(4)])
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]; M=[]
O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=200),octo))
def m(t): M.append((t,r.mem(0x20015e10,4),r.mem(0x20010248,256),r.mem(0x20010348,256),r.mem(0x20010148,256)))
r.enc(6,60); r.wait(400); O('spento'); m('spento'); q.append(('stato',r.midi(0x10),status))
O('ACCESO',0,1); r.wait(2500); O('dopo 2,5 s'); m('acceso'); r.wait(1000)
O('preset BASSO',2,4); r.wait(2000); m('basso')
O('nota 1',1,20,440&127,440>>7); O('delay zero',1,11,0,0); r.wait(500); O('delay 50',1,11,50,0); r.wait(1500); O('ora'); m('delay')
r.press('channel.6.mute'); r.wait(1000); r.press('channel.6.mute'); r.wait(600)
O('SPENTO',0,0); r.wait(1500); O('dopo'); m('spento'); O('RIACCESO',0,1); r.wait(2000); O('dopo'); m('riacceso'); O('spento',0,0); r.wait(800); m('fine')
O('fuori 1',1,99,3,0); O('fuori 2',2,99); O('fuori 3',9,9,9,9); q.append(('vivo',r.midi(0x10),status)); h=r.heap()
d=r.run('t70','tests/emulator/fixtures/cards/l6y.toml',env={'L6_AUDIO_RAW_CAPTURE':'/home/claude/t/raw70.s32'}); print(d['error']); pr(d,q)
for t,*n in M:
    b=[bytes(get(d,x)['bytes']) for x in n]; i=[np.frombuffer(x,'<i4') for x in b[1:]]
    print(t,hex(struct.unpack('<I',b[0])[0]),'ch6 L/R picco %.3f %.3f  ch5R %.4f'%tuple(abs(x.astype(float)).max()/2**31 for x in i))
print(get(d,h)['heap'])
