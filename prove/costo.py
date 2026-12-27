from emu import *
import struct,sys
from unicorn import *; from unicorn.arm_const import *
import numpy as np
NAMES=['Hall','Room','TIMELAG','Spring','SCIA','Delay','Echo']
REG=[(0x809c5000,0xbd000),(0x8042a000,0x1000),(0x8032d000,0x2000),(0x80330000,0x5000),(0x20000000,0x19000),(0x800e0000,0x10000),(0x807d0000,0x8000)]
k=int(sys.argv[1]); r=R(); r.wait(9000); r.usb(); r.wait(300)
wslot(r,3,0,2,'UNO A.WAV',49,1,0,0,100); r.press('sound-pad-1'); r.wait(300)
for _ in range(k): r.press('efx-type',120); r.wait(1300)
D=[(a+o,r.mem(a+o,4096)) for a,n in REG for o in range(0,n,4096)]
d=r.run(f'costo{k}','tests/emulator/fixtures/cards/l6y.toml',wall=3000)
uc=Uc(UC_ARCH_ARM,UC_MODE_THUMB|UC_MODE_MCLASS); uc.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
uc.mem_map(0x80000000,0x2000000); uc.mem_map(0x20000000,0x400000); uc.mem_map(0,0x100000); uc.mem_map(0xe0000000,0x100000)
uc.mem_write(0x80001000,open('/home/claude/fw/out/main_firmware.bin','rb').read()); uc.mem_write(0x20220000,open('/home/claude/re/dsp.bin','rb').read())
for a,n in D: uc.mem_write(a,bytes(get(d,n)['bytes']))
uc.mem_write(0xe000ed88,struct.pack('<I',0xf<<20)); uc.reg_write(UC_ARM_REG_FPEXC,0x40000000)
rd=lambda a: struct.unpack('<I',uc.mem_read(a,4))[0]
cb,ctx,desc=rd(0x8042a198),rd(0x8042a190),rd(0x8042a194); buf=rd(desc+4)
class C:
    def __init__(s): s.w=[[] for _ in range(256)]; s.m=0
    def t(s,a):
        l=a>>5; q=s.w[l&255]
        if l in q: q.remove(l)
        else:
            s.m+=1
            if len(q)>3: q.pop(0)
        q.append(l)
st={}
def code(u,a,n,x):
    st['i']+=1
    if a>=0x80000000 or 0x20200000<=a<0x20300000: st['I'].t(a)
def data(u,t,a,n,v,x):
    if a>=0x80000000 or 0x20200000<=a<0x20300000:
        for q in {a>>5,(a+n-1)>>5}: st['D'].t(q<<5)
uc.hook_add(UC_HOOK_CODE,code); uc.hook_add(UC_HOOK_MEM_READ|UC_HOOK_MEM_WRITE,data)
rng=np.random.default_rng(1); R_=[]
for b in range(12):
    x=(rng.normal(0,.1,64)).astype('<f4').tobytes(); uc.mem_write(buf,x+x)
    st.update(i=0,I=C(),D=C())      # cache fredda a ogni blocco: caso peggiore
    uc.reg_write(UC_ARM_REG_SP,0x203ff000); uc.reg_write(UC_ARM_REG_LR,0x81ffff01); uc.reg_write(UC_ARM_REG_R0,ctx); uc.reg_write(UC_ARM_REG_R1,desc)
    uc.emu_start(cb|1,0x81ffff00); R_.append((st['i'],st['I'].m,st['D'].m))
a=np.array(R_[2:]); m=a.mean(0); mx=a.max(0); out=np.frombuffer(uc.mem_read(buf,512),'<f4')
cy=m[0]*0.75+(m[1]+m[2])*45
print(f'COSTO {NAMES[k]:8s} cb {cb:x} istruzioni {m[0]:.0f} (max {mx[0]}) righe codice {m[1]:.0f} righe dati {m[2]:.0f} stima {cy/800000*100:.1f}% di 600 MHz  uscita {abs(out).max():.3f}')
