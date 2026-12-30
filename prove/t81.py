from emu import *
def f(b): b=b[2:]; return bin(b[41])
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=120),f))
O('on',0,1); O('hold via',5,0); O('voce4',3,3,1); r.wait(3500); O('sparita'); O('ancora'); O('tasto',6,60,1); r.wait(3500); O('sparita')
r.hold('mode.pan',True); r.wait(100); r.hold('mode.pan',False); r.hold('channel.2.mute',True); r.wait(3000); O('mute 2 tenuto 3 s'); r.hold('channel.2.mute',False); r.wait(200); O('su')
d=r.run('t81','tests/emulator/fixtures/cards/l6y.toml'); pr(d,q)
