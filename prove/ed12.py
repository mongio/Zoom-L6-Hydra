# Editor 0.12: sezione LFO con un mixer finto.
import re
from playwright.sync_api import sync_playwright
MOCK=re.search(r"MOCK='''(.*?)'''",open('ed.py').read(),re.S).group(1).replace('say(0,3,11,0,4)','say(0,3,11,0,window.REL??12)').replace(" if(c===22)"," if(c===29)say(29,0,1,2,0,...Array(6).fill(0).flatMap(()=>[64,0]));if(c===31){const L=S.L??=[null,Array(6).fill(0).map((_,n)=>[n,1,2,90,0,80,1]),null,Array(6).fill(0).map((_,n)=>[n,0,0,50+3*n,0,60,0])];S.b??=500;let s=3;if(d[0]===0)s=d[1];if(d[0]===1){s=d[1];(L[s]??=JSON.parse(JSON.stringify(L[3])))[d[2]][d[3]]=d[4]}if(d[0]===2){s=d[2];L[s]=JSON.parse(JSON.stringify(L[d[1]]))}if(d[0]===3)S.b=d[1]|d[2]<<7;const ph=performance.now()/2000%1*127|0;say(31,s,L[s]?1:0,0,...w(S.b),0,...Array(6).fill(0).flatMap((_,n)=>[...(L[s]?.[n]??[0,0,0,0,0,0,0]),64,(ph+n*20)%128]))}\n if(c===22)")
with sync_playwright() as p:
    b=p.chromium.launch(); err=[]
    for name,w,h,rel in (('desk',1200,1000,12),('tel',390,900,12),('vecchio',1200,900,11)):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:err.append(str(e))); g.on('console',lambda m:err.append(m.text) if m.type=='error' else None)
        g.add_init_script(f'window.REL={rel};'+MOCK); g.goto('file:///home/claude/l6ext/editor/l6-editor.html'); g.click('#connect'); g.wait_for_timeout(1900)
        print(name,g.inner_text('#state'),'LFO',g.is_visible('#lfoBox'),'overflow',g.evaluate('document.documentElement.scrollWidth>innerWidth'))
        if rel==11: continue
        C=g.locator('#lfos .pad'); s=lambda c,i,t:C.nth(c).locator('select').nth(i).select_option(label=t)
        C.nth(0).locator('button').click(); s(0,2,'Triangolo'); C.nth(0).locator('input').nth(1).fill('85')
        C.nth(1).locator('button').click(); s(1,0,'TIMELAG'); g.wait_for_timeout(200); s(1,1,'Larghezza'); s(1,3,'1/4 puntato')
        C.nth(2).locator('button').click(); s(2,0,'MASTER'); g.wait_for_timeout(200); s(2,1,'Livello'); s(2,2,'Quadra')
        C.nth(3).locator('button').click(); s(3,1,'Filtro'); s(3,2,'A caso'); C.nth(4).locator('button').click(); s(4,1,'Giro: MASTER e AUX'); s(4,2,'Rampa su')
        C.nth(5).locator('button').click(); s(5,0,'Voce di ORBITE'); g.wait_for_timeout(200); s(5,1,'Luce'); g.fill('#beatMs','90'); g.keyboard.press('Enter'); g.wait_for_timeout(1900)
        print(g.evaluate('JSON.stringify(S.L[3])'),g.evaluate('S.b'),C.nth(1).locator('output').all_inner_texts(),[C.nth(i).locator('.note').inner_text() for i in range(6)],C.nth(1).locator('select').nth(1).locator('option').all_inner_texts())
        g.locator('#lfoBox').screenshot(path=f'ed12-{name}.png')
        g.locator('#lfoSets button').nth(0).click(); g.wait_for_timeout(300); print('A:',g.inner_text('#lfoHint')); g.locator('#lfoSets button').nth(1).click(); g.wait_for_timeout(400); print('B:',g.inner_text('#lfoHint'),C.nth(0).locator('select').nth(1).input_value()); g.locator('#lfoSets button').nth(3).click(); g.select_option('#lfoCopy','2'); g.wait_for_timeout(500); print('C',g.evaluate('JSON.stringify(S.L[2])==JSON.stringify(S.L[3])'))
    print(err)
