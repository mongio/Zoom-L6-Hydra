# Pannello OCTO dell'editor con un mixer finto.
import re
from playwright.sync_api import sync_playwright
m=re.search(r"MOCK='''(.*?)'''",open('live.py').read(),re.S).group(1)
m=m.replace("rel:[0,5]","rel:[0,7],oc:{on:0,l:0,pr:0,v:[60,60,60,60,25,25,30,70,25,25,45,45,35,45,25,20,0,20,60,20,380,451,500,572]}").replace("if(c===0x1a)","if(c===0x14)say(0x14,0,0,0,0);if(c===0x1b){if(a[0]===0)M.oc.on=a[1];if(a[0]===1)M.oc.v[a[1]]=a[2]|a[3]<<7;if(a[0]===2)M.oc.pr=a[1];const q=M.oc;say(0x1b,q.on,q.l,...w(q.on?712:0),...w(480),...w(530),...w(91),q.pr,...q.v.slice(0,20),...q.v.slice(20).flatMap(w))}if(c===0x1a)")
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    for w,h in ((1120,900),(384,800)):
        g=b.new_page(viewport={'width':w,'height':h}); g.on('pageerror',lambda e:er.append(str(e))); g.add_init_script(m); g.goto('file:///home/claude/l6ext/editor/l6-editor.html'); print('prima',g.is_visible('#octo')); g.click('#connect'); g.wait_for_timeout(3500)
        print(g.inner_text('#state'),g.is_visible('#octo'),g.inner_text('#octoState')); g.click('#octoOn'); g.wait_for_timeout(300); g.locator('#octoPresets button').nth(3).click(); g.locator('#octoPages input').nth(4).fill('33'); g.locator('#octoPages input').nth(6).fill('455'); g.wait_for_timeout(1600)
        print(g.inner_text('#octoState'),g.evaluate('[M.oc.pr,M.oc.v[7],M.oc.v[20]]'),g.locator('#octoPages output').all_inner_texts()[4:8],'largo',g.evaluate('document.documentElement.scrollWidth>innerWidth'))
        g.locator('#octo').screenshot(path=f'octo{w}.png'); g.evaluate('M.oc.on=2'); g.wait_for_timeout(1200); print(g.inner_text('#octoState'),'|',g.inner_text('#octoOn'))
        g2=b.new_page(); g2.add_init_script(m+';M.rel=[0,6]'); g2.goto('file:///home/claude/l6ext/editor/l6-editor.html'); g2.click('#connect'); g2.wait_for_timeout(3000); print('0.6:',g2.inner_text('#state'),g2.is_visible('#octo'))
    print(er); b.close()
