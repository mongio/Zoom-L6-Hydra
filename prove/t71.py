# OCTO registrato: la traccia del canale 6 lo contiene, le altre no; mute; uscita master.
from emu import *
import struct,numpy as np,sys
c,s=fresh(); q=[]
r=R(); r.wait(9000); r.usb(); r.wait(300)
r.enc(6,60); r.wait(400); r.midi(0x1b,2,2); r.midi(0x1b,1,11,0,0)
r.midi(0x1b,0,1); r.wait(1500); r.press('rec-record'); r.wait(3000); q.append(('reg',r.midi(0x10),status))
r.midi(0x1b,0,0); r.wait(1500); r.midi(0x1b,0,1); r.wait(1500); r.press('rec-record'); r.wait(2500); q.append(('reg',r.midi(0x10),status))
d=runx(r,'t71',c,s,env={'L6_AUDIO_RAW_CAPTURE':'/home/claude/t/raw71.s32'}); pr(d,q)
subprocess.run('which mdir || (apt-get install -y -q mtools >/dev/null 2>&1)',shell=True)
