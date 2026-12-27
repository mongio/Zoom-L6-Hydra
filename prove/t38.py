from emu import *
r=R(); r.wait(9000); r.usb(); r.wait(300); S=[]
r.midi(0x19,1,2,1); r.wait(900)
r.midi(0x19,2,1,0,1000&127,1000>>7); r.wait(300)
r.press('tap',60); r.wait(3400)
def serie(t,n,w):
    for i in range(n): S.append((t,r.snap())); r.wait(w)
serie('SCIA 1000',60,20)
r.midi(0x19,1,3,0); r.wait(700); serie('Delay',12,50)
r.midi(0x19,1,0,0); r.wait(700); serie('Hall',6,50)
r.midi(0x19,1,1,1); r.wait(700); r.midi(0x19,1,1,0); r.wait(700); serie('Room',6,50)
d=r.run('t38','tests/emulator/fixtures/cards/l6y.toml',wall=3000); print(d['error'])
p=None; base=[get(d,n)['indicator_levels'] for t,n in S if t=='SCIA 1000']
var={(i,j) for L in base for i in range(8) for j in range(24) if L[i][j]!=base[0][i][j]}; print('variano',var)
print(get(d,S[0][1]).keys())
for t in ('SCIA 1000','Delay','Hall','Room'):
    print(t,'Spring/Room',''.join('#' if get(d,n)['indicator_levels'][1][12 if t!='Room' else 13] else '.' for q,n in S if q==t))
    for v in var: print('   ',v,''.join('#' if get(d,n)['indicator_levels'][v[0]][v[1]] else '.' for q,n in S if q==t))
