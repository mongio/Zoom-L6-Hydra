# LFO: pagina sul mixer, tempo, scene, scheda, MASTER, filtro, giro, effetti.
from emu import *
import struct,numpy as np
def lf(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return dict(set=b[0],c=b[1],src=b[2],ms=w(3),pag=b[5],l=[list(b[6+9*n:13+9*n]) for n in range(6)],onda=[b[13+9*n] for n in range(6)],fase=[b[14+9*n] for n in range(6)])
if __name__=='__main__':
    BB=0x20010a48; c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); q=[];V=[]
    X=lambda t,*a:q.append((t,r.midi(0x1f,*a,ms=70),lf)); S=lambda n,i,v,k=3:r.midi(0x1f,1,k,n,i,v,ms=30)
    def look(t): V.append((t,r.mem(0x803300d8,1),r.mem(0x8051639c,204)))
    X('partenza',0,3); r.press('mode.eq-high',1400); r.wait(500); X('HIGH tenuto',0,3); look('pagina'); r.enc(2,-9); r.press('channel.2.mute',60); r.wait(400); X('prof 2, acceso 2',0,3); look('dopo')
    r.press('mode.eq-high',80); r.wait(300); X('HIGH breve',0,3); look('vel'); r.enc(2,20); r.wait(400); X('vel 2',0,3); look('vel b')
    for _ in range(5): r.press('tap',70); r.wait(430)
    X('tap',0,3); S(1,4,8); r.wait(300); X('sync 1/4 p',0,3); r.wait(260); X(' poi',0,3)
    r.press('mode.pan'); r.wait(300); X('PAN chiude',0,3); look('pan'); r.wait(900); look('pan segue'); r.wait(150); look('pan segue 2')
    r.press('scene-b',2200); r.wait(1500); X('scena B',0,1); S(1,6,0); S(2,0,6); S(2,1,1); X('cambiati',0,3); r.press('scene-b',80); r.wait(1500); X('richiamata',0,3); X('copia in C',2,3,2); X('C',0,2); X('A mai',0,0)
    for k in range(40): r.midi(0,raw=[0xf8],cable=0,ms=20)
    X('clock dal computer',0,3); r.wait(900); X('clock finito',0,3); X('120 bpm',3,500&127,500>>7)
    # MASTER
    r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.press('mode.level'); r.enc(6,60); r.wait(2500)
    pl=lambda:[r.mem(BB+o,256) for o in (0x33b8,0x34b8,0x35b8,0x37b8,0x38b8)]
    P=[pl() for _ in range(4)]; S(0,0,6); S(0,1,1); S(0,3,80); S(0,5,100); S(0,6,1); r.wait(500); P2=[pl() for _ in range(6)]
    S(0,0,7); S(0,1,1); r.midi(0x19,1,1,1); r.wait(1200); X('effetto',0,3); r.wait(9000); h=r.heap()
    d=runx(r,'t132',c,s); print(d['error'],get(d,h)['heap']); pr(d,q)
    for t,v,l in V:
        b=bytes(get(d,l)['bytes']); print(t,'vista',bytes(get(d,v)['bytes']).hex(),'HIGH',b[24],'mute',[b[2*i] for i in range(6)],[''.join('.+?!456789abcdef#'[b[2*(48+9*n+i)]] for i in range(9)) for n in range(6)])
    for t,Q in (('senza',P),('MASTER livello',P2)): print(t,[['%.3f'%(np.sqrt((np.frombuffer(bytes(get(d,x)['bytes']),'<f4').astype(float)**2).mean())/2**31) for x in y] for y in Q])
    print('\n'.join(x[:130] for x in subprocess.run(['mtype','-i',c,'::/SOUND_PAD/SCENEPAD.TXT'],capture_output=True,text=True).stdout.split('\n') if x[1:4] in(' L=',' B=')))
    r=R(); r.wait(9000); r.usb(); r.wait(1500); q=[]; X('RIACCESO',0,3); X('B',0,1); d=runx(r,'t132b',c,s); pr(d,q)
