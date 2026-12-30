# Pagina OCTO con un mixer finto.
import re
from playwright.sync_api import sync_playwright
m=re.search(r"MOCK='''(.*?)'''",open('live.py').read(),re.S).group(1)
m=m.replace("rel:[0,5]","rel:[0,8],oc:{on:0,l:0,pr:0,f:3,pg:1,s:15,h:0,n:0,cpu:820,t:0,v:[60,60,60,60,25,25,30,70,25,25,45,45,35,45,25,20,0,20,60,20,380,451,500,572]}")
m=m.replace("if(c===0x1a)","""if(c===0x1b){const q=M.oc,bit=(b,x)=>q.f=x?q.f|b:q.f&~b;if(a[0]===0)q.on=a[1];if(a[0]===1){q.v[a[1]]=a[2]|a[3]<<7;bit(4,1)}if(a[0]===2){q.pr=a[1];bit(4,0);q.s=15}if(a[0]===3){if(q.f&2){if(a[2])q.s^=1<<a[1]}else q.s=a[2]?q.s|1<<a[1]:q.s&~(1<<a[1])}if(a[0]===4)bit(1,a[1]);if(a[0]===5){bit(2,a[1]);q.s=a[1]?15:0}if(a[0]===6&&a[2]){q.v[20+q.t%4]=a[1]*10;q.t++;bit(4,1)}if(a[0]===7)q.pg=a[1]+1;
say(0x1b,q.on,q.l,...w(q.on?q.cpu:0),...w(530),...w(600),...w(110),q.pr,...q.v.slice(0,20),...q.v.slice(20).flatMap(w),q.f,q.on&&q.f&1?q.pg:0,q.s,q.h,q.n)}if(c===0x1a)""")
U='file:///home/claude/l6ext/octo/index.html'
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    for n,W,H in (('tel',384,760),('basso',360,620),('orizz',760,350),('tabv',800,1220),('tabo',1280,752)):
        c=b.new_context(viewport={'width':W,'height':H},has_touch=True,is_mobile=True); g=c.new_page(); g.on('pageerror',lambda e:er.append(str(e))); g.add_init_script(m+";navigator.permissions.query=async()=>({state:'prompt'})"); g.goto(U)
        if n=='tel': g.screenshot(path='oc-gate.png')
        g.locator('#go').tap(); g.wait_for_timeout(2300); T=lambda s,i=0:(g.locator(s).nth(i).tap(),g.wait_for_timeout(200))
        T('#power'); T('#voices button',2); T('#keys .w',4); g.evaluate("M.oc.h=7;M.oc.v[7]=88;M.oc.n++"); g.wait_for_timeout(200)
        print(n,g.evaluate("[...document.querySelectorAll('button,.v,.n,#oct,#info,a')].filter(e=>e.offsetParent&&(e.scrollWidth>e.clientWidth+1||e.scrollHeight>e.clientHeight+2||e.getBoundingClientRect().bottom>innerHeight+1||e.getBoundingClientRect().right>innerWidth+1)).map(e=>(e.id||e.className)+':'+e.textContent.slice(0,20))"),g.inner_text('#name').split('\n'),'calda',g.locator('.k.hot .n').all_inner_texts())
        g.screenshot(path=f'oc-{n}.png')
        if n!='tel': c.close(); continue
        G=lambda t:print('  ',t,g.evaluate('M.got.filter(x=>x[0]===27).splice(0)')) ; g.evaluate('M.got.length=0')
        g.evaluate('M.oc.pg=3'); g.wait_for_timeout(600); print('   segue il mixer:',g.locator('#tabs .sel').inner_text().split())
        T('#tabs button',1); print('   tab:',g.evaluate('[M.oc.pg]'),g.locator('#tabs .sel').inner_text().split())
        k=g.locator('.k').nth(4).bounding_box(); g.mouse.move(k['x']+30,k['y']+60); g.mouse.down(); g.mouse.move(k['x']+30,k['y']+20,steps=8); g.mouse.up(); g.wait_for_timeout(200); print('   glide',g.evaluate('M.oc.v[19]'),g.locator('.k .v').nth(4).inner_text())
        T('#hold'); v=g.locator('#voices button').nth(1).bounding_box(); g.mouse.move(v['x']+9,v['y']+9); g.mouse.down(); g.wait_for_timeout(150); a=g.evaluate('M.oc.s'); g.mouse.up(); g.wait_for_timeout(150); print('   senza hold voce 2',a,g.evaluate('M.oc.s')); T('#hold')
        T('#who'); print('   ',g.inner_text('#who').replace('\n',' '),'|',g.inner_text('#info')); T('#tabs button',3); print('   tab senza manopole',g.evaluate('M.oc.pg'),g.locator('#tabs .sel').inner_text().split()); T('#who')
        T('#name'); g.screenshot(path='oc-list.png'); T('#slots button',5); print('   preset',g.evaluate('M.oc.pr'),g.inner_text('#name').split('\n')); T('#next'); T('#next'); T('#next'); print('   giro',g.evaluate('M.oc.pr'))
        g.evaluate('M.oc.l=1'); g.wait_for_timeout(200); print('   ',g.inner_text('#info')); g.evaluate('M.oc.on=2'); g.wait_for_timeout(200); print('   ',g.inner_text('#info'),g.inner_text('#power')); g.evaluate('M.oc.on=1;M.oc.l=0')
        g.evaluate('M.dead=true'); g.wait_for_timeout(2200); print('   staccata',g.inner_text('#name').split('\n')); g.evaluate('M.dead=false'); g.wait_for_timeout(4500); print('   torna',g.inner_text('#name').split('\n'))
        g2=c.new_page(); g2.add_init_script(m+";M.rel=[0,6];navigator.permissions.query=async()=>({state:'granted'})"); g2.goto(U); g2.wait_for_timeout(2500); print('   0.6, da solo:',g2.inner_text('#say')); c.close()
    print('errori',er); b.close()
