from emu import *
import sys
s='/home/claude/t/st21'; shutil.rmtree(s,ignore_errors=True); shutil.copytree('logs-t20/state',s)
c='/home/claude/t/card21.img'; subprocess.run(['cp','--sparse=always','logs-t20/card.img',c],check=True)
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
for p in range(4): q.append((f'riavvio pad {p+1}',r.midi(0x12,3,p),slot))
r.press('scene-b'); r.wait(1500); q.append(('scena B',r.midi(0x10),status))
for p in range(4): q.append((f'B: pad {p+1}',r.midi(0x12,3,p),slot))
r.press('sound-pad-2'); r.wait(700); q.append(('suona ALTO',r.midi(0x10),status))
q.append(('converti mentre suona',cv(r,4,1,'CD 44.WAV'),conv)); q.append(('dopo',r.midi(0x10),status))
h=r.heap(); sn=r.snap()
d=runx(r,'t21',c,s); pr(d,q); print(get(d,h)['heap']); print(json.dumps(get(d,sn))[:3000])
