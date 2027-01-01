# ORBITE con la sua voce: suona nel canale 6 con OCTO spento, pagina, LFO, scheda.
from emu import *
import numpy as np,glob,struct
src=open('an71.py').read(); exec(src[:src.index('for p in sorted')])
VO=['materia','tocco','coda','luce','fedelta','usura']
def orv(b):
    b=b[2:]; return dict(suona=b[0],pag=b[1],serie=b[2],out=b[4],octo=b[10],cpu=b[11]|b[12]<<7,voce=list(b[73:79]),ora=list(b[79:85]))
if __name__=='__main__':
    c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); q=[];V=[]
    X=lambda t,*a:q.append((t,r.midi(0x1e,*a,ms=70),orv)); L=lambda n,i,v:r.midi(0x1f,1,3,n,i,v,ms=20)
    def look(t): V.append((t,r.mem(0x803300d8,1),r.mem(0x8051639c,204)))
    r.enc(6,60); r.wait(400); X('partenza'); r.press('mode.low',1500); r.wait(700); X('aperto'); r.press('mode.aux1',60); r.wait(300); X('AUX1'); r.press('mode.aux1',60); r.wait(300); X('AUX1 ancora'); look('voce'); r.enc(1,20); r.enc(3,-70); r.wait(300); X('mossi 1 e 3'); look('voce dopo'); r.wait(300); look('lampeggio')
    r.press('mode.aux1',60); r.wait(300); X('AUX1 terza'); X('pagina voce da fuori',7,9); r.wait(300); X('cosi'); X('coda 64',8,2,64); r.press('mode.pan',60); r.wait(300); X('PAN')
    for n in range(1,6): r.midi(0x1e,1,n,7,0,ms=20)
    r.midi(0x1e,1,0,0,64+45,ms=20); r.midi(0x1e,1,0,3,60,ms=20)
    r.press('rec-record'); r.wait(3000); r.press('rec-play') if False else r.midi(0x1e,0,1,ms=20); r.wait(5000); X('suona')
    L(0,0,9); L(0,1,0); L(0,5,100); L(0,3,80); L(0,6,1); r.wait(500); X('LFO materia'); r.wait(400); X(' poi'); r.wait(3000); L(0,6,0); r.wait(200); X('LFO via'); r.midi(0x1e,0,0,ms=20); r.wait(4000); r.press('rec-record'); r.wait(3000); r.press('mode.level',60); r.wait(4000); X('chiuso'); p=r.mem(0x20015e10,4); h=r.heap()
    d=runx(r,'t140',c,s); print(d['error'],get(d,h)['heap'],'blocco',bytes(get(d,p)['bytes']).hex()); pr(d,q)
    for t,v,l in V:
        b=bytes(get(d,l)['bytes']); print(t,'vista',bytes(get(d,v)['bytes']).hex(),'AUX1',b[32],[''.join('.+?!456789abcdef#'[b[2*(48+9*n+i)]] for i in range(9)) for n in range(6)])
    print('\n'.join(x[:90] for x in subprocess.run(['mtype','-i',c,'::/SOUND_PAD/SCENEPAD.TXT'],capture_output=True,text=True).stdout.split('\n') if x[1:3]==' K'))
    shutil.rmtree('rec140',ignore_errors=True); os.makedirs('rec140'); subprocess.run(f'mcopy -s -n -i {c} ::/RECORDER rec140/',shell=True,capture_output=True)
    for nm in ('MASTER','TRACK06'):
        f=[x for x in sorted(glob.glob('rec140/**/*.WAV',recursive=True)) if nm in x]
        if f: rt,ch,b,y=wav(f[-1]); n=rt//5; print(nm,'max',abs(y).max(),' '.join('%.3f'%np.sqrt((y[i*n:(i+1)*n,0]**2).mean()) for i in range(len(y)//n)))
