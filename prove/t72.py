# Protezione, con l'orologio di SysTick al posto di DWT (firmware in fw/clk).
from emu import *
def octo(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7
    return dict(acceso=b[0],livello=b[1],totale=w(2),blocco=w(4),peggio=w(6),octo=w(8))
r=R('/home/claude/fw/clk'); r.wait(9000); r.usb(); r.wait(300); q=[]
O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=200),octo))
O('ACCESO',0,1)
for i in range(4): r.wait(1000); O(f'{i+1} s')
P=r.mem(0x20015e10,4)
O('troppo solo col delay',1,23,950&127,950>>7)
for i in range(5): r.wait(300); O(f'  +{i}')
O('troppo sempre',1,23,960&127,960>>7)
for i in range(6): r.wait(120); O(f'  +{i}')
O('tolto',1,23,500&127,500>>7); r.wait(1500); O('dopo'); P2=r.mem(0x20015e10,4)
O('RIACCESO',0,1); r.wait(2500); O('dopo'); q.append(('vivo',r.midi(0x10),status))
d=r.run('t72','tests/emulator/fixtures/cards/l6y.toml'); print(d['error']); pr(d,q); print([bytes(get(d,x)['bytes']).hex() for x in (P,P2)])
