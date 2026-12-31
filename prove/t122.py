# ORBITE sul suono: canale 6 (OCTO fermo) aperto, filtrato, lanciato; poi note; pad. MASTER registrato.
from emu import *
from t121 import orb
import numpy as np,glob
c,s=fresh(); q=[]
r=R(); r.wait(9000); r.usb(); r.wait(300); X=lambda *a:r.midi(0x1e,*a,ms=30); O=lambda t,*a:q.append((t,r.midi(0x1e,*a,ms=60),orb))
wslot(r,3,0,2,'UNO A.WAV',49,1,0,50,0)
r.enc(6,60); r.wait(400); r.midi(0x19,1,0,0); r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.wait(1500)
for n in range(5): X(1,n,7,0)
X(1,5,0,64+40); X(1,5,3,70); X(1,5,2,127); X(1,5,1,2)
r.press('rec-record'); r.wait(4000)
X(0,1); r.wait(8000); X(1,5,1,3); r.wait(8000); X(1,5,1,4); r.wait(6000); X(1,5,1,0); X(1,5,3,50); O('note'); r.wait(8000); X(1,5,7,0); X(1,0,1,1); X(1,0,2,0); X(1,0,0,64+40); X(1,0,3,60); X(1,0,7,1); r.wait(500); P=[]
for _ in range(12): r.wait(300); P.append(r.midi(0x10,ms=60))
X(0,0); r.wait(3000); O('fermo'); r.press('rec-record'); r.wait(3000)
d=runx(r,'t122',c,s); pr(d,q); print('pad',[status(x)['pads'][0] for p in P for x in replies(d,p)])
shutil.rmtree('rec122',ignore_errors=True); os.makedirs('rec122'); subprocess.run(f'mcopy -s -n -i {c} ::/RECORDER rec122/',shell=True,capture_output=True)
src=open('an71.py').read(); exec(src[:src.index('for p in sorted')])
rt,ch,b,y=wav(sorted(glob.glob('rec122/**/MASTER.WAV',recursive=True))[-1]); y=y[:,0]; n=rt//4
print('MASTER ogni 250 ms',len(y)/rt); print(' '.join('%.3f'%np.sqrt((y[i*n:(i+1)*n]**2).mean()) for i in range(len(y)//n))); print('salto massimo',np.abs(np.diff(y)).max())
