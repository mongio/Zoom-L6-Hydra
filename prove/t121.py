# ORBITE 0.11: aprire, girare, luci, note, pad, canali, scheda.
from emu import *
import numpy as np
def orb(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return dict(play=b[0],pag=b[1],cielo=b[2],vie=list(b[3:7]),mano=bin(b[7]),octo=b[10],cpu=w(11),at=[round(w(13+2*i)/16384,2) for i in range(6)],v=[[b[25+8*n+k]-(64 if k in(0,6) else 0) for k in range(8)] for n in range(6)])
if __name__=='__main__':
    c,s=fresh(); q=[];V=[];D=[]
    r=R(); r.wait(9000); r.usb(); r.wait(300)
    O=lambda t,*a:q.append((t,r.midi(0x1e,*a,ms=80),orb))
    def look(t): V.append((t,r.mem(0x803300d8,1),r.mem(0x8051639c,204)))
    def din(t): D.append((t,r.mem(0x80516d6c+0x4030,4),r.mem(0x80516d6c+0x3830,1024)))
    O('partenza'); r.press('mode.low',1200); r.wait(500); O('LOW tenuto'); look('aperto')
    din('prima'); r.press('play'); r.wait(400); O('PLAY'); r.wait(3000); O('+3 s'); look('gira 1'); r.wait(400); look('gira 2'); r.wait(6000); O('+6 s'); din('10 s dopo'); q.append(('st',r.midi(0x10),status))
    r.enc(1,5); r.wait(500); O('giro 1 +5'); r.press('mode.efx'); r.wait(300); look('cosa fa'); r.enc(2,3); r.wait(400); O('cosa fa 2 +3')
    for m in ('aux1','aux2','eq-high','mid','low'): r.press('mode.'+m); r.wait(300); look(m)
    r.enc(3,-20); r.wait(400); O('attrazione 3'); look('attr'); r.press('channel.2.mute',60); r.wait(400); O('mute 2'); look('mute 2')
    r.hold('channel.1.mute',True); r.wait(900); O('mano 1'); r.wait(400); O('mano 1 ancora'); r.hold('channel.1.mute',False); r.wait(300); O('lasciata')
    r.press('tap',60); r.wait(60); O('TAP'); r.press('scene-b',80); r.wait(1500); O('B'); r.press('mode.level'); r.wait(400); O('LEVEL'); look('level'); r.press('play',60); r.wait(700); O('PLAY sul mixer'); r.press('play',60); r.wait(9000)
    O('fine'); O('stop',0,0); h=r.heap(); r.wait(5000)
    d=runx(r,'t121',c,s); pr(d,q); print(d['error'],get(d,h)['heap'])
    for t,v,l in V:
        b=bytes(get(d,l)['bytes']); print(t,'vista',b and bytes(get(d,v)['bytes']).hex(),'mute',[b[2*i] for i in range(6)],[''.join('.+?!456789abcdef#'[b[2*(48+9*n+i)]] for i in range(9)) for n in range(6)])
    for t,a,b in D: print('DIN',t,int.from_bytes(bytes(get(d,a)['bytes'])[:4],'little'),bytes(get(d,b)['bytes'])[:90].hex(' ',3))
    print('\n'.join(x for x in subprocess.run(['mtype','-i',c,'::/SOUND_PAD/SCENEPAD.TXT'],capture_output=True,text=True).stdout.split('\n') if x[:3] in('N O','X 1','X 3','Y 1','Z 6')))
    r=R(); r.wait(9000); r.usb(); r.wait(1500); q=[]; O('RIACCESO'); d=runx(r,'t121b',c,s); pr(d,q)
