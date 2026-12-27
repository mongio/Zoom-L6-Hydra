import json,subprocess,os,shutil,sys,hashlib,time
T='/home/claude/src/a'
OUT='/home/claude/fw/out'
def pack(bs):
    o=[]
    for i in range(0,len(bs),7):
        c=bs[i:i+7];h=0
        for n,b in enumerate(c): h|=(b>>7)<<(6-n)
        o+= [h]+[b&127 for b in c]
    return o
def unpack(bs):
    o=[]
    for i in range(0,len(bs),8):
        h=bs[i]
        for n,b in enumerate(bs[i+1:i+8]): o.append(b|((h<<(n+1))&0x80))
    return bytes(o)
class R:
    def __init__(s,fw=OUT): s.steps=[];s.n=0;s.fw=fw
    def step(s,action,**f):
        def v(x):
            return json.dumps(x)
        s.steps.append('[[step]]\naction = "%s"\n'%action+'\n'.join(f'{k} = {v(x)}' for k,x in f.items()))
    def name(s,p): s.n+=1; return f'{p}-{s.n:03d}'
    def wait(s,ms): s.step('wait',guest_ms=ms)
    def press(s,c,ms=100): s.hold(c,True); s.wait(ms); s.hold(c,False)
    def hold(s,c,on): s.step('button',control=c,pressed=on)
    def mem(s,a,l,n='mem'):
        n=s.name(n); s.step('memory',name=n,address=a,length=l); return n
    def heap(s): n=s.name('heap'); s.step('heap',name=n); return n
    def snap(s,n='snap'): n=s.name(n); s.step('snapshot',name=n); return n
    def usb(s): s.step('usb-descriptors',name=s.name('usb'))
    def midi(s,cmd,*data,packed=None,ms=400,raw=None,cable=2):
        n=s.name('midi')
        b=raw or [0xf0,0x52,0,0,0x4d,cmd,*data]+(pack(packed) if packed is not None else [])+[0xf7]
        s.step('usb-midi',name=n,cable=cable,send=b,listen_ms=ms); return n
    def enc(s,ch,st): s.step('encoder',channel=ch,steps=st)
    def run(s,tag,card,wall=1500,env={}):
        sha=hashlib.sha256(open(s.fw+'/main_firmware.bin','rb').read()).hexdigest()
        rec=f'version = 1\nmodel = "l6"\nmain_sha256 = "{sha}"\nstate = "tests/emulator/fixtures/states/l6-setup-complete.toml"\ncard = "{card}"\nwall_timeout_s = {wall}\n\n'+'\n\n'.join(s.steps)+'\n'
        open(f'/home/claude/t/{tag}.toml','w').write(rec)
        logs=f'/home/claude/t/logs-{tag}'; shutil.rmtree(logs,ignore_errors=True)
        e=dict(os.environ,RUSTUP_TOOLCHAIN='stable',RUSTC_BOOTSTRAP='1',L6_AUDIODEV='none,id=l6',**env)
        t=time.time()
        p=subprocess.run([T+'/target/release/l6dbg','run',f'/home/claude/t/{tag}.toml','--firmware-dir',s.fw,'--qemu',T+'/emulator/qemu/build-source/build/qemu-system-arm','--logs',logs],cwd=T,env=e,capture_output=True,text=True)
        print(tag,'exit',p.returncode,round(time.time()-t),'s')
        try: d=json.load(open(logs+'/diagnostic.json'))
        except Exception as x: print(p.stderr[-3000:]); raise
        if p.returncode: print(p.stderr[-1500:])
        return d
def show(d,skip=('usb-descriptors','wait')):
    for e in d['events']:
        o=e['observation'] if 'observation' in e else e
        if o.get('action') in skip: continue
        a=o.get('action')
        if a=='usb-midi':
            m=o.get('messages',o.get('received',o))
            print(e['guest_ms'],a,o.get('name'),json.dumps(m)[:700])
        elif a=='snapshot': print(e['guest_ms'],a,o.get('name'),json.dumps(o)[:900])
        else: print(e['guest_ms'],json.dumps({k:v for k,v in o.items() if k not in('input_ack',)})[:400])
    if d.get('error'): print('ERR',d['error'])
def get(d,name):
    for e in d['events']:
        o=e['observation']
        if o.get('name')==name: return o
def replies(d,name):
    o=get(d,name); m=o.get('messages',o.get('received'))
    b=bytes.fromhex(''.join(x['bytes'] for x in m if x['cable']==2)); r=[];i=0
    while 0xf7 in b[i:]:
        j=b.index(0xf7,i); r.append(b[i:j+1]); i=j+1
    return [x[4:-1] for x in r if x[:5]==b'\xf0\x52\0\0\x4d']
