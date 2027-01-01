from emu import *
import numpy as np,glob
from t140 import orv,wav
c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]; X=lambda t,*a:q.append((t,r.midi(0x1e,*a,ms=70),orv))
r.enc(6,60); r.wait(400)
for n in range(6): r.midi(0x1e,1,n,1,0,ms=15); r.midi(0x1e,1,n,0,64+48,ms=15)
r.midi(0x1e,8,4,127,ms=20); r.press('rec-record'); r.wait(2500); X('via',0,1); r.wait(4000); X('voce'); r.midi(0x1b,0,1); r.wait(4000); X('octo'); r.midi(0x1b,0,0); r.wait(4000); X('voce'); r.midi(0x1e,8,1,127); r.wait(3000); r.midi(0x1e,2,2); r.wait(4000); X('serie C'); X('giu',0,0); r.wait(3000); r.press('rec-record'); r.wait(3000)
d=runx(r,'t142',c,s); print(d['error']); pr(d,q)
shutil.rmtree('rec142',ignore_errors=True); os.makedirs('rec142'); subprocess.run(f'mcopy -s -n -i {c} ::/RECORDER rec142/',shell=True,capture_output=True)
for nm in ('MASTER','TRACK06'):
    rt,ch,b,y=wav([x for x in sorted(glob.glob('rec142/**/*.WAV',recursive=True)) if nm in x][-1]); n=rt//4; print(nm,'max %.3f salto %.3f'%(abs(y).max(),abs(np.diff(y,axis=0)).max()),' '.join('%.2f'%np.sqrt((y[i*n:(i+1)*n,0]**2).mean()) for i in range(len(y)//n)))
