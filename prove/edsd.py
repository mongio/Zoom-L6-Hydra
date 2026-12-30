from playwright.sync_api import sync_playwright
src=open('ed.py').read(); ns={}; exec(src.split("with sync_playwright()")[0],ns); M=ns['MOCK']
X=M+'''
;(()=>{const old=navigator.requestMIDIAccess;navigator.requestMIDIAccess=async()=>{const a=await old(),I=a.inputs.get('i'),O=a.outputs.get('o');let gen=0,up=true;window.log2=[];window.SD=0;window.refuse=0;
 const m={inputs:new Map(),outputs:new Map(),onstatechange:null};
 const real=O.send.bind(O);
 const plug=()=>{gen++;m.inputs.clear();m.outputs.clear();const i={name:'L6',id:'i'+gen,state:'connected',onmidimessage:null};I.onmidimessage=e=>{if(!i.onmidimessage)return;const d=[...e.data];if(d[5]===0x10&&SD)d[6+6]&=~1;i.onmidimessage({data:d})};
  const o={name:'L6',id:'o'+gen,state:'connected',send:b=>{if(o.state!=='connected')throw Error('chiusa');b=[...b];if(b[4]===0x4d)return real(b);log2.push(b.map(x=>x.toString(16)).join(' '));
   if(b[4]===0x31&&b[5]===9){if(refuse)return setTimeout(()=>i.onmidimessage({data:[0xf0,0x52,0,0,0,0x40,0xf7,0xf0,0x52,0,0,0x31,0x10,0,0xf7]}),20);const v=b[6];setTimeout(()=>i.onmidimessage({data:[0xf0,0x52,0,0,0,9,0xf7]}),20);
    setTimeout(()=>{i.state=o.state='disconnected';m.inputs.clear();m.outputs.clear();m.onstatechange&&m.onstatechange()},400);setTimeout(()=>{SD=v;plug();m.onstatechange&&m.onstatechange()},3000)}}};
  m.inputs.set(i.id,i);m.outputs.set(o.id,o)};
 plug();return m}})()'''
with sync_playwright() as p:
    b=p.chromium.launch(); g=b.new_page(viewport={'width':1100,'height':1000}); er=[]; g.on('pageerror',lambda e:er.append(str(e))); g.add_init_script(X); g.goto('file:///home/claude/l6ext/editor/l6-editor.html')
    def s(t): print(t,'|',g.inner_text('#state'),'|',g.inner_text('#sdState'),'| apri',g.is_visible('#sdOpen'),g.is_enabled('#sdOpen'),'chiudi',g.is_visible('#sdClose'),g.is_enabled('#sdClose'))
    s('prima'); g.click('#connect'); g.wait_for_timeout(2500); s('collegato')
    g.evaluate('refuse=1'); g.click('#sdOpen'); g.wait_for_timeout(1800); s('rifiuto'); g.evaluate('refuse=0;log2=[]')
    g.click('#sdOpen'); g.wait_for_timeout(500); s('apro'); g.wait_for_timeout(1800); s('staccata'); g.wait_for_timeout(5500); s('aperta'); print(g.inner_text('#active'),g.locator('.pad select').first.is_enabled()); g.locator('#sd').scroll_into_view_if_needed(); g.locator('#sd').screenshot(path='ed-sd.png')
    g.click('#sdClose'); g.wait_for_timeout(8000); s('chiusa'); print(g.evaluate('log2')); g.locator('#sd').screenshot(path='ed-sd2.png'); print(er); b.close()
