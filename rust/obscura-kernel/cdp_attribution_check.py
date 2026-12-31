#!/usr/bin/env python3
"""Cross-origin iframe + worker CDP attribution check for Obscura.

Starts two local origins, launches an Obscura binary with serve, navigates to
a page with a cross-origin iframe and a dedicated worker, and verifies:
  * Page.addScriptToEvaluateOnNewDocument reaches the main page, the iframe
    and the worker scope;
  * Network.requestWillBeSent attributes each scripted request to its frame
    or worker with an initiator call stack.

Usage: python3 cdp_attribution_check.py [obscura-binary]
"""
import base64
import hashlib
import http.server
import json
import os
import re
import socket
import socketserver
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

MAIN_HTML = """<!doctype html><html><body><main>
<iframe src="http://localhost:{frame_port}/frame.html"></iframe>
<script>
console.log('main-marker', globalThis.__cdp_marker);
fetch('/main-fetch').then(r => r.text());
</script></main></body></html>"""

FRAME_HTML = b"""<!doctype html><html><body><script>
console.log('frame-marker', globalThis.__cdp_marker);
fetch('/frame-fetch').then(r => r.text());
const w = new Worker('/worker.js');
w.onmessage = event => console.log('worker-report', event.data);
</script></body></html>"""

WORKER_JS = b"""console.log('worker-marker', globalThis.__cdp_marker);
fetch('/worker-fetch').then(r => r.text()).then(text => postMessage(JSON.stringify({
  marker: globalThis.__cdp_marker, length: text.length
})));"""


class Handler(http.server.BaseHTTPRequestHandler):
    pages = {}

    def log_message(self, *args):
        pass

    def do_GET(self):
        path = self.path.split('?')[0]
        body = self.pages.get(path, b'ok')
        content_type = 'text/html' if path.endswith('.html') or path == '/' else 'application/javascript'
        self.send_response(200)
        self.send_header('Content-Type', content_type)
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


class WebSocket:
    def __init__(self, url):
        match = re.match(r'ws://([^/:]+):(\d+)(/.*)', url)
        host, port, path = match.group(1), int(match.group(2)), match.group(3)
        self.sock = socket.create_connection((host, port), timeout=10)
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\n"
            "Upgrade: websocket\r\nConnection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        header = b''
        while b'\r\n\r\n' not in header:
            header += self.sock.recv(4096)
        self.buffer = header.split(b'\r\n\r\n', 1)[1]

    def send(self, payload):
        data = payload.encode()
        header = bytearray([0x81])
        mask = os.urandom(4)
        length = len(data)
        if length < 126:
            header.append(0x80 | length)
        elif length < 65536:
            header.append(0x80 | 126)
            header += struct.pack('>H', length)
        else:
            header.append(0x80 | 127)
            header += struct.pack('>Q', length)
        header += mask
        masked = bytes(byte ^ mask[i % 4] for i, byte in enumerate(data))
        self.sock.sendall(bytes(header) + masked)

    def _read(self, count):
        while len(self.buffer) < count:
            chunk = self.sock.recv(65536)
            if not chunk:
                raise EOFError
            self.buffer += chunk
        data, self.buffer = self.buffer[:count], self.buffer[count:]
        return data

    def recv(self):
        first, second = self._read(2)
        length = second & 0x7F
        if length == 126:
            length = struct.unpack('>H', self._read(2))[0]
        elif length == 127:
            length = struct.unpack('>Q', self._read(8))[0]
        if second & 0x80:
            mask = self._read(4)
            data = self._read(length)
            data = bytes(byte ^ mask[i % 4] for i, byte in enumerate(data))
        else:
            data = self._read(length)
        return data.decode('utf-8', 'replace')


def free_port():
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        return sock.getsockname()[1]


