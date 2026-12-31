#!/usr/bin/env python3
"""End-to-end storage probe for an Obscura binary.

Serves a tiny page plus a service worker script on loopback, drives the browser
through CDP with Playwright, and checks what the stealth build should support:

  * navigator.storage.estimate()/persist()/persisted()
  * IndexedDB open/write/read and survival across a same-context reload
  * CacheStorage open/put/match/delete and survival across reload
  * ServiceWorkerContainer register/ready/getRegistrations/controller and
    survival across reload

Usage: python3 storage_probe.py [obscura-binary] [--json]
"""
import http.server
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time

import requests

SW_JS = """
self.addEventListener('install', e => { self.skipWaiting(); });
self.addEventListener('activate', e => { e.waitUntil(self.clients.claim()); });
self.addEventListener('fetch', e => {});
"""

PAGE_HTML = """<!doctype html><html><head><title>storage probe</title></head><body><h1>storage probe</h1>
<script>
window.__idb = function (op, value) {
  return new Promise(function (res, rej) {
    var r = indexedDB.open('probe-db', 1);
    r.onupgradeneeded = function () { r.result.createObjectStore('kv'); };
    r.onerror = function () { rej(String(r.error)); };
    r.onsuccess = function () {
      var db = r.result;
      if (op === 'databases') { db.close(); res(indexedDB.databases ? indexedDB.databases().then(function (d) { return d.map(function (x) { return x.name + ':' + x.version; }); }) : []); return; }
      var tx = db.transaction('kv', op === 'put' ? 'readwrite' : 'readonly');
      var store = tx.objectStore('kv');
      var done = function (v) { db.close(); res(v === undefined ? null : v); };
      tx.oncomplete = function () { if (op === 'put') done('ok'); };
      tx.onerror = function () { rej(String(tx.error)); };
      if (op === 'put') { store.put(value, 'key'); }
      else { var g = store.get('key'); g.onsuccess = function () { done(g.result); }; }
    };
  });
};
</script></body></html>
"""


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == '/sw.js':
            body = SW_JS.encode()
            ctype = 'application/javascript'
        else:
            body = PAGE_HTML.encode()
            ctype = 'text/html'
        self.send_response(200)
        self.send_header('Content-Type', ctype)
        self.send_header('Cache-Control', 'no-store')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def serve_page():
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, 'http://127.0.0.1:%d' % srv.server_address[1]


def free_port():
    sock = socket.socket()
    sock.bind(('127.0.0.1', 0))
    port = sock.getsockname()[1]
    sock.close()
    return port


def wait_for_cdp(port, timeout=20):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            requests.get('http://127.0.0.1:%d/json/version' % port, timeout=1)
            return True
        except Exception:
            time.sleep(0.15)
    return False


def run(binary, page_url, stealth=True):
    from playwright.sync_api import sync_playwright

    profile = tempfile.mkdtemp(prefix='obscura-storage-')
    log_path = os.path.join(profile, 'obscura.log')
    port = free_port()
    args = [binary]
    if stealth:
        args += ['--stealth', '--platform', 'windows']
    args += [
        'serve', '--host', '127.0.0.1', '--port', str(port),
        '--max-connections', '4', '--allow-private-network',
        '--storage-dir', profile,
    ]
    log = open(log_path, 'w')
    proc = subprocess.Popen(args, stdout=log, stderr=subprocess.STDOUT)
    try:
        if not wait_for_cdp(port):
            return {'error': 'CDP server did not start', 'log': open(log_path).read()[-2000:]}
        with sync_playwright() as pw:
            browser = pw.chromium.connect_over_cdp('http://127.0.0.1:%d' % port)
            context = browser.contexts[0] if browser.contexts else browser.new_context()
            page = context.new_page()
            page.goto(page_url + '/page.html')

            def ev(expr):
                return page.evaluate(expr)

            result = {}
            result['hasIDB'] = ev('typeof indexedDB')
            result['hasCaches'] = ev('typeof caches')
            result['hasStorage'] = ev('typeof navigator.storage')
            result['hasSW'] = ev('typeof navigator.serviceWorker')
            result['storageTag'] = ev('Object.prototype.toString.call(navigator.storage)')
            result['swTag'] = ev('Object.prototype.toString.call(navigator.serviceWorker)')

            est1 = json.loads(ev('navigator.storage.estimate().then(x => JSON.stringify(x))'))
            est2 = json.loads(ev('navigator.storage.estimate().then(x => JSON.stringify(x))'))
            result['estimate'] = est1
            result['estimateStable'] = est1 == est2
            result['persist'] = ev('navigator.storage.persist().then(x => String(x))')
            result['persisted'] = ev('navigator.storage.persisted().then(x => String(x))')

            result['idbWrite'] = ev('__idb("put", "hello-1").then(x => x, e => "ERR:" + e)')
            result['idbRead'] = ev('__idb("get").then(x => JSON.stringify(x), e => "ERR:" + e)')
            est3 = json.loads(ev('navigator.storage.estimate().then(x => JSON.stringify(x))'))
            result['usageGrewAfterIDB'] = est3['usageDetails']['indexedDB'] > est1['usageDetails']['indexedDB']

            result['cachePut'] = ev("""(async () => {
                const c = await caches.open('probe-cache');
                await c.put('/cached.txt', new Response('cached-bytes', { headers: { 'content-type': 'text/plain' } }));
                const hit = await c.match('/cached.txt');
                return hit ? await hit.text() : 'MISS';
            })().then(x => x, e => 'ERR:' + e)""")
            result['cacheKeys'] = ev("caches.keys().then(k => JSON.stringify(k))")

            result['swRegister'] = ev("""navigator.serviceWorker.register('/sw.js').then(reg =>
                JSON.stringify({ scope: reg.scope, installing: !!reg.installing }), e => 'ERR:' + (e && e.name) + ':' + (e && e.message))""")
            result['swReady'] = ev("""Promise.race([
                navigator.serviceWorker.ready.then(reg => JSON.stringify({ scope: reg.scope, active: !!reg.active, activeState: reg.active && reg.active.state })),
                new Promise(res => setTimeout(() => res('TIMEOUT'), 4000))
            ])""")
            result['swRegs'] = ev("navigator.serviceWorker.getRegistrations().then(rs => JSON.stringify(rs.map(r => r.scope)))")

            page.reload()
            page.wait_for_load_state('load')
            result['idbAfterReload'] = ev('__idb("get").then(x => JSON.stringify(x), e => "ERR:" + e)')
            result['cacheAfterReload'] = ev("""caches.open('probe-cache').then(c => c.match('/cached.txt')).then(m => m ? m.text() : 'MISS', e => 'ERR:' + e)""")
            result['swRegsAfterReload'] = ev("navigator.serviceWorker.getRegistrations().then(rs => JSON.stringify(rs.map(r => r.scope)))")
            result['swControllerAfterReload'] = ev("navigator.serviceWorker.controller ? navigator.serviceWorker.controller.scriptURL : null")
            result['swReadyAfterReload'] = ev("""Promise.race([
                navigator.serviceWorker.ready.then(reg => JSON.stringify({ scope: reg.scope, active: !!reg.active })),
                new Promise(res => setTimeout(() => res('TIMEOUT'), 2000))
            ])""")

            result['cacheDelete'] = ev("""caches.open('probe-cache').then(c => c.delete('/cached.txt')).then(x => String(x), e => 'ERR:' + e)""")
            result['swUnregister'] = ev("""navigator.serviceWorker.getRegistrations().then(rs =>
                Promise.all(rs.map(r => r.unregister()))).then(x => JSON.stringify(x), e => 'ERR:' + e)""")
            result['swRegsAfterUnregister'] = ev("navigator.serviceWorker.getRegistrations().then(rs => JSON.stringify(rs.map(r => r.scope)))")

            browser.close()
            return result
    except Exception as exc:
        return {'probe_error': repr(exc), 'log': open(log_path).read()[-2000:]}
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            proc.kill()
        shutil.rmtree(profile, ignore_errors=True)


