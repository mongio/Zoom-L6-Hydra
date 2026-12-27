from emu import *
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
q.append(('ciao',r.midi(0),list))
q.append(('file',r.midi(0x14,0,0,ms=700),filemsg)); q.append(('file',r.midi(0x14,4,0,ms=700),filemsg))
for p in range(4): q.append((f'avvio pad {p+1}',r.midi(0x12,3,p),slot))
q.append(('pad3 = MARE da COMUNE',wslot(r,3,2,2,'MARE.WAV',dir=4),list)); r.wait(800); q.append(('ora 3',r.midi(0x12,3,2),slot))
q.append(('pad1 = DOPPIO di PAD2',wslot(r,0,0,2,'doppio.wav',dir=1),list)); q.append(('A1',r.midi(0x12,0,0),slot)); q.append(('A2 DOPPIO COMUNE',wslot(r,0,1,2,'DOPPIO.WAV',dir=4),list))
q.append(('44.1',wslot(r,1,0,2,'CD 44.WAV',dir=4),list))
q.append(('converti copia',cv(r,4,1,'CD 44.WAV'),conv)); q.append(('converti sul posto 96k',cv(r,4,2,'ALTO 96.WAV'),conv)); q.append(('converti cosa gia a posto',cv(r,4,1,'MARE.WAV',800),conv))
q.append(('file',r.midi(0x14,0,0,ms=700),filemsg)); q.append(('file',r.midi(0x14,4,0,ms=700),filemsg))
q.append(('B1',wslot(r,1,0,2,'CD 44_1.WAV',dir=4),list)); q.append(('ALTO',wslot(r,1,1,2,'ALTO 96.WAV',dir=4),list))
r.press('scene-a',1500); r.wait(900); 
for p in range(4): q.append((f'A tenuta: ora {p+1}',r.midi(0x12,3,p),slot))
r.press('sound-pad-1'); r.wait(1500); r.press('sound-pad-1'); r.wait(300); r.press('sound-pad-2'); r.wait(1500); r.press('sound-pad-2'); r.wait(300)
h=r.heap(); r.wait(500)
# registra sul pad 4: REC tenuto + pad
r.hold('rec-record',True); r.wait(300); r.press('sound-pad-4'); r.wait(200); r.hold('rec-record',False); r.wait(2500); q.append(('REC pad 4',r.midi(0x10),status)); r.press('sound-pad-4'); r.wait(4000)
q.append(('ora 4',r.midi(0x12,3,3),slot)); q.append(('file',r.midi(0x14,0,0,ms=700),filemsg)); q.append(('file',r.midi(0x14,4,0,ms=700),filemsg)); q.append(('file',r.midi(0x14,8,0,ms=700),filemsg))
hh=r.mem(0x807cfd9c,4)
d=r.run('t20','tests/emulator/fixtures/cards/l6y.toml',wall=3000); print(d['error']); pr(d,q); print(get(d,h)['heap'])
