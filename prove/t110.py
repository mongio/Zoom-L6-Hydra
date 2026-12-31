# Filtro 0.10: messaggi, FREQ tenuto, spie, manopole, mute, suono su OCTO nel canale 6, scene, riavvio, MIDI OUT.
from emu import *
import numpy as np
def flt(b):
    b=b[2:]; return dict(on=b[0],ring=b[1],corsa=b[2],out=b[3],k=[(b[4+2*i],b[5+2*i]) for i in range(6)])
c,s=fresh(); q=[];V=[];A=[]
r=R(); r.wait(9000); r.usb(); r.wait(300)
F=lambda t,*a:q.append((t,r.midi(0x1d,*a,ms=120),flt))
def look(t): V.append((t,r.mem(0x803300d8,1),r.mem(0x8051639c,204)))
def snd(t): A.append((t,[(r.mem(0x20010a58+0x800,256),r.mem(0x20010a58+0x900,256),r.mem(0x20010248,256)) for _ in range(10)]))
F('partenza'); r.midi(0x1b,0,1); r.wait(3000); r.press('mode.level'); r.wait(300); look('level'); snd('spento')
r.press('mode.freq',1500); r.wait(500); F('FREQ tenuto'); look('freq a'); r.wait(400); look('freq b')
snd('acceso, nessun canale'); r.press('channel.6.mute'); r.wait(200); look('mute6'); F('canale 6'); snd('centro')
r.enc(6,-20); r.wait(400); F('man 6 -20'); look('man -20'); snd('LP')
r.enc(6,60); r.wait(400); F('man 6 +60'); snd('HP?')
F('LP 20',1,5,20,1); r.wait(300); snd('LP 20'); F('LP 0',1,5,0,1); r.wait(300); snd('LP 0'); F('HP 110',1,5,110,1); r.wait(300); snd('HP 110')
F('forte scattante',2,2,2); r.wait(300); snd('HP 110 forte')
F('fuori scala',1,9,200,1); F('fuori 2',2,99,99)
r.press('mode.level'); r.wait(300); look('level a'); r.wait(400); look('level b'); F('canale 1 da editor',1,0,30,1)
r.press('scene-b',1500); r.wait(1500); F('salvata B'); F('cambio',1,5,64,0); F('ch1',1,0,64,0)
r.press('scene-b'); r.wait(2500); F('tornata B')
DN=[]
def din(t): DN.append((t,r.mem(0x80516d6c+0x4030,4),r.mem(0x80516d6c+0x3830,64)))
def stuff(t):
    din(t+' prima'); r.enc(1,3); r.wait(200); r.press('sound-pad-1'); r.wait(400); r.press('sound-pad-1'); r.wait(300); n=r.midi(0x10,ms=100); din(t+' dopo')
r.press('mode.pan'); r.wait(200); stuff('no'); F('MIDI OUT si',3,1); stuff('si'); F('MIDI OUT no',3,0)

r.press('sound-pad-1'); r.wait(500); n0=r.mem(0x800315b8,4)
r.press('mode.freq',1500); r.wait(500); F('FREQ spegne'); look('freq spento'); snd('spento ancora'); r.press('mode.level'); r.wait(300); look('level spento')
F('out si',3,1); r.wait(9000); h=r.heap()
z=r.mem(0x20010a48,16)
d=runx(r,'t110',c,s); pr(d,q); print(d['error'],json.dumps(get(d,h).get('heap'))[:300])
def rep(d):
  for t,v,l in V:
    b=bytes(get(d,l)['bytes']); print(t,'vista',bytes(get(d,v)['bytes']).hex(),'tasti',[b[2*i] for i in range(12,21)],'mute',[b[2*i] for i in range(6)],'anello6',[b[2*i] for i in range(93,102)])
  for t,L in A:
    o=[]
    for k in range(3):
      e=h=0
      for x in L:
        y=np.frombuffer(bytes(get(d,x[k])['bytes']),'<f4' if k<2 else '<i4').astype(float); y=y/2**31; e+=(y**2).mean(); h+=(np.diff(y)**2).mean()
      o.append('%.4g/%.4g'%((e/10)**.5,(h/10)**.5))
    print(t,'S',o[0],'D',o[1],'ingresso',o[2])
rep(d); print("testa",bytes(get(d,z)["bytes"]).hex())
for t,a,b in DN: print('DIN',t,bytes(get(d,a)['bytes']).hex(),bytes(get(d,b)['bytes']).hex())
print(subprocess.run(['mtype','-i',c,'::/SOUND_PAD/SCENEPAD.TXT'],capture_output=True,text=True).stdout)
r=R(); r.wait(9000); r.usb(); r.wait(1500); q=[]; F('RIACCESO'); d=runx(r,'t110b',c,s); pr(d,q)
