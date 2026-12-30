# Preset di OCTO: banchi, salva, svuota, scheda, riavvio, REC; MIDI da Mixer Control e da MIDI IN.
from emu import *
import sys
def octo(b):
    b=b[2:]; w=lambda i:b[i]|b[i+1]<<7; f=b[39]
    return dict(on=b[0],pre=b[10],liv=list(b[11:15]),filt=b[18],note=[w(31+2*i) for i in range(4)],hold=f>>1&1,mod=f>>2,suona=bin(b[41]),banco=b[44],bcorr=b[45],can=b[46],ser=b[47],nome=bytes(b[48:56]).decode())
def lst(b):
    b=b[2:]
    if b[0]: return dict(cosa=b[0],esito=b[1])
    return (b[1],b[2],[bytes(b[3+8*i:11+8*i]).decode() if b[3+8*i] else '-' for i in range(16)])
c,s=fresh(); q=[]
if len(sys.argv)>1: subprocess.run(['mcopy','-o','-i',c,'/home/claude/src/c/banchi/OCTO02.BIN','::/OCTO03.BIN'])
r=R(); r.wait(9000); r.usb(); r.wait(300)
O=lambda t,*a:q.append((t,r.midi(0x1b,*a,ms=120),octo)); L=lambda t,*a:q.append((t,r.midi(0x1c,*a,ms=700),lst)); T=lambda x:list(x.encode())
O('primo sguardo'); r.wait(300); O('poi'); L('elenco')
O('acceso',0,1); O('filtro 33',1,7,33,0); L('salva 9 MIO',1,8,*T('Mio 1')); O('dopo'); L('elenco'); L('svuota 2',2,1); L('posto 40',1,40,65); L('banco 2',3,1); L('elenco'); O('carica 3',2,2); O('vuoto 30',2,29); L('banco 5',3,4); L('elenco'); L('salva b5 p1',1,0,*T('CINQUE')); L('banco 17',3,16); L('banco 3',3,2); L('elenco')
L('banco 1',3,0); L('elenco'); O('carica 9',2,8)
r.press('rec-record'); r.wait(1500); L('salva in REC',1,3,*T('NO')); L('banco in REC',3,1); r.press('rec-record'); r.wait(3000); L('salva dopo',1,3,*T('SI')) 
O('hold via',5,0); M=lambda t,*b:(q.append((t,r.midi(0,raw=list(b),ms=60,cable=1),list)),O('  '+t))
M('nota 60 can 8',0x97,60,127); M('nota 64',0x97,64,20); M('off 60',0x87,60,0); M('pedale',0xb7,64,127); M('off 64',0x97,64,0); M('pedale su',0xb7,64,0); M('can 1: niente',0x90,60,100); M('CC106 filtro',0xb7,106,127); M('PC 1',0xc7,0); M('CC0 banco 2',0xb7,0,1); M('PC 5',0xc7,4)
D=lambda t,*b:(r.step('memory-write',name=r.name('w'),address=0x81fd0000,bytes=list(b)),r.step('firmware-call',name=r.name('call'),address=0x8003cb08,args=[0,0x81fd0000,len(b)]),r.wait(150),O('DIN '+t))
O('canale 3',8,3); M('can 3',0x92,57,99); M('can 8 ora no',0x97,40,99); M('tutto giu',0xb2,123,0); O('hold',5,1)
r.wait(20000); O("fine"); h=r.heap()
d=runx(r,'t90',c,s); pr(d,q); print(get(d,h)['heap'])
print(subprocess.run(['mdir','-i',c,'::'],capture_output=True,text=True).stdout)
r=R(); r.wait(9000); r.usb(); r.wait(300); q=[]
O('RIACCESO'); r.wait(300); O('poi'); L('elenco'); d=runx(r,'t90b',c,s); pr(d,q)
