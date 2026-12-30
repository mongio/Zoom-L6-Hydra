# L6 Live senza rete: server spento, e server che accetta ma non risponde (wifi senza internet).
import http.server,threading,socket,time,re,os,functools
from playwright.sync_api import sync_playwright
MOCK=re.search(r"MOCK='''(.*?)'''",open('/home/claude/t/live.py').read(),re.S).group(1)
class Q(http.server.SimpleHTTPRequestHandler):
    def log_message(s,*a): pass
def up():
    s=http.server.ThreadingHTTPServer(('127.0.0.1',8765),functools.partial(Q,directory='/tmp/off')); threading.Thread(target=s.serve_forever,daemon=True).start(); return s
def go(g,t):
    a=time.time()
    try: g.goto('http://localhost:8765/',timeout=20000); print(t,'aperta in %.1f s'%(time.time()-a)); g.click('#go'); g.wait_for_timeout(2300); print('  ',g.inner_text('#name'),g.inner_text('#more'),g.inner_text('#bpm'))
    except Exception as e: print(t,'NO',str(e)[:90])
with sync_playwright() as p:
    s=up(); c=p.chromium.launch_persistent_context('/tmp/offprof%d'%time.time(),viewport={'width':384,'height':760}); c.add_init_script(MOCK); g=c.new_page(); go(g,'con rete, prima volta'); g.wait_for_timeout(1000); g.close()
    s.shutdown(); s.server_close(); g=c.new_page(); go(g,'senza rete'); g.close()
    k=socket.socket(); k.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); k.bind(('127.0.0.1',8765)); k.listen(50); g=c.new_page(); go(g,'wifi senza internet'); c.close()
