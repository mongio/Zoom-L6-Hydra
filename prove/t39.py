from emu import *
r=R(); r.wait(9000); r.usb(); r.wait(300); S=[]
def tempo(v): r.midi(0x19,2,1,0,v&127,v>>7)
r.midi(0x19,1,2,1); r.wait(900); tempo(500); r.wait(300); r.press('tap',60); T=r.mem(0x807cf950,16); r.wait(3400)
def serie(t,n,w):
    for i in range(n): S.append((t,r.mem(0x807cf954-0,4),r.snap(),r.mem(0x8051639c+2*0x1a,2))); r.wait(w)
serie('500',150,5)
tempo(20); r.wait(400); serie('20',100,5)
d=r.run('t39','tests/emulator/fixtures/cards/l6y.toml',wall=3000)
for q in('500','20'):
    p=None; print(q)
    for t,a,n,m in S:
        if t!=q: continue
        L=get(d,n)['indicator_levels']; tk=int.from_bytes(bytes(get(d,a)['bytes']),'little'); v=(L[0][13],L[1][12],bytes(get(d,m)['bytes']).hex())
        if v!=p: print('  tick',tk,'TAP',v[0],'Spring',v[1],'buf',v[2]); p=v
