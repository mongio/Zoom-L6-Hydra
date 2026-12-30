from playwright.sync_api import sync_playwright
MOCK='''
(()=>{const O=[0xf0,0x52,0,0,0x4d];const pk=b=>{const o=[];for(let i=0;i<b.length;i+=7){const c=b.slice(i,i+7);let h=0;c.forEach((x,n)=>h|=(x>>7)<<(6-n));o.push(h,...c.map(x=>x&127))}return o};
const u=s=>[...s].flatMap(c=>[c.charCodeAt(0)&255,c.charCodeAt(0)>>8]);
const F=[[4,'CD 44.WAV'],[0,'Pioggia città.wav'],[4,'RADIO.WAV'],[0,'RADIO.WAV'],[4,'VENTO.WAV'],[1,'CORO.WAV'],[1,'DRONE LUNGO DEL 14 DICEMBRE.WAV'],[2,'TUONO.WAV']];window.F=F;const txt=n=>{let t='';for(let i=0;i<n.length;i+=2)t+=String.fromCharCode(n[i]|n[i+1]<<8);return t};
const E=()=>({k:0,l:127,m:127,i:16383,o:16383,s:127,d:127,n:''});
window.S={st:[0,1,0,0,0,1,1,0],pads:[1,0,0,0],al:[127,127,127],aux:[[90,64,0],[0,64,0],[40,20,0],[0,64,3],[0,64,0],[0,64,0]],sl:[[{k:2,l:49,m:1,i:200,o:500,s:0,n:'RADIO.WAV'},{k:2,l:40,m:3,i:0,o:1000,s:50,n:'PERSO.WAV'},{k:1,l:49,m:1,i:0,o:0,s:0,n:''},E()],[E(),E(),E(),E()],[E(),E(),E(),E()],[{k:2,l:49,m:1,i:200,o:500,s:0,n:'RADIO.WAV'},{k:2,l:49,m:0,i:0,o:0,s:0,n:'CORO.WAV'},{k:1,l:49,m:1,i:0,o:0,s:0,n:''},{k:1,l:49,m:1,i:0,o:0,s:0,n:''}]],sent:[],k:1,o:1,m:[0,0],v:[[1500,60,60,25,30,0,0,0],[375,45,60,70,35,100,40,50]]};
const inp={id:'i',name:'L6 for L6 Editor Port',state:'connected'},w=v=>[v&127,v>>7];
const say=(c,...d)=>setTimeout(()=>inp.onmidimessage&&inp.onmidimessage({data:new Uint8Array([...O,c,...d,0xf7])}),5);
const un=b=>{const o=[];for(let i=0;i<b.length;i+=8){const h=b[i];for(let n=0;n<7&&i+1+n<b.length;n++)o.push(b[i+1+n]|(h<<(n+1)&0x80))}return o};
const out={id:'o',name:'L6 for L6 Editor Port',state:'connected',send(m){m=[...m];const c=m[5],d=m.slice(6,-1);if(m.some((x,i)=>i&&i<m.length-1&&x>127))throw Error('byte');if(S.busy){return}if(c!==16)S.sent.push(m.slice(5,-1));
 if(c===0)say(0,3,11,0,5);
 if(c===16)say(16,...S.st,...S.pads,...S.al,...S.aux.flat(),S.k,S.o);
 if(c===17){S.st[[0,1,2][d[0]]]=d[1];say(16,...S.st,...S.pads,...S.al,...S.aux.flat(),S.k,S.o)}
 if(c===18){const s=S.sl[d[0]][d[1]];say(18,d[0],d[1],s.k,+(s.k!==2||F.some(f=>f[1]===s.n)),s.l,s.m,...w(s.i),...w(s.o),s.s,s.d??0,...pk(u(s.n)))}
 if(c===19){const t=txt(un(d.slice(11)));if(t.startsWith('CD 44.'))return say(19,d[0],d[1],6);S.sl[d[0]][d[1]]={k:d[2],l:d[3],m:d[4],i:d[5]|d[6]<<7,o:d[7]|d[8]<<7,s:d[9],d:d[10],n:t};say(19,d[0],d[1],0)}
 if(c===20){const a=d[0]|d[1]<<7;for(let n=a;n<Math.min(F.length,a+4);n++)say(20,...w(n),...w(F.length),F[n][0],...pk(u(F[n][1])))}
 if(c===24){const t=txt(un(d.slice(2)));S.conv=[d[0],d[1],t];S.busy=1;setTimeout(()=>{S.busy=0;const n='CD 44_01.WAV';F.splice(1,0,[4,n]);say(24,0,4,...pk(u(n)))},4500)}
 if(c===22){if(d[0]<3)S.al[d[0]]=d[1]}
 if(c===23)S.aux[d[0]][d[1]]=d[2]
 if(c===25){if(d[0]===0)S.m[d[1]]=d[2];if(d[0]===1){S.k=d[1];if(d[1]===1||d[1]===2)S.o=d[2]?S.o|1<<d[1]-1:S.o&~(1<<d[1]-1)}if(d[0]===2)S.v[d[1]][d[2]]=d[3]|d[4]<<7;say(25,S.k,S.o,...S.m,...S.v.flat().flatMap(w))}}};
navigator.requestMIDIAccess=async()=>({inputs:new Map([['i',inp]]),outputs:new Map([['o',out]])})})();
'''
with sync_playwright() as p:
    b=p.chromium.launch(); err=[]
    for name,w,h in (('desk',1200,1000),('tel',390,900)):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:err.append(str(e))); g.on('console',lambda m:err.append(m.text) if m.type=='error' else None)
        g.add_init_script(MOCK); g.goto('file:///home/claude/l6ext/editor/l6-editor.html'); 
        if name=='desk': g.screenshot(path='ed0.png')
        g.click('#connect'); g.wait_for_timeout(900); g.locator('#scenes button').nth(0).click(); g.wait_for_timeout(700); g.screenshot(path=f'ed-{name}.png',full_page=True)
        print(name,g.inner_text('#state'),'| overflow',g.evaluate('document.documentElement.scrollWidth>innerWidth'))
        if name=='desk':
            f=g.locator('.pad').nth(3); print('pad4 opzioni',f.locator('.file option').all_inner_texts())
            g.locator('.pad').nth(0).locator('.file').select_option(label='VENTO.WAV'); g.wait_for_timeout(700)
            print(g.evaluate('S.sl[0][0]'), g.locator('.pad').nth(0).locator('.note').inner_text())
            g.locator('.pad').nth(1).locator('.level').fill('20'); g.wait_for_timeout(600); print(g.evaluate('S.sl[0][1]'))
            g.locator('#scenes button').nth(1).click(); g.wait_for_timeout(400); print(g.inner_text('#sceneHint')); g.locator('.pad').nth(0).locator('.file').select_option(label='VENTO.WAV'); g.wait_for_timeout(600); print(g.evaluate('S.sl[1][0]'))
            g.locator('#aux button').nth(1).click(); g.wait_for_timeout(700); print(g.evaluate('S.st'), g.locator('.ch').nth(2).inner_text())
            print('fx',g.locator('#kinds .on').inner_text(),g.locator('#fx .play .top').inner_text()); g.locator('#kinds button').nth(4).click(); g.wait_for_timeout(700); print(g.locator('#kinds .on').inner_text(),g.evaluate('[S.k,S.o]'))
            g.locator('#fx input').nth(8).fill('800'); g.wait_for_timeout(300); g.locator('#fx select').first.select_option('2'); g.wait_for_timeout(300); print(g.evaluate('[S.v[1],S.m]'),g.locator('#fx output').nth(8).inner_text()); g.locator('#fx').screenshot(path='ed-fx.png')
            g.locator('.pad').nth(2).locator('.file').select_option(label='CD 44.WAV'); g.wait_for_timeout(700); print('44:',g.locator('.pad').nth(2).locator('.note').inner_text()); g.screenshot(path='ed-conv.png',full_page=True)
            g.locator('.pad').nth(2).locator('.note button').first.click(); g.wait_for_timeout(3800); print('attesa:',g.inner_text('#state'),'|',g.locator('.pad').nth(2).locator('.note').inner_text()); g.wait_for_timeout(1800); print(g.evaluate('[S.conv,S.sl[1][2]]'),g.locator('.pad').nth(2).locator('.file').input_value(), g.locator('.pad').nth(2).locator('.note').inner_text())
            with g.expect_download() as dl: g.set_input_files('#audio','/home/claude/t/src44.mp3')
            dl.value.save_as('/home/claude/t/conv.wav'); print(dl.value.suggested_filename,g.inner_text('#done'))
            g.set_input_files('#audio','/home/claude/t/t1.py'); g.wait_for_timeout(500); print(g.inner_text('#done'))
            g.select_option('#copyTo','2'); g.wait_for_timeout(900); print('copia C',g.evaluate('S.sl[2].map(x=>x.n)'), g.locator('#scenes .on').inner_text())
            g.screenshot(path='ed-desk2.png',full_page=True)
    print('errori',err); b.close()