def status(b):
    b=b[2:]
    return dict(stereo=b[0],on=b[1],change=b[2],alone=b[3],scene=b[4],saved=b[5],card=b[6],missing=b[7],pads=list(b[8:12]),alones=list(b[12:15]),aux=[tuple(b[15+3*i:18+3*i]) for i in range(6)])
def slot(b):
    b=b[2:]
    return dict(scene=b[0],pad=b[1],kind=b[2],found=b[3],level=b[4],mode=b[5],fin=b[6]|b[7]<<7,fout=b[8]|b[9]<<7,send=b[10],name=unpack(b[11:]).decode('utf-16le'))
def wslot(r,scene,pad,kind,name='',level=49,mode=1,fin=0,fout=0,send=0,ms=700):
    return r.midi(0x13,scene,pad,kind,level,mode,fin&127,fin>>7,fout&127,fout>>7,send,packed=name.encode('utf-16le'),ms=ms)
def runx(r,tag,card,state,env={},wall=1500,cont=False):
    """forma esplicita: scheda e memoria interna restano (card e state)"""
    sha=hashlib.sha256(open(r.fw+'/main_firmware.bin','rb').read()).hexdigest()
    rec=f'version = 1\nmodel = "l6"\nmain_sha256 = "{sha}"\nwall_timeout_s = {wall}\n\n'+'\n\n'.join(r.steps)+'\n'
    open(f'/home/claude/t/{tag}.toml','w').write(rec)
    logs=f'/home/claude/t/logs-{tag}'; shutil.rmtree(logs,ignore_errors=True)
    e=dict(os.environ,RUSTUP_TOOLCHAIN='stable',RUSTC_BOOTSTRAP='1',L6_AUDIODEV='none,id=l6',**env); t=time.time()
    p=subprocess.run([T+'/target/release/l6dbg',f'/home/claude/t/{tag}.toml','--no-auto-setup','--state-dir',state,'--sd-image',card,'--gdb-socket',f'/tmp/g-{tag}.sock','--qemu',T+'/emulator/qemu/build-source/build/qemu-system-arm','--firmware-dir',r.fw,'--logs',logs],cwd=T,env=e,capture_output=True,text=True)
    print(tag,'exit',p.returncode,round(time.time()-t),'s')
    if p.returncode: print(p.stderr[-2500:])
    d=json.load(open(logs+'/diagnostic.json'))
    if d['error']: print('ERR',d['error'])
    return d
def fresh():
    s='/home/claude/t/st'; shutil.rmtree(s,ignore_errors=True); shutil.copytree('/home/claude/t/logs-t20/state',s)
    c='/home/claude/t/card.img'; subprocess.run(['cp','--sparse=always','/home/claude/t/logs-t1/card.img',c],check=True)
    return c,s
def pr(d,q):
  for t,n,fn in q:
    try: print(t,[fn(x) if fn is not list else list(x)[4:] for x in replies(d,n)])
    except Exception as x: print(t,'??',x)
# --- messaggi della 0.2
def slot(b):
    b=b[2:]
    return dict(scene=b[0],pad=b[1],kind=b[2],found=b[3],level=b[4],mode=b[5],fin=b[6]|b[7]<<7,fout=b[8]|b[9]<<7,send=b[10],dir=b[11],name=unpack(b[12:]).decode('utf-16le'))
def wslot(r,scene,pad,kind,name='',level=49,mode=1,fin=0,fout=0,send=0,ms=700,dir=127):
    return r.midi(0x13,scene,pad,kind,level,mode,fin&127,fin>>7,fout&127,fout>>7,send,dir,packed=name.encode('utf-16le'),ms=ms)
def filemsg(b):
    b=b[2:]; return (b[0]|b[1]<<7,b[2]|b[3]<<7)+((b[4],unpack(b[5:]).decode('utf-16le')) if len(b)>4 else ())
def conv(b):
    b=b[2:]; return (b[0],)+((b[1],unpack(b[2:]).decode('utf-16le')) if len(b)>1 else ())
def cv(r,dir,opt,name,ms=20000): return r.midi(0x18,dir,opt,packed=name.encode('utf-16le'),ms=ms)
def efx(b):
    b=b[2:]; v=[b[i]|b[i+1]<<7 for i in range(4,36,2)]
    return dict(tipo=b[0],nostri=b[1],modi=list(b[2:4]),TL=v[:8],SC=v[8:])
