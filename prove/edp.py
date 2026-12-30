import re
from playwright.sync_api import sync_playwright
src=open('ed.py').read(); ns={}; exec(src.split("with sync_playwright()")[0],ns); M=ns['MOCK']
# sposta la porta che risponde fra altre
def mock(names,good,mute=False,maxi=None):
    return M+'''
;(()=>{const old=navigator.requestMIDIAccess;navigator.requestMIDIAccess=async()=>{const a=await old(),I=a.inputs.get('i'),O=a.outputs.get('o'),names=%s,good=%d,maxi=%s;window.sentTo=[];
 const ins=new Map(),outs=new Map();names.forEach((n,k)=>{const i=k===good?I:{state:'connected'};Object.defineProperty(i,'name',{value:n,configurable:true});Object.defineProperty(i,'id',{value:'i'+k,configurable:true});i.state='connected';ins.set('i'+k,i);
  const o=k===good?{send:m=>{sentTo.push(k);%s O.send(m)}}:{send:m=>{sentTo.push(k);if(k===maxi&&m[5]===0)setTimeout(()=>i.onmidimessage&&i.onmidimessage({data:[0xf0,0x52,0,0,0x4d,0,3,0x0d,0,1,0xf7]}),5)}};
  Object.assign(o,{name:n,id:'o'+k,state:'connected'});outs.set('o'+k,o)});return{inputs:ins,outputs:outs}}})()'''%(names,good,'null' if maxi is None else maxi,'return;' if mute else '')
CASI={'android tre uguali':(['L6','L6','L6'],2),'mac normale':(['ZOOM L6 MIDI I/O Port','L6 Mixer Control Port','for L6 Editor Port'],2),'mac con L6max prima, stesso nome':(['for L6 Editor Port','L6 MIDI','for L6 Editor Port'],2,False,0),'senza nome':(['MIDI 1','SMK','MIDI 3'],2),'muta':(['L6','L6'],1,True),'solo altro':(['SMK','X'],1,True)}
with sync_playwright() as p:
    b=p.chromium.launch()
    for t,c in CASI.items():
        g=b.new_page(); er=[]; g.on('pageerror',lambda e:er.append(str(e))); g.add_init_script(mock(*c)); g.goto('file:///home/claude/l6ext/editor/l6-editor.html'); g.click('#connect'); g.wait_for_timeout(5200)
        print(t,'|',g.inner_text('#state'),'|',g.evaluate("[inPort.value,outPort.value,[...new Set(sentTo)]]"),er)
