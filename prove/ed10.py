# Editor 0.10: sezione filtro e opzione MIDI OUT, con un mixer finto.
import re
from playwright.sync_api import sync_playwright
MOCK=re.search(r"MOCK='''(.*?)'''",open('ed.py').read(),re.S).group(1).replace('say(0,3,11,0,4)','say(0,3,11,0,window.REL??10)').replace(" if(c===22)"," if(c===29){const f=S.f??={on:0,w:[1,0,0],k:Array(6).fill(0).map(()=>[64,0])};if(d[0]===0)f.on=d[1];if(d[0]===1)f.k[d[1]]=[d[2],d[3]];if(d[0]===2){f.w[0]=d[1];f.w[1]=d[2]}if(d[0]===3)f.w[2]=d[1];say(29,f.on,...f.w,...f.k.flat())}\n if(c===22)")
with sync_playwright() as p:
    b=p.chromium.launch(); err=[]
    for name,w,h,rel in (('desk',1200,1000,10),('tel',390,900,10),('vecchio',1200,900,9)):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:err.append(str(e))); g.on('console',lambda m:err.append(m.text) if m.type=='error' else None)
        g.add_init_script(f'window.REL={rel};'+MOCK); g.goto('file:///home/claude/l6ext/editor/l6-editor.html'); g.click('#connect'); g.wait_for_timeout(1800)
        print(name,g.inner_text('#state'),'visibile',g.is_visible('#filterBox'),g.is_visible('#outOpt'),'overflow',g.evaluate('document.documentElement.scrollWidth>innerWidth'))
        if rel==9: continue
        g.click('#filterOn'); g.locator('#flts button').nth(2).click(); g.locator('#flts input').nth(2).fill('30'); g.locator('#flts button').nth(5).click(); g.locator('#flts input').nth(5).fill('90'); g.locator('#flts input').nth(0).fill('62'); g.select_option('#filterRing','2'); g.select_option('#filterTravel','1'); g.locator('#mixOut button').nth(0).click(); g.wait_for_timeout(1500)
        print(g.evaluate('JSON.stringify(S.f)'),g.inner_text('#filterOn'),g.locator('#flts .ch').all_inner_texts(),g.locator('#mixOut .on').inner_text()); g.locator('#filterBox').screenshot(path=f'ed10-{name}.png')
        print(g.evaluate('[bpm(120),bpm(200),bpm(500),bpm(3400)]'))
    print(err)
