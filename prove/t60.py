from emu import *
def st(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return dict(scene=b[4],saved=b[5],pads=list(b[8:12]),efx=(b[33],b[34]),tempo=w(35),da=w(37),segno=w(39))
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
S=lambda t:q.append((t,r.midi(0x10,ms=300),st))
K=lambda k,n,d,ms=150:r.midi(0x1a,k,n,d,ms=ms)
wslot(r,3,0,2,'UNO A.WAV',49,1,dir=0); wslot(r,3,1,2,'DUE A.WAV',49,2,dir=1); wslot(r,3,2,2,'MARE.WAV',49,3,dir=4); wslot(r,3,3,2,'DOPPIO.WAV',49,0,dir=4)
r.midi(0x19,1,2,1); r.wait(900); r.midi(0x19,2,1,0,500&127,500>>7); r.press('scene-a',2500); r.wait(600)
wslot(r,3,0,2,'MARE.WAV',49,1,dir=4); r.midi(0x19,1,1,1); r.wait(900); r.press('scene-b',2500); r.wait(2500); S('salvate A B')
K(0,0,1); r.wait(1500); S('scena A dal telefono'); K(0,0,0); K(0,2,1); r.wait(800); S('C mai salvata'); K(0,1,1); r.wait(1500); S('B'); K(0,0,1); r.wait(1500); S('A')
K(1,0,1); K(1,0,0); S('pad 1 loop'); K(1,0,1); K(1,0,0); S('pad 1 ancora'); K(1,1,1); S('pad 2 tieni, giu'); 
for _ in range(4): S('  tengo')
K(1,1,0); S('su'); K(1,1,1); r.wait(2500); S('telefono sparito'); 
K(1,2,1); K(1,2,0); S('pad 3 pausa: parte'); K(1,2,1); K(1,2,0); r.wait(400); S('pausa'); K(1,2,1); K(1,2,0); r.wait(200); S('riprende'); K(1,3,1); K(1,3,0); S('pad 4 una volta')
r.press('tap',60); S('dopo tap'); S('dopo'); r.press('scene-b',100); r.wait(1500); S('B dal mixer'); r.midi(0x19,1,0,0); r.wait(900); S('Hall')
r.midi(0x1a,0,9,1); r.midi(0x1a,1,9,1); r.midi(0x1a); S('vivo')
h=r.heap(); d=r.run('t60','tests/emulator/fixtures/cards/l6y.toml'); print(d['error']); pr(d,q); print(get(d,h)['heap'])