CHECKS = [
    ('hasIDB', lambda r: r.get('hasIDB') == 'object'),
    ('hasCaches', lambda r: r.get('hasCaches') == 'object'),
    ('storageTag', lambda r: r.get('storageTag') == '[object StorageManager]'),
    ('swTag', lambda r: r.get('swTag') == '[object ServiceWorkerContainer]'),
    ('estimate stable', lambda r: r.get('estimateStable') is True),
    ('estimate shape', lambda r: r.get('estimate', {}).get('quota', 0) > 0
        and 'usage' in r.get('estimate', {}) and 'indexedDB' in r.get('estimate', {}).get('usageDetails', {})),
    ('persist', lambda r: r.get('persist') == 'true' and r.get('persisted') == 'true'),
    ('idb write/read', lambda r: r.get('idbWrite') == 'ok' and r.get('idbRead') == '"hello-1"'),
    ('usage grows', lambda r: r.get('usageGrewAfterIDB') is True),
    ('cache put/match', lambda r: r.get('cachePut') == 'cached-bytes'),
    ('cache keys', lambda r: r.get('cacheKeys') == '["probe-cache"]'),
    ('sw register', lambda r: str(r.get('swRegister', '')).startswith('{') and 'ERR' not in str(r.get('swRegister'))),
    ('sw ready', lambda r: '"active":true' in str(r.get('swReady'))),
    ('sw getRegistrations', lambda r: r.get('swRegs') is not None and 'sw.js' in str(r.get('swRegs'))),
    ('idb reload', lambda r: r.get('idbAfterReload') == '"hello-1"'),
    ('cache reload', lambda r: r.get('cacheAfterReload') == 'cached-bytes'),
    ('sw reload', lambda r: 'sw.js' in str(r.get('swRegsAfterReload')) and str(r.get('swControllerAfterReload') or '').endswith('/sw.js')),
    ('sw ready reload', lambda r: '"active":true' in str(r.get('swReadyAfterReload'))),
    ('cache delete', lambda r: r.get('cacheDelete') == 'true'),
    ('sw unregister', lambda r: r.get('swRegsAfterUnregister') == '[]'),
]


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    binary = args[0] if args else '/opt/obscura/obscura'
    srv, base = serve_page()
    result = run(binary, base)
    srv.shutdown()
    failures = []
    for name, check in CHECKS:
        try:
            if not check(result):
                failures.append(name)
        except Exception:
            failures.append(name)
    if '--json' in sys.argv:
        print(json.dumps(result, indent=2, ensure_ascii=False))
    else:
        print(json.dumps(result, indent=2, ensure_ascii=False))
        print('\nchecks: %d/%d passed' % (len(CHECKS) - len(failures), len(CHECKS)))
        if failures:
            print('failed: ' + ', '.join(failures))
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