def main():
    binary = sys.argv[1] if len(sys.argv) > 1 else '/root/obscura/target/release-dist/obscura'
    frame_port = free_port()
    main_port = free_port()
    Handler.pages = {
        '/': MAIN_HTML.format(frame_port=frame_port).encode(),
        '/frame.html': FRAME_HTML,
        '/worker.js': WORKER_JS,
    }
    servers = []
    for port in (main_port, frame_port):
        server = Server(('127.0.0.1', port), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        servers.append(server)

    cdp_port = free_port()
    process = subprocess.Popen(
        [binary, 'serve', '--host', '127.0.0.1', '--port', str(cdp_port),
         '--allow-private-network', '--quiet'],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    try:
        version = None
        deadline = time.time() + 10
        while time.time() < deadline:
            try:
                with urllib.request.urlopen(f'http://127.0.0.1:{cdp_port}/json/version', timeout=2) as response:
                    version = json.load(response)
                break
            except Exception:
                time.sleep(0.1)
        if not version:
            raise SystemExit('Obscura CDP did not start')
        ws = WebSocket(version['webSocketDebuggerUrl'])
        next_id = 0
        pending = {}
        events = []

        def call(method, params=None, session=None):
            nonlocal next_id
            next_id += 1
            message = {'id': next_id, 'method': method, 'params': params or {}}
            if session:
                message['sessionId'] = session
            ws.send(json.dumps(message))
            while next_id not in pending:
                data = json.loads(ws.recv())
                if 'id' in data:
                    pending[data['id']] = data
                elif 'method' in data:
                    events.append(data)
            return pending.pop(next_id)

        def pump_for(seconds):
            end = time.time() + seconds
            # Collect events until the deadline while answering nothing else.
            ws.sock.settimeout(0.2)
            while time.time() < end:
                try:
                    data = json.loads(ws.recv())
                except socket.timeout:
                    continue
                if 'id' in data:
                    pending[data['id']] = data
                elif 'method' in data:
                    events.append(data)

        created = call('Target.createTarget', {'url': 'about:blank'})
        target_id = created['result']['targetId']
        session = call('Target.attachToTarget', {'targetId': target_id, 'flatten': True})['result']['sessionId']
        for method in ('Page.enable', 'Runtime.enable', 'Network.enable'):
            call(method, {}, session)
        call('Page.addScriptToEvaluateOnNewDocument',
             {'source': "globalThis.__cdp_marker = 'INJECTED';"}, session)
        call('Page.navigate', {'url': f'http://127.0.0.1:{main_port}/'}, session)
        pump_for(4.0)

        results = {}
        requests = [e['params'] for e in events if e.get('method') == 'Network.requestWillBeSent']
        consoles = []
        for e in events:
            if e.get('method') == 'Runtime.consoleAPICalled':
                consoles.append(' '.join(str(a.get('value', '')) for a in e['params'].get('args', [])))

        def find_request(path):
            return next((r for r in requests if r['request']['url'].endswith(path)), None)

        main_fetch = find_request('/main-fetch')
        frame_fetch = find_request('/frame-fetch')
        worker_fetch = find_request('/worker-fetch')
        results['main_fetch_stack'] = bool(main_fetch and main_fetch.get('initiator', {}).get('stack', {}).get('callFrames'))
        results['frame_fetch_frame_id'] = bool(frame_fetch and frame_fetch.get('frameId', '').endswith('-frame-1'))
        results['frame_fetch_target_iframe'] = bool(frame_fetch and frame_fetch.get('initiator', {}).get('targetType') == 'iframe')
        results['frame_fetch_stack'] = bool(frame_fetch and any('frame.html' in (f.get('url') or '') for f in frame_fetch.get('initiator', {}).get('stack', {}).get('callFrames', [])))
        results['worker_fetch_target'] = bool(worker_fetch and worker_fetch.get('initiator', {}).get('targetType') == 'worker')
        results['worker_fetch_url'] = bool(worker_fetch and worker_fetch.get('initiator', {}).get('workerUrl', '').endswith('/worker.js'))
        results['worker_fetch_stack'] = bool(worker_fetch and any('worker.js' in (f.get('url') or '') for f in worker_fetch.get('initiator', {}).get('stack', {}).get('callFrames', [])))
        results['main_marker'] = any('main-marker INJECTED' in line for line in consoles)
        results['frame_marker'] = any('frame-marker INJECTED' in line for line in consoles)
        results['worker_marker'] = any('worker-marker INJECTED' in line for line in consoles)

        print(json.dumps(results, indent=2))
        if frame_fetch:
            print('frame-fetch frameId:', frame_fetch.get('frameId'), 'frameIdurl:', frame_fetch.get('documentURL'))
            print('frame-fetch initiator:', json.dumps(frame_fetch.get('initiator'))[:400])
        if worker_fetch:
            print('worker-fetch initiator:', json.dumps(worker_fetch.get('initiator'))[:400])
        return 0 if all(results.values()) else 1
    finally:
        process.terminate()
        try:
            process.wait(timeout=3)
        except Exception:
            process.kill()
        for server in servers:
            server.shutdown()


if __name__ == '__main__':
    sys.exit(main())
