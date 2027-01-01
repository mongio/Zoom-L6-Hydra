# LFO sul suono: MASTER registrato con OCTO fermo nel canale 6.
from emu import *
import numpy as np,glob
c,s=fresh(); r=R(); r.wait(9000); r.usb(); r.wait(300); S=lambda n,i,v:r.midi(0x1f,1,3,n,i,v,ms=20)
r.enc(6,60); r.wait(400); r.midi(0x11,0,1); r.midi(0x19,1,0,0); r.midi(0x1b,2,2); r.midi(0x1b,0,1); r.wait(1500); r.press('rec-record'); r.wait(4000)
S(5,3,90); S(5,5,100); S(5,2,0)
for ch,d in ((6,1),(5,1),(5,0),(5,5),(5,6),(6,0)):
    S(5,6,0); S(5,0,ch); S(5,1,d)
    if d==5: r.midi(0x1d,1,5,40,1,ms=20); r.midi(0x1d,0,1,ms=20)
    S(5,6,1); r.wait(4000)
    if d==5: r.midi(0x1d,0,0,ms=20)
S(5,6,0); r.wait(3000); r.press('rec-record'); r.wait(3000); g=r.mem(0x20010a48+0x5e34,160)
d=runx(r,'t133',c,s); print(d['error'])
shutil.rmtree('rec133',ignore_errors=True); os.makedirs('rec133'); subprocess.run(f'mcopy -s -n -i {c} ::/RECORDER rec133/',shell=True,capture_output=True)
src=open('an71.py').read(); exec(src[:src.index('for p in sorted')])
rt,ch,b,y=wav(sorted(glob.glob('rec133/**/MASTER.WAV',recursive=True))[-1]); n=rt//5
for k in (0,1): print('LR'[k],' '.join('%.2f'%np.sqrt((y[i*n:(i+1)*n,k]**2).mean()) for i in range(len(y)//n)))
print('salto massimo',np.abs(np.diff(y,axis=0)).max(),'secondi',len(y)/rt)
