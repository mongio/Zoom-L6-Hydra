from emu import *
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[('st',r.midi(0x10),status),('file',r.midi(0x14,0,0),filemsg),('p1',r.midi(0x12,3,0),slot),('conv',cv(r,4,1,'X.WAV',500),conv)]
d=r.run('t23','tests/emulator/fixtures/cards/l6v.toml'); pr(d,q)
