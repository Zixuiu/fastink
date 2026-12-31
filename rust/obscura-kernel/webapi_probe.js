(function(){
  var out = {};
  function safe(fn) { try { return fn(); } catch (e) { return 'THROW:' + (e && e.name) + ':' + (e && e.message); } }
  function tag(v) { try { return Object.prototype.toString.call(v); } catch (e) { return 'ERR'; } }
  out.secureContext = safe(function(){ return window.isSecureContext; });
  out.crossOriginIsolated = safe(function(){ return window.crossOriginIsolated; });
  out.origin = safe(function(){ return location.origin; });
  var names = ['Permissions','PermissionStatus','CacheStorage','Cache','caches','trustedTypes','TrustedTypePolicyFactory','TrustedTypePolicy','TrustedHTML','TrustedScript','TrustedScriptURL','TrustedURL','isSecureContext','crossOriginIsolated','ServiceWorker','ServiceWorkerContainer','ServiceWorkerRegistration','PushManager','indexedDB','IDBFactory','MediaDevices','MediaDeviceInfo','InputDeviceInfo','MediaStream','MediaStreamTrack','Notification','SpeechSynthesis','SpeechSynthesisVoice','BatteryManager','Gamepad','GamepadButton','GamepadEvent','GamepadHapticActuator','CredentialsContainer','PublicKeyCredential','Credential','AuthenticatorResponse','AuthenticatorAssertionResponse','AuthenticatorAttestationResponse','StorageManager','Clipboard','ClipboardItem'];
  out.types = {};
  for (var i = 0; i < names.length; i++) {
    (function(n){ out.types[n] = safe(function(){ return typeof window[n]; }); })(names[i]);
  }
  out.isSecureGetter = safe(function(){ var d = Object.getOwnPropertyDescriptor(window, 'isSecureContext'); return d ? {get: typeof d.get, configurable: d.configurable, enumerable: d.enumerable} : null; });
  out.permissions = safe(function(){
    var p = navigator.permissions;
    return { instance: p instanceof Permissions, ctor: p.constructor.name, queryType: typeof p.query, eventTarget: p instanceof EventTarget };
  });
  out.batteryNow = safe(function(){ return typeof navigator.getBattery; });
  out.gamepadsNow = typeof navigator.getGamepads;
  out.storageNow = safe(function(){ return navigator.storage instanceof StorageManager; });
  out.devicesNow = safe(function(){ return navigator.mediaDevices instanceof MediaDevices; });
  out.swNow = safe(function(){ return navigator.serviceWorker instanceof ServiceWorkerContainer; });
  out.credNow = safe(function(){ return navigator.credentials instanceof CredentialsContainer; });
  out.clipNow = safe(function(){ return navigator.clipboard instanceof Clipboard; });
  out.ttNow = safe(function(){ return trustedTypes instanceof TrustedTypePolicyFactory; });
  out.cachesNow = safe(function(){ return caches instanceof CacheStorage; });
  out.speechNow = safe(function(){ return speechSynthesis instanceof SpeechSynthesis; });
  out.notifType = safe(function(){ return typeof Notification + ':' + Notification.permission + ':' + typeof Notification.requestPermission; });
  out.nativeToString = safe(function(){ return [
    Object.getOwnPropertyDescriptor(Permissions.prototype, 'query').value.toString(),
    Object.getOwnPropertyDescriptor(CacheStorage.prototype, 'open').value.toString(),
    Object.getOwnPropertyDescriptor(TrustedTypePolicyFactory.prototype, 'createPolicy').value.toString(),
    Object.getOwnPropertyDescriptor(MediaDevices.prototype, 'enumerateDevices').value.toString(),
    navigator.getBattery.toString()
  ]; });
  out.missing = {};
  return (async function(){
    out.permissionStates = {};
    var valid = ['geolocation','notifications','camera','microphone','midi','clipboard-read','clipboard-write','persistent-storage','push','screen-wake-lock','background-sync','payment-handler','storage-access','window-management','display-capture','idle-detection','local-fonts','accelerometer','gyroscope','magnetometer'];
    for (var j = 0; j < valid.length; j++) {
      try {
        var st = await navigator.permissions.query({name: valid[j]});
        out.permissionStates[valid[j]] = st.state + ':' + st.name + ':' + (st instanceof PermissionStatus) + ':' + (st instanceof EventTarget) + ':' + tag(st);
      } catch (e) { out.permissionStates[valid[j]] = 'ERR:' + e.name; }
    }
    try { await navigator.permissions.query({name: 'bogus-permission'}); out.permissionBogus = 'resolved'; }
    catch (e) { out.permissionBogus = 'reject:' + e.name; }
    try { await navigator.permissions.query({}); out.permissionEmpty = 'resolved'; }
    catch (e) { out.permissionEmpty = 'reject:' + e.name; }
    var ps = await navigator.permissions.query({name: 'geolocation'});
    out.permissionStatusProto = safe(function(){ return { state: Object.getOwnPropertyDescriptor(PermissionStatus.prototype, 'state') ? 'own' : 'no', onchange: 'onchange' in ps, addEventListener: typeof ps.addEventListener, name: ps.name }; });

    out.cachesApi = await (async function(){
      var r = {};
      try {
        var keys0 = await caches.keys();
        var cache = await caches.open('probe-cache-1');
        r.open = cache instanceof Cache;
        r.name = cache.name;
        r.has = await caches.has('probe-cache-1');
        r.keysHas = (await caches.keys()).indexOf('probe-cache-1') >= 0;
        var resp = new Response('hello-cache', {status: 200, headers: {'content-type': 'text/plain'}});
        await cache.put('https://example.test/a', resp);
        r.putOk = true;
        var hit = await cache.match('https://example.test/a');
        r.matchText = hit ? await hit.text() : null;
        var many = await cache.matchAll('https://example.test/a');
        r.matchAllLen = many.length;
        r.keys2 = await cache.keys();
        r.deleted = await cache.delete('https://example.test/a');
        r.matchAfterDelete = await cache.match('https://example.test/a');
        r.cacheDeleted = await caches.delete('probe-cache-1');
      } catch (e) { r.error = String(e) + ':' + e.name; }
      return r;
    })();

    out.trustedTypesApi = safe(function(){
      var r = {};
      r.empty = trustedTypes.emptyHTML instanceof TrustedHTML;
      r.emptyStr = String(trustedTypes.emptyHTML);
      r.emptyScript = String(trustedTypes.emptyScript);
      r.policyNames0 = trustedTypes.getPolicyNames().slice();
      var policy = trustedTypes.createPolicy('probe-policy-' + Math.floor(Math.random()*1e9), {
        createHTML: function (s) { return '<b>' + s + '</b>'; },
        createScript: function (s) { return 'void 0;' + s; },
        createScriptURL: function (s) { return s; }
      });
      r.policy = policy instanceof TrustedTypePolicy;
      r.policyName = policy.name;
      var html = policy.createHTML('x');
      r.html = String(html);
      r.htmlTag = tag(html);
      r.isHTML = trustedTypes.isHTML(html);
      r.isScript = trustedTypes.isScript(html);
      r.script = String(policy.createScript('y'));
      r.url = String(policy.createScriptURL('https://example.test/z.js'));
      r.defaultPolicyType = typeof trustedTypes.defaultPolicy;
      return r;
    });

    out.indexedDB = await new Promise(function(resolve){
      try {
        var req = indexedDB.open('probe-db-' + Math.floor(Math.random()*1e9), 1);
        req.onupgradeneeded = function () { try { req.result.createObjectStore('s'); } catch (e) {} };
        req.onsuccess = function () { var db = req.result; resolve({ok: true, name: db.name, stores: Array.from(db.objectStoreNames), version: db.version}); try { db.close(); } catch (e) {} };
        req.onerror = function () { resolve({ok: false, error: req.error ? req.error.name : 'unknown'}); };
        setTimeout(function(){ resolve({ok: false, timeout: true}); }, 1000);
      } catch (e) { resolve({ok: false, throw: String(e) + ':' + e.name}); }
    });

    out.serviceWorkerApi = await (async function(){
      var r = {};
      try { await navigator.serviceWorker.register('/sw.js'); r.register = 'resolved'; }
      catch (e) { r.register = 'reject:' + e.name + ':' + String(e.message).slice(0, 80); }
      r.getRegistrations = await navigator.serviceWorker.getRegistrations();
      r.controller = navigator.serviceWorker.controller;
      r.readyIsPromise = navigator.serviceWorker.ready instanceof Promise;
      r.registerNative = navigator.serviceWorker.register instanceof Function;
      return r;
    })();

    out.mediaDevicesApi = await (async function(){
      var r = {};
      try {
        var ds = await navigator.mediaDevices.enumerateDevices();
        r.count = ds.length;
        r.kinds = ds.map(function(d){ return d.kind; });
        r.instances = ds.map(function(d){ return d instanceof MediaDeviceInfo; });
        r.tags = ds.map(function(d){ return tag(d); });
        r.json = ds[0] && ds[0].toJSON ? ds[0].toJSON() : null;
      } catch (e) { r.error = String(e); }
      try { await navigator.mediaDevices.getUserMedia({audio: true}); r.gum = 'resolved'; }
      catch (e) { r.gum = 'reject:' + e.name; }
      return r;
    })();

    out.batteryApi = await (async function(){
      try {
        var b = await navigator.getBattery();
        return { instance: b instanceof BatteryManager, charging: b.charging, level: b.level, chargingTime: b.chargingTime, dischargingTime: b.dischargingTime, tag: tag(b), same: b === (await navigator.getBattery()) };
      } catch (e) { return {error: String(e)}; }
    })();

    out.gamepadsApi = safe(function(){
      var g = navigator.getGamepads();
      return {isArray: Array.isArray(g), length: g.length, values: g.map(function(x){ return x === null ? 'null' : typeof x; }) };
    });

    out.credentialsApi = await (async function(){
      var r = {};
      try { await navigator.credentials.get({publicKey: {challenge: new Uint8Array(32), rpId: location.hostname}}); r.get = 'resolved'; }
      catch (e) { r.get = 'reject:' + e.name; }
      try { await navigator.credentials.create({publicKey: {challenge: new Uint8Array(32), rp: {name: 'probe', id: location.hostname}}}); r.create = 'resolved'; }
      catch (e) { r.create = 'reject:' + e.name; }
      r.store = typeof navigator.credentials.store;
      r.preventSilentAccess = typeof navigator.credentials.preventSilentAccess;
      try { r.uvpaa = await PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable(); } catch (e) { r.uvpaa = 'ERR:' + e.name; }
      try { r.capabilities = await PublicKeyCredential.getClientCapabilities(); } catch (e) { r.capabilities = 'ERR:' + e.name; }
      try { r.pkcProto = tag(Object.getPrototypeOf(PublicKeyCredential.prototype)); } catch (e) { r.pkcProto = 'ERR:' + e.name; }
      return r;
    })();

    out.storageApi = safe(function(){ return navigator.storage.estimate().then(function(e){ return {quota: e.quota, usageType: typeof e.usage}; }); });
    out.storageApi = await out.storageApi;
    out.clipboardApi = await (async function(){
      var r = {};
      try { r.readText = await navigator.clipboard.readText(); } catch (e) { r.readText = 'reject:' + e.name; }
      try { await navigator.clipboard.writeText('x'); r.writeText = 'resolved'; } catch (e) { r.writeText = 'reject:' + e.name; }
      try { var item = new ClipboardItem({'text/plain': new Blob(['abc'], {type: 'text/plain'})}); r.itemTypes = item.types; } catch (e) { r.itemError = String(e); }
      return r;
    })();

    out.speechApi = safe(function(){
      var v = speechSynthesis.getVoices();
      return {count: v.length, instance: v[0] instanceof SpeechSynthesisVoice, tag: v[0] ? tag(v[0]) : null, name: v[0] ? v[0].name : null, lang: v[0] ? v[0].lang : null };
    });
    out.notificationsApi = await (async function(){
      try {
        var p = await Notification.requestPermission();
        return {permission: Notification.permission, request: p, maxActions: Notification.maxActions};
      } catch (e) { return {error: String(e)}; }
    })();
    out.errors = [];
    return JSON.stringify(out);
  })();
})()
