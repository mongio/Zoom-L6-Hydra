from playwright.sync_api import sync_playwright
MOCK='''(()=>{const O=[0xf0,0x52,0,0,0x4d];window.M={play:0,pag:1,sky:0,w:[0,3,1,9],held:0,hot:0,turn:0,octo:1,cpu:412,at:[.86,.4,.55,.1,.8,.3],v:[[25,0,10,70,1,0,0,1],[20,0,26,62,2,0,0,1],[28,0,42,48,1,20,0,1],[22,1,0,40,3,10,0,1],[15,2,70,78,1,0,0,1],[12,4,80,66,1,0,0,1]],sent:[],vo:[[52,10,64,64,110,12],[8,4,56,70,90,0],[118,120,84,50,127,40]],old:window.OLD,dead:0,rel:window.REL??12};
const hz=v=>v?Math.sign(v)*4*2**((Math.abs(v)-63)/62*7.9):0;let t=performance.now();
setInterval(()=>{const n=performance.now();M.at=M.at.map((a,i)=>M.play&&!(M.held>>i&1)?((a+hz(M.v[i][0])*(n-t)/1000)%1+1)%1:a);t=n},10);
const inp={id:'i',name:'L6 MIDI 3',state:'connected'},w=v=>[v&127,v>>7&127];const say=(...d)=>setTimeout(()=>inp.onmidimessage&&inp.onmidimessage({data:new Uint8Array([...O,...d,0xf7])}),4);
const out={id:'o',name:'L6 MIDI 3',state:'connected',send(m){m=[...m];if(M.dead)return;if(m.some((x,i)=>i&&i<m.length-1&&(x>127||x<0||x!==Math.trunc(x))))throw M.bad=m;const c=m[5],d=m.slice(6,-1);if(c===0)return say(0,3,11,0,M.rel);if(c!==0x1e)return;if(d.length)M.sent.push(d);
if(d[0]===0)M.play=d[1];if(d[0]===1)M.v[d[1]][d[2]]=d[3]-(d[2]===0||d[2]===6?64:0);if(d[0]===2)M.sky=d[1];if(d[0]===3)M.at=M.at.map(()=>0);if(d[0]===4)M.held=d[2]?M.held|1<<d[1]:M.held&~(1<<d[1]);if(d[0]===5)M.at[d[1]]=((M.at[d[1]]+((d[2]|d[3]<<7)-8192)/8192)%1+1)%1;if(d[0]===6)M.w[d[1]]=d[2];if(d[0]===7)M.pag=d[1];if(d[0]===8)M.vo[M.sky][d[1]]=d[2];
say(0x1e,M.play,M.pag,M.sky,...M.w,M.held,M.hot,M.turn,M.octo,...w(M.cpu),...M.at.flatMap(a=>w(a*16384&16383)),...M.v.flatMap(v=>v.map((x,k)=>x+(k===0||k===6?64:0))),...(M.old?[]:[...M.vo[M.sky],...M.vo[M.sky].map(x=>Math.min(127,x+9))]))}};
navigator.requestMIDIAccess=async()=>({inputs:new Map([['i',inp]]),outputs:new Map([['o',out]])})})();'''
D='/home/claude/t/'
with sync_playwright() as p:
    b=p.chromium.launch(); err=[]
    for n,w,h in (('tel',390,780),('basso',360,600),('orizz',800,360),('tab',1280,800),('tabv',800,1280)):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:err.append(n+str(e))); g.on('console',lambda m:err.append(m.text) if m.type=='error' and 'manifest' not in m.text and 'CORS' not in m.text and 'ERR_FAILED' not in m.text else None)
        g.add_init_script(MOCK); g.goto('file:///home/claude/l6ext/orbite/index.html'); g.wait_for_timeout(200); g.screenshot(path=D+f'or-{n}-gate.png')
        gate=g.evaluate("$('gate').scrollHeight>innerHeight"); g.click('#go'); g.wait_for_timeout(500); g.click('#play'); g.wait_for_timeout(1500)
        err_=g.evaluate("Math.max(...o.map((a,i)=>{let d=a.at-M.at[i];d-=Math.round(d);return Math.abs(d)}))")
        print(n,'gate scorre',gate,'aperta',g.is_hidden('#gate'),'suona',g.evaluate('[playing,M.play]'),'scarto %.3f'%err_,'overflow',g.evaluate("[document.documentElement.scrollWidth>innerWidth,[...document.querySelectorAll('#app button')].filter(b=>b.scrollWidth>b.clientWidth+1).map(b=>b.textContent)]")); g.screenshot(path=D+f'or-{n}.png')
        if n=='tel':
            k=g.locator('.k').nth(1).bounding_box(); g.mouse.move(k['x']+20,k['y']+40); g.mouse.down(); g.mouse.move(k['x']+20,k['y']+10,steps=6); g.mouse.up(); g.wait_for_timeout(700); print('manopola',g.evaluate('[M.v[1][0],o[1].speed]'))
            g.locator('#pages button').nth(7).click(); g.wait_for_timeout(600); print('pagina',g.evaluate('[M.pag,page]')); g.evaluate('M.pag=3;M.v[2][2]=99;M.turn++;M.hot=2'); g.wait_for_timeout(600); print('dal mixer',g.evaluate('[page,o[2].value,shown&&shown.i]'))
            m=g.locator('#mutes button').nth(0).bounding_box(); g.mouse.move(m['x']+20,m['y']+20); g.mouse.down(); g.wait_for_timeout(600); print('mano',g.evaluate('M.held')); g.mouse.up(); g.wait_for_timeout(200); g.locator('#mutes button').nth(4).click(); g.wait_for_timeout(300); print('lasciata, 5 spento',g.evaluate('[M.held,M.v[4][7]]'))
            q=g.evaluate("[W/2+R[5]*Math.cos(o[5].at*TAU-TAU/4),H/2+R[5]*Math.sin(o[5].at*TAU-TAU/4)]"); c=g.locator('#cv').bounding_box(); a0=g.evaluate('M.at[5]'); g.mouse.move(c['x']+q[0],c['y']+q[1]); g.mouse.down(); g.mouse.move(c['x']+195,c['y']+c['height']/2+170,steps=12); g.wait_for_timeout(300); print('girato',a0,g.evaluate('[M.at[5],o[5].at,M.held]')); g.mouse.up(); g.wait_for_timeout(300); print('mano via',g.evaluate('M.held'))
            g.locator('button.sky').nth(2).click(); g.wait_for_timeout(200); print('cielo',g.evaluate('M.sky')); g.evaluate('M.sky=0'); g.wait_for_timeout(700); g.click('#more'); g.select_option('#scale','Slendro'); g.select_option('#out','2'); g.wait_for_timeout(400); print('opzioni',g.evaluate('M.w'),g.inner_text('#info'),'|',g.inner_text('#more') if g.is_visible('#more') else ''); g.screenshot(path=D+'or-set.png'); g.click('#done'); g.click('#tap'); g.wait_for_timeout(100)
            g.evaluate('M.dead=1'); g.wait_for_timeout(2200); print('perso',g.evaluate("$('app').className")); g.evaluate('M.dead=0'); g.wait_for_timeout(3000); print('ritrovato',g.evaluate("$('app').className"),g.evaluate('M.bad'))
        g.locator('#pages button',has_text='VOCE').click(); g.wait_for_timeout(500); g.locator('.k').nth(0).focus(); [g.keyboard.press('ArrowUp') for _ in range(9)]; g.wait_for_timeout(600); print('voce',g.evaluate('[M.pag,page,M.vo,VOICES]')); g.screenshot(path=D+f'or-{n}-voce.png')
        g.evaluate('M.pag=1'); g.wait_for_timeout(700); print('torna',g.evaluate('page'))
        g.close()
    g=b.new_page(viewport={'width':390,'height':780}); g.add_init_script('window.OLD=1;window.REL=11;'+MOCK); g.goto('file:///home/claude/l6ext/orbite/index.html#go'); g.wait_for_timeout(1200); print('0.11, VOCE visibile',g.locator('#pages button',has_text='VOCE').is_visible()); g.close()
    g=b.new_page(viewport={'width':390,'height':780}); g.on('pageerror',lambda e:err.append(str(e))); g.add_init_script(MOCK); g.goto('file:///home/claude/l6ext/orbite/index.html#go'); g.wait_for_timeout(900); print('con #go da sola',g.is_hidden('#gate'))
    g.add_init_script('window.REL=9;'+MOCK); g.reload(); g.wait_for_timeout(900); print(g.inner_text('#say')); g.click('#try'); g.wait_for_timeout(4500); g.locator('button.sky').nth(2).click(); g.wait_for_timeout(2500); print('prova',g.is_hidden('#gate'),g.evaluate('[playing,ringing.length]'))
    print(err)
