from emu import *
s='/home/claude/t/st35'; shutil.rmtree(s,ignore_errors=True); shutil.copytree('logs-t34/state',s)
c='/home/claude/t/card35.img'; subprocess.run(['cp','--sparse=always','logs-t34/card.img',c],check=True)
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[('riavvio',r.midi(0x19),efx)]; r.midi(0x19,1,1,1); r.wait(900); q.append(('Room',r.midi(0x19),efx)); q.append(('st',r.midi(0x10),lambda b:list(b)[-2:]))
d=runx(r,'t35',c,s); pr(d,q)
