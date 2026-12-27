from emu import *
import struct
c,s=fresh(); subprocess.run(['cp','/home/claude/fw/out/main_firmware.bin','/tmp/x']); 
def reinst(s):
    # il firmware appena costruito nella NOR (0x50000), con il suo piede
    n=bytearray(open(s+'/main-nor.bin','rb').read()); m=open('/home/claude/fw/out/main_firmware.bin','rb').read(); t=open('/home/claude/fw/out/main_trailer.bin','rb').read()
    return n,m,t
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
wslot(r,0,1,2,'DUE B.WAV',49,3,100,500,75); wslot(r,2,0,2,'uno b.wav',49,1,0,0,0); r.midi(0x11,0,1); r.midi(0x11,2,1)
r.press('scene-a',1500); r.wait(900); q.append(('A dopo tenuto: resta quella scritta',r.midi(0x12,0,1),slot)); q.append(('ora 2',r.midi(0x12,3,1),slot)); q.append(('C1 nome',r.midi(0x12,2,0),slot)); q.append(('st',r.midi(0x10),status))
r.press('scene-b',1500); r.wait(900); q.append(('B nuova prende i pad',r.midi(0x12,1,1),slot))
r.press('mode.level'); r.wait(12000)
i1=r.mem(0x803309a0,4096); i2=r.mem(0x803319a0,0x7c4)
d=r.run('t9','tests/emulator/fixtures/cards/l6x.toml')
exec(open('t7.py').read().split("def pr(d,q):")[0].split("def ")[0]) if 0 else None
def pr(d,q):
  for t,n,fn in q: print(t,[fn(x) for x in replies(d,n)])
pr(d,q)
img=bytes(get(d,i1)['bytes']+get(d,i2)['bytes']); print(len(img)); print('byte nostri',img[0xf1e+5:0xf1e+0x15].hex())
st='logs-t9/state'; nor=bytearray(open(st+'/resource-nor.bin','rb').read())
for b in (0x3fb000,0x3fd000): print(hex(b),nor[b:b+16].hex(), nor[b+0x17c4-8:b+0x17c4+24].hex())
open('img.bin','wb').write(img)
