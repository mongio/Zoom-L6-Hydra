from playwright.sync_api import sync_playwright
import json
d=json.load(open('logs-t60/diagnostic.json')); real=[]
MOCK='''(()=>{const O=[0xf0,0x52,0,0,0x4d],w=v=>[v&127,v>>7],pk=b=>{const o=[];for(let i=0;i<b.length;i+=7){const c=b.slice(i,i+7);let h=0;c.forEach((x,n)=>h|=(x>>7)<<(6-n));o.push(h,...c.map(x=>x&127))}return o},u=s=>[...s].flatMap(c=>[c.charCodeAt(0)&255,c.charCodeAt(0)>>8]);
const F=[[['Pioggia_lunga.wav',1],['Coro lontano.WAV',3],['CAMPANA.WAV',0],['DRONE LUNGO DEL 14 DICEMBRE IN SALA PROVE.WAV',2]],[['Nastro A.wav',1],null,['Voce.wav',0],['Vento.wav',2]]];
window.M={rel:[0,5],scene:0,saved:3,card:1,rec:0,p:[0,0,0,0],k:2,o:2,v:[[1500,60,60,25,30,0,0,0],[500,45,60,70,35,100,40,50]],t0:performance.now(),got:[],dead:false,mark:5};
const ins=new Map(),outs=new Map(),m={inputs:ins,outputs:outs,onstatechange:null};window.midiMock=m;
['L6','L6','L6'].forEach((n,k)=>{const i={id:'i'+k,name:n,state:'connected',onmidimessage:null},say=(c,...d)=>setTimeout(()=>i.onmidimessage&&i.onmidimessage({data:new Uint8Array([...O,c,...d,0xf7])}),8);ins.set(i.id,i);
outs.set('o'+k,{id:'o'+k,name:n,state:'connected',send(x){x=[...x];if(x.some((b,j)=>j&&j<x.length-1&&b>127))throw Error('byte');if(k!==2||M.dead)return;const c=x[5],a=x.slice(6,-1);if(c!==0x10)M.got.push(x.slice(5,-1));
 const ours=M.k===1?M.o&1:M.k===2?M.o>>1&1:0,ms=ours?M.v[M.k-1][0]:0;
 if(c===0)say(0,3,11,...M.rel);
 if(c===0x10)say(0x10,0,1,0,0,M.scene,M.saved,M.card|M.rec<<1,0,...M.p,127,127,127,...Array(18).fill(0),M.k,M.o,...w(ms),...w(ms?Math.floor((performance.now()-M.t0)%ms):0),...w(M.mark));
 if(c===0x12){const f=F[M.scene][a[1]];say(0x12,3,a[1],f?2:1,1,49,f?f[1]:1,0,0,0,0,0,4,...(f?pk(u(f[0])):[]))}
 if(c===0x19){if(a[0]===1){M.k=a[1];if(M.k===1||M.k===2)M.o=a[2]?M.o|1<<M.k-1:M.o&~(1<<M.k-1)}if(a[0]===2)M.v[a[1]][a[2]]=a[3]|a[4]<<7;say(0x19,M.k,M.o,0,0,...M.v.flat().flatMap(w))}
 if(c===0x1a){if(a[0]===0&&a[2]&&M.saved>>a[1]&1){M.scene=a[1];M.mark++;M.k=a[1]?1:2;M.o=3;M.p=[0,0,0,0]}if(a[0]===1){const mo=F[M.scene][a[1]][1];if(mo===2)M.p[a[1]]=a[2];else if(a[2])M.p[a[1]]=mo===3&&M.p[a[1]]===1?2:M.p[a[1]]===1?0:1}}}})});
navigator.requestMIDIAccess=async()=>m})()'''
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    for n,w,h in (('tel',384,760),('basso',360,620),('orizz',760,350),('tabv',800,1220),('tabo',1280,752)):
        c=b.new_context(viewport={'width':w,'height':h},has_touch=True,is_mobile=True); g=c.new_page(); g.on('pageerror',lambda e:er.append(str(e))); g.add_init_script(MOCK); g.goto('file:///home/claude/l6ext/live/index.html')
        if n=='tel': g.screenshot(path='lv-gate.png')
        g.locator('#go').tap(); g.wait_for_timeout(2300); g.locator('.pad').nth(0).tap(); g.locator('.pad').nth(1).tap(); g.wait_for_timeout(250); g.locator('.pad').nth(1).tap(); g.wait_for_timeout(300)
        ov=g.evaluate("[...document.querySelectorAll('button,.sl,#name,#more,#tempo')].filter(e=>e.offsetParent&&(e.scrollWidth>e.clientWidth+1||e.getBoundingClientRect().bottom>innerHeight+1||e.getBoundingClientRect().right>innerWidth+1)).map(e=>(e.id||e.className)+':'+e.textContent.slice(0,24))")
        g.screenshot(path=f'lv-{n}.png'); print(n,ov,'|',g.inner_text('#more'),g.inner_text('#bpm'),g.locator('.pad .m').all_inner_texts())
        if n!='tel': c.close(); continue
        g.evaluate('M.got=[]'); bx=g.locator('.pad').nth(3).bounding_box(); g.mouse.move(bx['x']+40,bx['y']+40); g.mouse.down(); g.wait_for_timeout(300); a=g.evaluate('M.p[3]'); g.mouse.up(); g.wait_for_timeout(300); print('tieni',a,g.evaluate('[M.p[3],M.got]'))
        s=g.locator('.sl').nth(2).bounding_box(); g.evaluate('M.got=[]'); g.mouse.move(s['x']+100,s['y']+20); g.mouse.down(); g.mouse.move(s['x']+140,s['y']+20,steps=12); g.wait_for_timeout(120); g.mouse.up(); g.wait_for_timeout(150); print('cursore',g.evaluate('[M.v[1][7],M.got.length]'),g.locator('.sl').nth(2).inner_text().split())
        print('scena C spenta',g.locator('#scenes button').nth(2).is_disabled()); g.locator('#scenes button').nth(1).tap(); g.wait_for_timeout(500); print('B',g.inner_text('#scene'),g.inner_text('#name'),g.inner_text('#bpm'),g.locator('.pad .n').all_inner_texts(),g.evaluate('M.got.filter(x=>x[0]===26)'))
        g.locator('.sl').nth(3).tap(); g.wait_for_timeout(200); print('hold',g.evaluate('M.v[0][7]'),g.locator('.sl').nth(3).inner_text().split()); g.locator('#kinds button').nth(5).tap(); g.wait_for_timeout(400); print(g.inner_text('#name'),g.inner_text('#bpm'),g.inner_text('#sl'))
        g.evaluate('M.k=2;M.rec=1'); g.wait_for_timeout(400); print('dal mixer',g.inner_text('#name'),g.inner_text('#more')); g.evaluate('M.rec=0')
        g.locator('#lock').tap(); g.evaluate('M.got=[]'); g.wait_for_timeout(200); g.touchscreen.tap(bx['x']+40,bx['y']+40); g.wait_for_timeout(200); print('bloccato',g.evaluate('M.got.length'),g.inner_text('#more')); g.locator('#lock').tap()
        g.evaluate('M.dead=true'); g.wait_for_timeout(2200); print('staccata',g.inner_text('#more')); g.evaluate('M.dead=false'); g.wait_for_timeout(4500); print('torna',g.inner_text('#more'))
        g2=c.new_page(); g2.add_init_script(MOCK+';M.rel=[0,4]'); g2.goto('file:///home/claude/l6ext/live/index.html'); g2.locator('#go').tap(); g2.wait_for_timeout(2300); print('0.4:',g2.inner_text('#say')); g2.add_init_script('navigator.requestMIDIAccess=undefined'); g2.reload(); g2.locator('#go').tap(); print('iphone:',g2.inner_text('#say')); c.close()
    print('errori',er); b.close()
