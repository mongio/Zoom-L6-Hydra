from emu import *
import struct,numpy as np
def go(fw,tag,state):
    r=R(fw=fw); r.wait(9000); N=[]
    def b(t): N.append((t,r.mem(0x20010a48+0x29b8,512,'bus')))
    if 'out' in fw: r.usb(); r.wait(200)
    b('fermo'); r.press('sound-pad-1'); r.wait(700); b('pad 1 suona'); r.wait(300); b('pad 1 suona')
    if 'out' in fw:
        r.midi(0x13,3,0,0,127,127,127,127,127,127,100,127); r.wait(300)
        for _ in range(4): b('mandata 100'); r.wait(150)
        r.midi(0x13,3,0,0,127,127,127,127,127,127,0,127); r.wait(500)
        for _ in range(3): b('mandata 0'); r.wait(300)
        r.press('sound-pad-1'); r.wait(800); b('pad fermo')
    d=r.run(tag,'tests/emulator/fixtures/cards/l6x.toml')
    for t,n in N:
        x=np.array(struct.unpack('<128f',bytes(get(d,n)['bytes']))); print('  ',t,'L %.3g R %.3g'%(abs(x[:64]).max(),abs(x[64:]).max()), x[:3])
go('/home/claude/fw/out','t13b',0)
