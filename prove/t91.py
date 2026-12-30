# MIDI IN di OCTO: byte sciolti, running status, clock in mezzo.
from emu import *
def octo(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return [w(31+2*i) for i in range(4)],bin(b[41])
import sys
for prova in ([(0x97,0xf8,55,0xf8,90)],[(0x97,50),(100,52),(99,50,0)],[(0xf0,1,2,0xf7,60,60),(0x92,57,99)]):
    r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
    O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=120),octo))
    O('on',0,1); O('hold via',5,0)
    for b in prova: r.step('memory-write',name=r.name('w'),address=0x81fd0000,bytes=list(b)); r.step('firmware-call',name=r.name('call'),address=0x8003cb08,args=[0,0x81fd0000,len(b)]); r.wait(400); O(str(b))
    d=r.run('t91','tests/emulator/fixtures/cards/l6y.toml'); pr(d,q)
