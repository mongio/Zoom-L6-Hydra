# OCTO dal pannello: pagine, manopole, anelli, MUTE, HOLD, tasti della pagina, LEVEL tenuto, ritorno al mixer.
from emu import *
import sys
def octo(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    f=b[39]; return dict(on=b[0],pre=b[10],liv=list(b[11:15]),filt=b[18],src=b[27],dly=b[22],note=[w(31+2*i) for i in range(4)],mie=f&1,hold=f>>1&1,mod=f>>2,pag=b[40],suona=bin(b[41]),ultimo=(b[42],b[43]))
r=R(sys.argv[1]) if len(sys.argv)>1 else R()
r.wait(9000); r.usb(); r.wait(300); q=[]; Z=[]
O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=120),octo))
def led(t): Z.append((t,r.mem(0x8051639c,204)))
E=lambda n,s:(r.enc(n,s),r.wait(250))
r.press('mode.pan'); r.wait(300); E(1,10); r.press('channel.2.mute'); r.wait(300); led('PAN mixer'); r.press('mode.level'); r.wait(300); E(6,40); led('LEVEL mixer')
O('acceso',0,1); r.wait(1500); led('LEVEL, OCTO acceso'); q.append(('st',r.midi(0x10),status))
r.press('mode.pan'); r.wait(300); O('PAN'); led('PAN octo'); E(1,5); O('enc1 +5'); E(5,-10); O('enc5 -10'); led('PAN octo mosso')
r.press('mode.efx'); r.wait(300); E(2,1); O('EFX enc2 +1'); E(2,-1); E(3,20); O('EFX enc3 +20'); led('EFX octo')
r.press('mode.aux1'); r.wait(300); E(3,1); O('AUX1 sorgente+1'); E(3,5); O('ancora'); E(3,-1); O('meno')
r.press('mode.aux2'); r.wait(300); E(4,8); O('AUX2 delay'); led('AUX2 octo')
r.press('channel.1.mute'); r.wait(200); O('MUTE1'); led('muto 1'); r.press('channel.1.mute'); r.press('channel.3.mute'); r.wait(200); O('MUTE1 e 3'); r.press('channel.6.mute'); r.wait(200); led('MUTE 6 al mixer'); r.press('channel.6.mute')
O('voce 3 dalla pagina',3,2,1); O('  lasciata',3,2,0)
O('tasto DO4',6,60,1); O('lasciato',6,60,0); O('MI4',6,64,1); O('lasciato',6,64,0)
O('HOLD via',5,0); r.hold('channel.2.mute',True); r.wait(200); O('MUTE2 giu'); r.hold('channel.2.mute',False); r.wait(200); O('su'); O('tasto SOL4',6,67,1); O('  ancora'); O('su',6,67,0); O('pagina: voce 4',3,3,1); r.wait(2000); O('pagina sparita'); O('HOLD',5,1)
O('pagina 1 dal telefono',7,0); r.wait(300); O('  ora')
r.press('mode.level',1200); r.wait(150); O('LEVEL tenuto'); led('lampeggio'); r.wait(1500); r.press('mode.pan'); r.wait(300); led('PAN al mixer'); O('PAN al mixer'); E(1,3); led('PAN enc1+3')
r.press('mode.level',1200); r.wait(1500); O('LEVEL tenuto'); led('LEVEL'); r.press('mode.pan'); r.wait(300); led('PAN octo'); O('manopole al mixer dalla pagina',4,0); r.wait(200); led('PAN al mixer'); O('a OCTO',4,1); r.wait(200); O('spento',0,0); r.wait(700); led('PAN spento')
for a in ((3,9,1),(6,127,1),(6,0,1),(7,9),(4,),(5,),(3,1)): O(str(a),*a)
q.append(('vivo',r.midi(0x10),status)); h=r.heap()
d=r.run('t80','tests/emulator/fixtures/cards/l6y.toml'); print(d['error'])
pr(d,q)
for t,n in Z:
    b=bytes(get(d,n)['bytes']); L=lambda i:b[2*i]
    print('%-22s'%t,'mute',[L(i) for i in range(6)],'tasti',[L(i) for i in range(12,21)],'anelli',[sum(1 for k in range(9) if L(48+9*c+k)) for c in range(6)],[''.join('#' if L(48+9*c+k)>=12 else '+' if L(48+9*c+k) else '.' for k in range(9)) for c in range(6)])
print(get(d,h)['heap'])
