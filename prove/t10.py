from emu import *
import re
s='/home/claude/t/st10'; shutil.rmtree(s,ignore_errors=True); shutil.copytree('logs-t9/state',s)
n=bytearray(open(s+'/resource-nor.bin','rb').read()); img=open('img.bin','rb').read(); n[0x3fb004:0x3fb004+len(img)]=img; open(s+'/resource-nor.bin','wb').write(n)
subprocess.run(['cp','--sparse=always','logs-t9/card.img','card10.img'])
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[('riacceso',r.midi(0x10),status),('ora 2',r.midi(0x12,3,1),slot),('A2',r.midi(0x12,0,1),slot)]
r.mem(0x200168cc,8)
r.press('scene-a'); r.wait(700); q.append(('st',r.midi(0x10),status))
# opzione spenta: le scene non toccano i pad
r.midi(0x11,1,0); r.press('scene-b'); r.wait(500); q.append(('spento',r.midi(0x10),status))
# tanti comandi, scheda in lettura dal computer, registrazione
r.midi(0x11,1,1); r.press('rec-record'); r.wait(3000); q.append(('REC',r.midi(0x10),status)); q.append(('scrivi in REC',wslot(r,1,0,2,'UNO A.WAV'),list)); r.press('scene-a'); r.wait(500); q.append(('ora 2 in REC',r.midi(0x12,3,1),slot)); r.press('sound-pad-2'); r.wait(1500); r.press('rec-record'); r.wait(4000); q.append(('dopo REC',r.midi(0x10),status)); r.heap()
d=runx(r,'t10','/home/claude/t/card10.img',s); pr(d,q); show(d,skip=('usb-midi','wait','button','usb-descriptors'))
