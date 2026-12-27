from emu import *
import struct,numpy as np
c,s=fresh(); q=[]
r=R(); r.wait(9000); r.usb(); r.wait(300)
r.midi(0x11,2,2)     # sfuma e riparti
for sc,(a,b) in enumerate((('UNO A.WAV','DUE A.WAV'),('UNO B.WAV','DUE B.WAV'))):
    q.append((f'w{sc}1',wslot(r,sc,0,2,a,49,1,200,300,0),list)); q.append((f'w{sc}2',wslot(r,sc,1,2,b,49,3,100,500,0),list))
r.midi(0x16,1,1)  # scena B: uno alla volta
r.press('scene-a',1500); r.wait(300); q.append(('salvata A: resta la sua?',r.midi(0x12,0,0),slot)); q.append(('st',r.midi(0x10),status))
r.press('scene-b',1500); r.wait(600); q.append(('B1 dopo tenuto B (diversa scena)',r.midi(0x12,1,0),slot)); q.append(('ora 1',r.midi(0x12,3,0),slot)); q.append(('st',r.midi(0x10),status))
r.press('scene-a'); r.wait(600); q.append(('A, ora 1',r.midi(0x12,3,0),slot)); q.append(('st',r.midi(0x10),status))
r.press('sound-pad-1'); r.wait(1500); m0=r.mem(0x20015e4c,60)
r.press('scene-b'); r.wait(300); m1=r.mem(0x20015e4c,60); r.wait(1500); m2=r.mem(0x20015e4c,60); q.append(('B mentre suona',r.midi(0x12,3,0),slot)); q.append(('st',r.midi(0x10),status))
r.press('sound-pad-2'); r.wait(700); q.append(('uno alla volta: solo il 2',r.midi(0x10),status))
r.press('sound-pad-1'); r.wait(900); q.append(('ora solo 1, 2 in pausa',r.midi(0x10),status))
r.press('sound-pad-1'); r.wait(100);m3=r.mem(0x20015e4c,60); r.wait(500); q.append(('fermo 1',r.midi(0x10),status))
# mandata EFX
r.midi(0x13,3,0,0,127,127,127,127,127,127,100,127); 
def bus(): return r.mem(0x20010a48+0x29b8,256,'bus')
r.press('sound-pad-1'); r.wait(600); b1=bus(); r.midi(0x13,3,0,0,127,127,127,127,127,127,0,127); r.wait(200); b0=bus(); 
r.midi(0x13,3,0,0,127,127,127,127,127,127,100,127); r.midi(0x10); pl=r.mem(0x20013600,512); 
r.midi(0x11,0,1); r.wait(600); hp=r.heap(); r.wait(12000)   # stereo acceso, poi tempo per la flash
d=runx(r,'t7',c,s,env={'L6_AUDIO_RAW_CAPTURE':'/home/claude/t/raw7.s32'})
def pr(d,q):
  for t,n,fn in q:
    try: print(t,[fn(x) if fn is not list else list(x)[4:] for x in replies(d,n)])
    except Exception as x: print(t,'??',x)
pr(d,q)
for t,n in (('A suona',m0),('+300',m1),('dopo',m2),('stop+100',m3)):
    w=bytes(get(d,n)['bytes']); print(t,'stato',struct.unpack('<I',w[:4])[0],'pos',struct.unpack('<I',w[16:20])[0],'env %.3f step %g'%struct.unpack('<2f',w[0x24:0x2c]))
f=lambda n,k=64: max(map(abs,struct.unpack('<%df'%k,bytes(get(d,n)['bytes']))))
print('bus EFX con mandata 100: %.4g, a 0: %.4g, piano pad %.4g'%(f(b1),f(b0),f(pl,128))); print(get(d,hp)['heap'])
# riaccensione
q=[]; r=R(); r.wait(9000); r.usb(); r.wait(300); q.append(('RIACCESO',r.midi(0x10),status))
for p in (0,1): q.append((f'ora {p+1}',r.midi(0x12,3,p),slot)); q.append((f'A{p+1}',r.midi(0x12,0,p),slot))
r.press('scene-a'); r.wait(700); q.append(('A, ora 2',r.midi(0x12,3,1),slot))
d=runx(r,'t7b',c,s); pr(d,q)
