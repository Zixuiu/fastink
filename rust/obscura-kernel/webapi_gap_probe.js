(function () {
  var out = {};
  function record(cat, name, fn) {
    if (!out[cat]) out[cat] = {};
    try {
      var v = fn();
      if (v && typeof v.then === 'function') {
        out[cat][name] = 'PENDING';
        v.then(function (r) { out[cat][name] = r === undefined ? true : r; },
               function (e) { out[cat][name] = 'THROW:' + ((e && e.name) || 'Error') + ':' + String(e && e.message).slice(0, 120); });
        return;
      }
      out[cat][name] = v === undefined ? true : v;
    } catch (e) {
      out[cat][name] = 'THROW:' + ((e && e.name) || 'Error') + ':' + String(e && e.message).slice(0, 120);
    }
  }
  function tag(v) { try { return Object.prototype.toString.call(v); } catch (e) { return 'ERR'; } }
  function isFn(v) { return typeof v === 'function'; }

  document.addEventListener('DOMContentLoaded', function () { window.__dclSeen = true; });
  window.addEventListener('load', function () { window.__loadSeen = true; });
  // ---------- DOM ----------
  var host = document.createElement('div');
  host.id = 'probe-host';
  document.body.appendChild(host);
  record('dom', 'querySelector', function () { return !!document.querySelector('#probe-host'); });
  record('dom', 'getElementById', function () { return document.getElementById('probe-host') === host; });
  record('dom', 'innerHTML_roundtrip', function () {
    var d = document.createElement('div');
    d.innerHTML = '<span class="a" data-x="1">hi</span><b>yo</b>';
    return d.children.length === 2 && d.querySelector('.a').dataset.x === '1' && d.querySelector('.a').textContent === 'hi';
  });
  record('dom', 'textContent_set', function () { var d = document.createElement('p'); d.textContent = 'abc'; return d.textContent === 'abc'; });
  record('dom', 'insertAdjacentHTML', function () {
    var d = document.createElement('div');
    d.innerHTML = '<p>one</p>';
    d.insertAdjacentHTML('beforeend', '<p>two</p>');
    return d.children.length === 2;
  });
  record('dom', 'append_prepend_remove', function () {
    var d = document.createElement('div');
    var a = document.createElement('i'); var b = document.createElement('b');
    d.append(a, b); d.prepend(b);
    return d.children[0] === b && d.children.length === 2 && (a.remove(), d.children.length === 1);
  });
  record('dom', 'replaceWith', function () {
    var d = document.createElement('div'); d.innerHTML = '<span id="w"></span>';
    var n = document.createElement('em'); n.id = 'n'; d.firstChild.replaceWith(n);
    return !!d.querySelector('#n');
  });
  record('dom', 'cloneNode_deep', function () {
    var d = document.createElement('div'); d.innerHTML = '<i data-k="v">t</i>';
    var c = d.cloneNode(true);
    return c.children.length === 1 && c.firstChild.getAttribute('data-k') === 'v' && c !== d;
  });
  record('dom', 'classList', function () {
    var d = document.createElement('div');
    d.classList.add('a', 'b'); d.classList.toggle('c'); d.classList.replace('a', 'x');
    return d.classList.contains('b') && d.classList.contains('c') && d.classList.contains('x') && !d.classList.contains('a');
  });
  record('dom', 'dataset', function () {
    var d = document.createElement('div'); d.dataset.fooBar = '1';
    return d.getAttribute('data-foo-bar') === '1' && d.dataset.fooBar === '1';
  });
  record('dom', 'style_property', function () {
    var d = document.createElement('div'); d.style.color = 'red'; d.style.setProperty('--x', '5px');
    return /red/.test(d.style.color) && d.style.getPropertyValue('--x').trim() === '5px';
  });
  record('dom', 'getComputedStyle', function () {
    var d = document.createElement('div'); d.style.width = '120px'; document.body.appendChild(d);
    var cs = getComputedStyle(d);
    var r = cs.width === '120px' && cs.display !== undefined;
    d.remove();
    return r;
  });
  record('dom', 'createDocumentFragment', function () {
    var f = document.createDocumentFragment(); var p = document.createElement('p'); f.appendChild(p);
    return f.childNodes.length === 1 && p.parentNode === f;
  });
  record('dom', 'template_content', function () {
    var t = document.createElement('template'); t.innerHTML = '<span>t</span>';
    return t.content && t.content.childNodes.length === 1;
  });
  record('dom', 'matches_closest', function () {
    var d = document.createElement('div'); d.innerHTML = '<section class="s"><p id="q"></p></section>';
    var p = d.querySelector('#q');
    return p.matches('.s p') && p.closest('.s') === d.firstChild;
  });
  record('dom', 'document_readyState', function () { return document.readyState; });
  record('dom', 'readyState_settled', function () {
    return new Promise(function (res) {
      setTimeout(function () { res({state: document.readyState, dcl: window.__dclSeen === true, load: window.__loadSeen === true}); }, 300);
    });
  });
  record('dom', 'createRange', function () {
    var r = document.createRange();
    r.selectNodeContents(host);
    return r.commonAncestorContainer === host || r.startContainer !== undefined;
  });
  record('dom', 'DOMParser_html', function () {
    var doc = new DOMParser().parseFromString('<html><body><p id="z">ok</p></body></html>', 'text/html');
    return doc.querySelector('#z') && doc.querySelector('#z').textContent === 'ok';
  });
  record('dom', 'DOMParser_xml_wellformed', function () {
    var doc = new DOMParser().parseFromString('<root><a>1</a></root>', 'text/xml');
    return !doc.querySelector('parsererror') && !!doc.documentElement && doc.documentElement.tagName === 'root' && typeof XMLDocument === 'function' && doc instanceof XMLDocument;
  });
  record('dom', 'DOMParser_xml_contentType', function () {
    var doc = new DOMParser().parseFromString('<root/>', 'application/xml');
    return doc.contentType === 'application/xml';
  });
  record('dom', 'HTMLDocument_global', function () { return typeof HTMLDocument === 'function' && document instanceof HTMLDocument; });
  record('dom', 'XMLDocument_global', function () { return typeof XMLDocument === 'function'; });
  record('dom', 'DOMParser_xml_bad_parsererror', function () {
    var doc = new DOMParser().parseFromString('<root><a></root>', 'text/xml');
    return !!doc.querySelector('parsererror');
  });
  record('dom', 'innerText', function () {
    var d = document.createElement('div'); d.innerHTML = '<span>a</span><span style="display:none">b</span>';
    document.body.appendChild(d);
    var v = d.innerText;
    d.remove();
    return typeof v === 'string' ? ('str:' + v) : 'not-string';
  });
  record('dom', 'NodeIterator', function () { return isFn(document.createNodeIterator); });
  record('dom', 'TreeWalker', function () { return isFn(document.createTreeWalker); });
  record('dom', 'attributes_live', function () {
    var d = document.createElement('div'); d.setAttribute('a', '1');
    return d.attributes.length === 1 && d.attributes[0].name === 'a' && d.attributes.getNamedItem('a').value === '1';
  });

  // ---------- Observers ----------
  record('observers', 'MutationObserver', function () {
    if (!isFn(MutationObserver)) return 'missing';
    window.__moHits = 0;
    var mo = new MutationObserver(function (m) { window.__moHits += m.length; });
    var d = document.createElement('div'); document.body.appendChild(d);
    mo.observe(d, {childList: true, subtree: true, attributes: true});
    d.appendChild(document.createElement('span'));
    d.setAttribute('x', '1');
    return new Promise(function (res) {
      setTimeout(function () {
        mo.disconnect();
        res({hits: window.__moHits, takeRecords: typeof mo.takeRecords});
      }, 50);
    });
  });
  record('observers', 'MutationObserver_takeRecords_sync', function () {
    if (!isFn(MutationObserver)) return 'missing';
    var mo = new MutationObserver(function () {});
    var d = document.createElement('div'); document.body.appendChild(d);
    mo.observe(d, {childList: true});
    d.appendChild(document.createElement('span'));
    var rec = mo.takeRecords();
    mo.disconnect();
    return Array.isArray(rec) && rec.length >= 1;
  });
  record('observers', 'ResizeObserver', function () {
    if (!isFn(ResizeObserver)) return 'missing';
    return new Promise(function (res) {
      var hit = false;
      var ro = new ResizeObserver(function (entries) { hit = entries && entries.length > 0; });
      var d = document.createElement('div'); d.style.width = '50px'; d.style.height = '20px';
      document.body.appendChild(d);
      ro.observe(d);
      setTimeout(function () { ro.disconnect(); d.remove(); res(hit); }, 400);
    });
  });
  record('observers', 'IntersectionObserver', function () {
    if (!isFn(IntersectionObserver)) return 'missing';
    return new Promise(function (res) {
      var called = false;
      var io = new IntersectionObserver(function (entries) { called = entries && entries.length > 0; });
      var d = document.createElement('div'); d.style.width = '10px'; d.style.height = '10px';
      document.body.appendChild(d);
      io.observe(d);
      setTimeout(function () { io.disconnect(); d.remove(); res(called); }, 500);
    });
  });
  record('observers', 'PerformanceObserver', function () {
    if (!isFn(PerformanceObserver)) return 'missing';
    var po = new PerformanceObserver(function () {});
    po.observe({entryTypes: ['resource', 'mark']});
    performance.mark('probe-mark');
    var entries = performance.getEntriesByName('probe-mark');
    po.disconnect();
    return entries.length >= 1;
  });

  // ---------- Fetch / Abort ----------
  record('fetch', 'Headers_append_joins', function () {
    var h = new Headers(); h.append('x-a', '1'); h.append('x-a', '2');
    return h.get('x-a') === '1, 2';
  });
  record('fetch', 'Headers_set_overwrites', function () {
    var h = new Headers(); h.append('x-a', '1'); h.set('x-a', '3');
    return h.get('x-a') === '3';
  });
  record('fetch', 'Headers_constructor_array', function () {
    var h = new Headers([['x-b', '1'], ['x-b', '2']]);
    return h.get('x-b') === '1, 2';
  });
  record('fetch', 'Headers_getSetCookie', function () {
    var h = new Headers(); h.append('set-cookie', 'a=1'); h.append('set-cookie', 'b=2');
    return typeof h.getSetCookie === 'function' && h.getSetCookie().length === 2;
  });
  record('fetch', 'Request_constructor', function () {
    var r = new Request('https://example.test/a?b=1', {method: 'POST', headers: {'x-k': 'v'}, body: 'hi'});
    return r.method === 'POST' && r.url === 'https://example.test/a?b=1' && r.headers.get('x-k') === 'v' && typeof r.clone === 'function';
  });
  record('fetch', 'Response_constructor', function () {
    var r = new Response('body', {status: 201, headers: {'x-r': '1'}});
    return r.status === 201 && r.ok && r.headers.get('x-r') === '1' && typeof r.text === 'function';
  });
  record('fetch', 'Response_json', function () {
    var r = new Response('{"a":1}');
    return r.json().then(function (v) { return v.a === 1; });
  });
  record('fetch', 'AbortController_abort', function () {
    if (!isFn(AbortController)) return 'missing';
    var c = new AbortController();
    var fired = false;
    c.signal.addEventListener('abort', function () { fired = true; });
    c.abort('why');
    return c.signal.aborted && fired && c.signal.reason === 'why';
  });
  record('fetch', 'AbortSignal_timeout', function () {
    if (!AbortSignal || !isFn(AbortSignal.timeout)) return 'missing';
    return AbortSignal.timeout(10) instanceof AbortSignal;
  });
  record('fetch', 'AbortSignal_any', function () {
    if (!AbortSignal || !isFn(AbortSignal.any)) return 'missing';
    var a = new AbortController(); var s = AbortSignal.any([a.signal]);
    a.abort();
    return s.aborted;
  });
  record('fetch', 'fetch_local', function () {
    return fetch('probe-echo.json').then(function (r) {
      return r.ok && r.json().then(function (j) { return j.ok === true && typeof r.headers.get('content-type') === 'string'; });
    });
  });
  record('fetch', 'fetch_abort_rejects', function () {
    var c = new AbortController();
    var p = fetch('probe-echo.json', {signal: c.signal});
    c.abort();
    return p.then(function () { return 'resolved'; }, function (e) { return e && e.name === 'AbortError'; });
  });
  record('fetch', 'fetch_post_body', function () {
    return fetch('probe-echo.json', {method: 'POST', body: 'hello', headers: {'content-type': 'text/plain'}}).then(function (r) {
      return r.json().then(function (j) { return j.method === 'POST' && j.body === 'hello'; });
    });
  });

  // ---------- Streams ----------
  record('streams', 'ReadableStream_basic', function () {
    if (!isFn(ReadableStream)) return 'missing';
    var rs = new ReadableStream({start: function (c) { c.enqueue('a'); c.enqueue('b'); c.close(); }});
    var reader = rs.getReader();
    return reader.read().then(function (r) {
      return !r.done && r.value === 'a' && reader.read().then(function (r2) {
        return !r2.done && r2.value === 'b' && reader.read().then(function (r3) { return r3.done === true; });
      });
    });
  });
  record('streams', 'ReadableStream_pipeThrough', function () {
    if (!isFn(ReadableStream) || !isFn(TransformStream)) return 'missing:' + (isFn(ReadableStream) ? 'no TS' : 'no RS');
    var rs = new ReadableStream({start: function (c) { c.enqueue('x'); c.close(); }});
    var ts = new TransformStream({transform: function (chunk, ctrl) { return ctrl.enqueue(chunk.toUpperCase()); }});
    var reader = rs.pipeThrough(ts).getReader();
    return reader.read().then(function (r) { return r.value === 'X' && r.done === false; });
  });
  record('streams', 'Response_text_stream', function () {
    if (!isFn(Response)) return 'missing';
    var r = new Response(new ReadableStream({start: function (c) { c.enqueue(new TextEncoder().encode('hi')); c.close(); }}));
    return r.text().then(function (t) { return t === 'hi'; });
  });
  record('streams', 'CompressionStream', function () { return isFn(CompressionStream) ? 'present' : 'missing'; });
  record('streams', 'DecompressionStream', function () { return isFn(DecompressionStream) ? 'present' : 'missing'; });
  record('streams', 'TextEncoder_roundtrip', function () {
    var b = new TextEncoder().encode('héllo');
    return b.length === 6 && new TextDecoder().decode(b) === 'héllo';
  });
  record('streams', 'TextDecoder_stream', function () {
    var d = new TextDecoder(); var u = new TextEncoder().encode('abc');
    return d.decode(u, {stream: true}) === 'abc';
  });
  record('streams', 'Blob_stream', function () {
    if (!isFn(Blob) || !Blob.prototype.stream) return 'missing';
    return new Blob(['abc']).stream().getReader().read().then(function (r) { return r.done === false && r.value != null; });
  });
  record('streams', 'Blob_text', function () {
    return new Blob(['xyz']).text().then(function (t) { return t === 'xyz'; });
  });
  record('streams', 'Blob_arrayBuffer', function () {
    return new Blob(['xyz']).arrayBuffer().then(function (b) { return b instanceof ArrayBuffer && b.byteLength === 3; });
  });
  record('streams', 'ReadableStream_from', function () {
    if (!isFn(ReadableStream) || !isFn(ReadableStream.from)) return 'missing';
    return ReadableStream.from(['a', 'b']).getReader().read().then(function (r) { return r.value === 'a'; });
  });

  // ---------- Text / URL ----------
  record('texturl', 'URL_parse', function () {
    var u = new URL('https://user:pw@Example.com:8443/a/b?x=1#h');
    return u.protocol === 'https:' && u.hostname === 'example.com' && u.port === '8443' && u.searchParams.get('x') === '1' && u.hash === '#h';
  });
  record('texturl', 'URLSearchParams', function () {
    var p = new URLSearchParams('a=1&b=2&a=3');
    p.append('c', '4');
    return p.get('a') === '1' && p.getAll('a').length === 2 && p.get('c') === '4' && p.toString().indexOf('a=1') >= 0;
  });
  record('texturl', 'URL_canParse', function () { return isFn(URL.canParse) && URL.canParse('https://a.test/') && !URL.canParse('not a url'); });
  record('texturl', 'structuredClone_basic', function () {
    var o = {a: 1, b: [1, 2], c: new Date(5), d: {e: 'x'}};
    var c = structuredClone(o);
    return c.a === 1 && c.b[1] === 2 && c.c instanceof Date && c.d.e === 'x' && c.b !== o.b;
  });
  record('texturl', 'structuredClone_transfer', function () {
    if (!isFn(structuredClone)) return 'missing';
    var buf = new ArrayBuffer(8);
    new Uint8Array(buf)[0] = 7;
    var c = structuredClone({b: buf, view: new Uint8Array(buf)}, {transfer: [buf]});
    return { cloned: c.b instanceof ArrayBuffer, bytes: new Uint8Array(c.b)[0] === 7, viewBytes: c.view instanceof Uint8Array && c.view[0] === 7, detached: buf.byteLength === 0 };
  });
  record('texturl', 'structuredClone_map_set', function () {
    var m = new Map([['k', 1]]); var s = new Set([1, 2]);
    var c = structuredClone({m: m, s: s});
    return c.m.get('k') === 1 && c.s.has(2);
  });
  record('texturl', 'structuredClone_error', function () {
    var e = structuredClone(new TypeError('bad'));
    return e instanceof Error && e.name === 'TypeError' && e.message === 'bad';
  });
  record('texturl', 'atob_btoa', function () { return btoa('hello') === 'aGVsbG8=' && atob('aGVsbG8=') === 'hello'; });
  record('texturl', 'btoa_unicode_throws', function () { try { btoa('hé'); return 'no-throw'; } catch (e) { return e.name === 'InvalidCharacterError'; } });
  record('texturl', 'Window_base64', function () { return window.atob === atob && window.btoa === btoa; });
  record('texturl', 'queueMicrotask', function () {
    if (!isFn(queueMicrotask)) return 'missing';
    return new Promise(function (res) {
      var seen = false;
      queueMicrotask(function () { seen = true; });
      Promise.resolve().then(function () { res(seen === true); });
    });
  });
  record('texturl', 'globalThis_window_self_top', function () {
    return window === globalThis && self === globalThis && top === globalThis && parent === window;
  });
  record('texturl', 'WebSocket_exists', function () { return typeof WebSocket; });
  record('texturl', 'MessageChannel', function () {
    if (!isFn(MessageChannel)) return 'missing';
    return new Promise(function (res) {
      var ch = new MessageChannel();
      ch.port1.onmessage = function (e) { res(e.data === 'ping'); };
      ch.port2.postMessage('ping');
      setTimeout(function () { res('timeout'); }, 300);
    });
  });
  record('texturl', 'MessagePort_transfer', function () {
    if (!isFn(MessageChannel)) return 'missing';
    return new Promise(function (res) {
      var ch = new MessageChannel();
      window.__probePort = ch.port2;
      setTimeout(function () { res('n/a'); }, 1);
    });
  });

  // ---------- Intl ----------
  record('intl', 'DateTimeFormat', function () {
    var f = new Intl.DateTimeFormat('en-US', {year: 'numeric', month: '2-digit', day: '2-digit', timeZone: 'UTC'});
    return f.format(new Date(Date.UTC(2024, 0, 2))) === '01/02/2024';
  });
  record('intl', 'NumberFormat', function () {
    return new Intl.NumberFormat('en-US', {style: 'currency', currency: 'USD'}).format(1234.5) === '$1,234.50';
  });
  record('intl', 'NumberFormat_compact', function () {
    return new Intl.NumberFormat('en-US', {notation: 'compact'}).format(1500).indexOf('1.5') === 0;
  });
  record('intl', 'PluralRules', function () {
    var p = new Intl.PluralRules('en-US');
    return typeof p.select === 'function' && p.select(1) === 'one' && p.select(2) === 'other';
  });
  record('intl', 'RelativeTimeFormat', function () {
    if (!Intl.RelativeTimeFormat) return 'missing';
    return new Intl.RelativeTimeFormat('en-US', {numeric: 'auto'}).format(-1, 'day');
  });
  record('intl', 'ListFormat', function () {
    if (!Intl.ListFormat) return 'missing';
    return new Intl.ListFormat('en-US', {type: 'conjunction'}).format(['a', 'b', 'c']);
  });
  record('intl', 'Collator', function () {
    return new Intl.Collator('en-US').compare('a', 'b') < 0;
  });
  record('intl', 'getCanonicalLocales', function () { return JSON.stringify(Intl.getCanonicalLocales('EN-us')); });
  record('intl', 'resolvedOptions_timeZone', function () { return new Intl.DateTimeFormat().resolvedOptions().timeZone; });
  record('intl', 'Locale', function () {
    if (!Intl.Locale) return 'missing';
    return new Intl.Locale('en-US').language === 'en';
  });
  record('intl', 'Segmenter', function () {
    if (!Intl.Segmenter) return 'missing';
    var segs = Array.from(new Intl.Segmenter('en', {granularity: 'word'}).segment('hi there'));
    return segs.length > 0;
  });

  // ---------- Crypto ----------
  record('crypto', 'subtle_digest', function () {
    if (!crypto || !crypto.subtle) return 'no-subtle';
    return crypto.subtle.digest('SHA-256', new TextEncoder().encode('abc')).then(function (b) {
      var hex = Array.from(new Uint8Array(b)).map(function (x) { return x.toString(16).padStart(2, '0'); }).join('');
      return hex === 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad';
    });
  });
  record('crypto', 'getRandomValues', function () {
    var a = new Uint8Array(16); crypto.getRandomValues(a);
    return a.some(function (x) { return x !== 0; });
  });
  record('crypto', 'randomUUID', function () {
    return isFn(crypto.randomUUID) && /^[0-9a-f-]{36}$/.test(crypto.randomUUID());
  });
  record('crypto', 'subtle_hmac_sign', function () {
    if (!crypto || !crypto.subtle) return 'no-subtle';
    return crypto.subtle.generateKey({name: 'HMAC', hash: 'SHA-256'}, true, ['sign', 'verify']).then(function (k) {
      return crypto.subtle.sign('HMAC', k, new TextEncoder().encode('m')).then(function (sig) {
        return sig.byteLength === 32;
      });
    });
  });
  record('crypto', 'subtle_encrypt_aesgcm', function () {
    if (!crypto || !crypto.subtle) return 'no-subtle';
    return crypto.subtle.generateKey({name: 'AES-GCM', length: 256}, true, ['encrypt', 'decrypt']).then(function (k) {
      var iv = crypto.getRandomValues(new Uint8Array(12));
      return crypto.subtle.encrypt({name: 'AES-GCM', iv: iv}, k, new TextEncoder().encode('secret')).then(function (ct) {
        return crypto.subtle.decrypt({name: 'AES-GCM', iv: iv}, k, ct).then(function (pt) {
          return new TextDecoder().decode(pt) === 'secret';
        });
      });
    });
  });
  record('crypto', 'subtle_generateKey_ecdsa_exists', function () {
    if (!crypto || !crypto.subtle) return 'no-subtle';
    return typeof crypto.subtle.importKey === 'function' && typeof crypto.subtle.deriveBits === 'function';
  });

  // ---------- Storage ----------
  record('storage', 'localStorage', function () {
    localStorage.setItem('k', 'v1');
    var ok = localStorage.getItem('k') === 'v1' && localStorage.length >= 1 && localStorage.key(0) !== undefined;
    localStorage.removeItem('k');
    return ok && localStorage.getItem('k') === null;
  });
  record('storage', 'sessionStorage', function () {
    sessionStorage.setItem('sk', 's1');
    return sessionStorage.getItem('sk') === 's1';
  });
  record('storage', 'storage_event_construct', function () {
    var e = new StorageEvent('storage', {key: 'k', newValue: 'v'});
    return e.key === 'k' && e.newValue === 'v';
  });
  record('storage', 'cookie', function () {
    document.cookie = 'probe_cookie=1; path=/';
    return document.cookie.indexOf('probe_cookie=1') >= 0;
  });
  record('storage', 'caches', function () { return typeof caches; });
  record('storage', 'indexedDB', function () { return typeof indexedDB; });
  record('storage', 'BroadcastChannel', function () {
    if (!isFn(BroadcastChannel)) return 'missing';
    return new Promise(function (res) {
      var a = new BroadcastChannel('probe-bc'); var b = new BroadcastChannel('probe-bc');
      b.onmessage = function (ev) { a.close(); b.close(); res(ev.data === 'hi'); };
      a.postMessage('hi');
      setTimeout(function () { a.close(); b.close(); res('timeout'); }, 500);
    });
  });

  // ---------- CSSOM ----------
  record('cssom', 'matchMedia', function () {
    var m = matchMedia('(min-width: 100px)');
    return m && typeof m.matches === 'boolean' && isFn(m.addEventListener) && m.media === '(min-width: 100px)';
  });
  record('cssom', 'getComputedStyle_pseudo', function () {
    var d = document.createElement('div'); document.body.appendChild(d);
    var cs = getComputedStyle(d, '::before');
    var ok = cs !== null && cs.content !== undefined;
    d.remove();
    return ok;
  });
  record('cssom', 'style_sheet_cssRules', function () {
    var st = document.createElement('style');
    st.textContent = '.probe-x { color: rgb(1, 2, 3); }';
    document.head.appendChild(st);
    var sheet = st.sheet;
    var ok = sheet && sheet.cssRules && sheet.cssRules.length === 1 && sheet.cssRules[0].selectorText === '.probe-x';
    st.remove();
    return ok;
  });
  record('cssom', 'CSS_escape_supports', function () {
    return { escape: isFn(CSS.escape), escaped: isFn(CSS.escape) ? CSS.escape('a.b') : null, supports: isFn(CSS.supports) };
  });
  record('cssom', 'style_offsetWidth', function () {
    var d = document.createElement('div'); d.style.width = '40px'; d.style.height = '10px';
    document.body.appendChild(d);
    var ok = d.offsetWidth === 40 && d.offsetHeight === 10;
    d.remove();
    return ok;
  });
  record('cssom', 'getBoundingClientRect', function () {
    var d = document.createElement('div'); d.style.width = '30px'; d.style.height = '10px';
    document.body.appendChild(d);
    var r = d.getBoundingClientRect();
    var ok = r.width === 30 && r.height === 10 && typeof r.top === 'number';
    d.remove();
    return ok;
  });

  // ---------- Canvas / WebGL ----------
  record('canvas', 'canvas_2d', function () {
    var c = document.createElement('canvas'); c.width = 10; c.height = 10;
    var g = c.getContext('2d');
    if (!g) return 'no-context';
    g.fillStyle = '#ff0000'; g.fillRect(0, 0, 10, 10);
    var d = g.getImageData(2, 2, 1, 1).data;
    return d[0] === 255 && d[1] === 0 && d[2] === 0 && d[3] === 255;
  });
  record('canvas', 'canvas_toDataURL', function () {
    var c = document.createElement('canvas'); c.width = 4; c.height = 4;
    var g = c.getContext('2d'); g.fillRect(0, 0, 4, 4);
    return c.toDataURL().indexOf('data:image/png') === 0;
  });
  record('canvas', 'canvas_webgl', function () {
    var c = document.createElement('canvas'); c.width = 10; c.height = 10;
    var gl = c.getContext('webgl') || c.getContext('experimental-webgl');
    if (!gl) return 'no-webgl';
    return {vendor: gl.getParameter(gl.VENDOR), version: gl.getParameter(gl.VERSION), rendererType: typeof gl.getParameter(gl.RENDERER)};
  });
  record('canvas', 'canvas_webgl2', function () {
    var c = document.createElement('canvas');
    var gl = c.getContext('webgl2');
    return gl ? 'present' : 'no-webgl2';
  });
  record('canvas', 'OffscreenCanvas', function () {
    if (!isFn(OffscreenCanvas)) return 'missing';
    var o = new OffscreenCanvas(4, 4);
    var g = o.getContext('2d');
    return !!g && o.width === 4;
  });
  record('canvas', 'Path2D', function () {
    if (!isFn(Path2D)) return 'missing';
    var p = new Path2D(); p.rect(0, 0, 5, 5); return true;
  });

  // ---------- Navigator / Location / History / Events ----------
  record('navigator', 'userAgent', function () { return navigator.userAgent; });
  record('navigator', 'appVersion', function () { return navigator.appVersion; });
  record('navigator', 'platform', function () { return navigator.platform; });
  record('navigator', 'language', function () { return navigator.language; });
  record('navigator', 'languages', function () { return Array.isArray(navigator.languages) && navigator.languages.length > 0; });
  record('navigator', 'hardwareConcurrency', function () { return navigator.hardwareConcurrency > 0; });
  record('navigator', 'deviceMemory', function () { return typeof navigator.deviceMemory; });
  record('navigator', 'vendor', function () { return navigator.vendor; });
  record('navigator', 'onLine', function () { return navigator.onLine === true; });
  record('navigator', 'cookieEnabled', function () { return navigator.cookieEnabled === true; });
  record('navigator', 'maxTouchPoints', function () { return navigator.maxTouchPoints === 0; });
  record('navigator', 'webdriver', function () { return navigator.webdriver === false; });
  record('navigator', 'plugins_length', function () { return navigator.plugins.length; });
  record('navigator', 'mimeTypes_length', function () { return navigator.mimeTypes.length; });
  record('navigator', 'clipboard_exists', function () { return typeof navigator.clipboard; });
  record('navigator', 'permissions_query', function () {
    if (!navigator.permissions) return 'missing';
    return navigator.permissions.query({name: 'geolocation'}).then(function (s) { return s.state; });
  });
  record('navigator', 'credentials_exists', function () { return typeof navigator.credentials; });
  record('navigator', 'serviceWorker_exists', function () { return typeof navigator.serviceWorker; });
  record('navigator', 'mediaDevices_exists', function () { return typeof navigator.mediaDevices; });
  record('navigator', 'storage_estimate', function () {
    if (!navigator.storage) return 'missing';
    return navigator.storage.estimate().then(function (e) { return e.quota > 0; });
  });
  record('navigator', 'sendBeacon', function () { return typeof navigator.sendBeacon; });
  record('navigator', 'connection', function () { return typeof navigator.connection; });

  record('env', 'location', function () { return location.protocol + ':' + location.hostname + ':' + location.pathname; });
  record('env', 'history_state', function () {
    history.replaceState({p: 1}, '', location.pathname + '?h=1');
    var ok = history.state && history.state.p === 1 && location.search === '?h=1';
    history.replaceState(null, '', location.pathname);
    return ok;
  });
  record('env', 'innerWidth_innerHeight', function () { return window.innerWidth > 0 && window.innerHeight > 0; });
  record('env', 'devicePixelRatio', function () { return window.devicePixelRatio; });
  record('env', 'screen', function () { return screen.width > 0 && screen.height > 0 && screen.colorDepth > 0; });
  record('env', 'EventTarget_dispatch', function () {
    var t = new EventTarget(); var hit = 0;
    t.addEventListener('x', function (e) { hit += e.detail || 1; });
    t.dispatchEvent(new CustomEvent('x', {detail: 2}));
    return hit === 2;
  });
  record('env', 'CustomEvent_bubbles', function () {
    var d = document.createElement('div'); document.body.appendChild(d);
    var hit = 0;
    document.body.addEventListener('probe-evt', function () { hit++; });
    d.dispatchEvent(new CustomEvent('probe-evt', {bubbles: true}));
    d.remove();
    return hit === 1;
  });
  record('env', 'requestAnimationFrame', function () {
    return new Promise(function (res) {
      var id = requestAnimationFrame(function (t) { res(typeof t === 'number' && t > 0); });
      setTimeout(function () { res('timeout:' + id); }, 400);
    });
  });
  record('env', 'requestIdleCallback', function () { return typeof requestIdleCallback; });
  record('env', 'performance_now', function () { return performance.now() > 0 && isFn(performance.getEntriesByType); });
  record('env', 'DOMParser_contentType', function () {
    return new DOMParser().parseFromString('<html></html>', 'text/html').contentType;
  });

  return new Promise(function (resolve) {
    // Let async checks settle (fetch/streams/crypto/observers).
    setTimeout(function () {
      var pending = [];
      for (var c in out) for (var k in out[c]) if (out[c][k] === 'PENDING') pending.push(c + '.' + k);
      out.__pending = pending;
      resolve(JSON.stringify(out));
    }, 1000);
  });
})()
