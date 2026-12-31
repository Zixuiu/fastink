/* FastInk fingerprint probe.
 * Runs in a page and returns a JSON string of raw signals plus per-group and
 * overall hashes. Kept dependency-free so it works on Obscura and Camoufox
 * alike. Hash is cyrb53 (53-bit) rendered in hex.
 */
window.__probePromise = (async () => {
  const cyrb53 = (str, seed = 0) => {
    let h1 = 0xdeadbeef ^ seed, h2 = 0x41c6ce57 ^ seed;
    for (let i = 0, ch; i < str.length; i++) {
      ch = str.charCodeAt(i);
      h1 = Math.imul(h1 ^ ch, 2654435761);
      h2 = Math.imul(h2 ^ ch, 1597334677);
    }
    h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
    h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);
    return (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(16).padStart(14, "0");
  };
  const h = (v) => cyrb53(typeof v === "string" ? v : JSON.stringify(v));
  const withTimeout = (p, ms, fallback) => Promise.race([
    Promise.resolve(p).catch((e) => "err:" + e.message),
    new Promise((res) => setTimeout(() => res(fallback), ms)),
  ]);

  const raw = {};
  const groups = {};

  // ---- navigator ----
  const n = navigator;
  const nav = {
    userAgent: n.userAgent,
    appVersion: n.appVersion,
    appName: n.appName,
    appCodeName: n.appCodeName,
    platform: n.platform,
    oscpu: n.oscpu ?? null,
    vendor: n.vendor,
    vendorSub: n.vendorSub ?? null,
    product: n.product,
    productSub: n.productSub ?? null,
    language: n.language,
    languages: (n.languages || []).join(","),
    hardwareConcurrency: n.hardwareConcurrency ?? null,
    deviceMemory: n.deviceMemory ?? null,
    maxTouchPoints: n.maxTouchPoints ?? null,
    webdriver: n.webdriver ?? null,
    cookieEnabled: n.cookieEnabled ?? null,
    doNotTrack: n.doNotTrack ?? null,
    pdfViewerEnabled: n.pdfViewerEnabled ?? null,
    plugins: Array.from(n.plugins || []).map((p) => p.name).join("|"),
    pluginCount: n.plugins ? n.plugins.length : null,
    mimeTypes: n.mimeTypes ? n.mimeTypes.length : null,
    hardwareConcurrencyType: typeof n.hardwareConcurrency,
    connection: n.connection
      ? {
          effectiveType: n.connection.effectiveType,
          downlink: n.connection.downlink,
          rtt: n.connection.rtt,
          saveData: n.connection.saveData,
        }
      : null,
    userAgentData: n.userAgentData
      ? {
          brands: (n.userAgentData.brands || []).map((b) => `${b.brand}/${b.version}`).join(","),
          mobile: n.userAgentData.mobile,
          platform: n.userAgentData.platform,
        }
      : null,
  };
  raw.navigator = nav;
  groups.navigator = h(nav);

  // ---- screen / window ----
  const sw = screen;
  const scr = {
    width: sw.width,
    height: sw.height,
    availWidth: sw.availWidth,
    availHeight: sw.availHeight,
    colorDepth: sw.colorDepth,
    pixelDepth: sw.pixelDepth,
    innerWidth: window.innerWidth,
    innerHeight: window.innerHeight,
    outerWidth: window.outerWidth,
    outerHeight: window.outerHeight,
    screenX: window.screenX,
    screenY: window.screenY,
    devicePixelRatio: window.devicePixelRatio,
  };
  raw.screen = scr;
  groups.screen = h(scr);

  // ---- locale / time ----
  const ro = Intl.DateTimeFormat().resolvedOptions();
  const tz = {
    timeZone: ro.timeZone,
    locale: ro.locale,
    calendar: ro.calendar,
    numberingSystem: ro.numberingSystem,
    offset: new Date(2026, 0, 15).getTimezoneOffset(),
    offsetSummer: new Date(2026, 6, 15).getTimezoneOffset(),
    dateString: new Date(2026, 0, 15, 12, 0, 0).toString(),
    intlDate: new Intl.DateTimeFormat(undefined, { dateStyle: "full", timeStyle: "long" }).format(new Date(2026, 0, 15, 12)),
    number: new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 }).format(1234567.891),
    currency: new Intl.NumberFormat(undefined, { style: "currency", currency: "USD" }).format(1234.5),
    weekInfoFirstDay: ro.weekInfo ? ro.weekInfo.firstDay : null,
  };
  raw.timezone = tz;
  groups.timezone = h(tz);

  // ---- canvas 2d ----
  let canvasHash = null, canvasPixels = null, textMetrics = null;
  try {
    const c = document.createElement("canvas");
    c.width = 240; c.height = 60;
    const ctx = c.getContext("2d");
    ctx.textBaseline = "top";
    ctx.fillStyle = "#f60";
    ctx.fillRect(100, 1, 62, 20);
    ctx.fillStyle = "#069";
    ctx.font = "16px Arial";
    ctx.fillText("FastInk probe 1234 !@#$%", 2, 15);
    ctx.fillStyle = "rgba(102, 204, 0, 0.7)";
    ctx.fillText("FastInk probe 1234 !@#$%", 4, 17);
    canvasHash = h(c.toDataURL());
    const data = ctx.getImageData(0, 0, 240, 60).data;
    let acc = 0;
    for (let i = 0; i < data.length; i += 4) acc = (acc * 31 + data[i] + data[i + 1] * 3 + data[i + 2] * 7) >>> 0;
    canvasPixels = acc.toString(16);
    const m = ctx.measureText("FastInk probe 1234 !@#$%");
    textMetrics = [m.width, m.actualBoundingBoxAscent ?? null, m.actualBoundingBoxDescent ?? null].join(",");
  } catch (e) {
    canvasHash = "err:" + e.message;
  }
  raw.canvas = { dataURL: canvasHash, pixels: canvasPixels, textMetrics };
  groups.canvas = h(raw.canvas);

  // ---- WebGL ----
  const glInfo = { available: false };
  try {
    const c = document.createElement("canvas");
    const gl = c.getContext("webgl") || c.getContext("experimental-webgl");
    if (gl) {
      glInfo.available = true;
      const dbg = gl.getExtension("WEBGL_debug_renderer_info");
      glInfo.vendor = gl.getParameter(gl.VENDOR);
      glInfo.renderer = gl.getParameter(gl.RENDERER);
      glInfo.unmaskedVendor = dbg ? gl.getParameter(dbg.UNMASKED_VENDOR_WEBGL) : null;
      glInfo.unmaskedRenderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : null;
      glInfo.version = gl.getParameter(gl.VERSION);
      glInfo.shading = gl.getParameter(gl.SHADING_LANGUAGE_VERSION);
      glInfo.maxTextureSize = gl.getParameter(gl.MAX_TEXTURE_SIZE);
      glInfo.maxViewportDims = Array.from(gl.getParameter(gl.MAX_VIEWPORT_DIMS) || []).join("x");
      glInfo.extensions = (gl.getSupportedExtensions() || []).slice().sort().join(",");
      glInfo.extensionCount = gl.getSupportedExtensions() ? gl.getSupportedExtensions().length : 0;
      const precision = gl.getShaderPrecisionFormat(gl.FRAGMENT_SHADER, gl.HIGH_FLOAT);
      glInfo.highFloatPrecision = precision ? [precision.rangeMin, precision.rangeMax, precision.precision].join("/") : null;
    }
    glInfo.webgl2 = !!document.createElement("canvas").getContext("webgl2");
  } catch (e) {
    glInfo.error = e.message;
  }
  raw.webgl = glInfo;
  groups.webgl = h(glInfo);

  // ---- Audio ----
  let audioInfo = null;
  try {
    const OfflineCtx = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    if (OfflineCtx) {
      const actx = new OfflineCtx(1, 44100, 44100);
      const osc = actx.createOscillator();
      osc.type = "triangle";
      osc.frequency.value = 10000;
      const comp = actx.createDynamicsCompressor();
      comp.threshold.value = -50;
      comp.knee.value = 40;
      comp.ratio.value = 12;
      comp.attack.value = 0;
      comp.release.value = 0.25;
      osc.connect(comp);
      comp.connect(actx.destination);
      osc.start(0);
      const buf = await withTimeout(actx.startRendering(), 2000, null);
      if (!buf) throw new Error("offline audio timed out");
      const d = buf.getChannelData(0);
      let acc = 0;
      for (let i = 4500; i < 5000; i++) acc += Math.abs(d[i]);
      audioInfo = String(acc);
    }
  } catch (e) {
    audioInfo = "err:" + e.message;
  }
  raw.audio = audioInfo;
  groups.audio = h(audioInfo);

  // ---- Fonts ----
  const fontList = [
    "Arial", "Arial Black", "Calibri", "Cambria", "Comic Sans MS", "Consolas", "Courier New",
    "DejaVu Sans", "DejaVu Serif", "Georgia", "Helvetica", "Impact", "Liberation Sans",
    "Liberation Serif", "Noto Sans", "Roboto", "Segoe UI", "Tahoma", "Times New Roman",
    "Trebuchet MS", "Ubuntu", "Verdana", "Wingdings", "Cantarell", "FreeSans", "Symbola",
  ];
  const fontResult = {};
  try {
    const c = document.createElement("canvas");
    const ctx = c.getContext("2d");
    const base = "mmmmmmmmmmlli";
    const baseWidth = (f) => { ctx.font = `72px ${f}`; return ctx.measureText(base).width; };
    const defaultSans = baseWidth("sans-serif");
    const defaultSerif = baseWidth("serif");
    const defaultMono = baseWidth("monospace");
    const domWidth = (f) => {
      const el = document.createElement("span");
      el.style.cssText = "position:absolute;left:-9999px;top:-9999px;visibility:hidden;white-space:nowrap;font-size:72px;font-family:" + f;
      el.textContent = base;
      document.body.appendChild(el);
      const w = el.getBoundingClientRect().width;
      const ow = el.offsetWidth;
      el.remove();
      return { rect: w, offset: ow };
    };
    const domSans = domWidth("sans-serif");
    const domMono = domWidth("monospace");
    for (const f of fontList) {
      const w = baseWidth(`'${f}'`);
      const w2 = baseWidth(`'${f}', monospace`);
      const detected = w !== defaultSans || w2 !== defaultMono;
      const d = domWidth(`'${f}'`);
      const d2 = domWidth(`'${f}', monospace`);
      const domDetected = d.offset !== domSans.offset || d.rect !== domSans.rect ||
        d2.offset !== domMono.offset || d2.rect !== domMono.rect;
      const check = document.fonts && document.fonts.check ? document.fonts.check(`16px '${f}'`) : null;
      fontResult[f] = {
        measured: detected,
        domMeasured: domDetected,
        domMatchesCanvas: Math.abs(d.rect - w) <= 1 && Math.abs(d2.rect - w2) <= 1,
        fontsCheck: check,
      };
    }
    raw.fontDefaults = { sans: defaultSans, serif: defaultSerif, mono: defaultMono, domSans: domSans.rect, domMono: domMono.rect };
  } catch (e) {
    fontResult.error = e.message;
  }
  raw.fonts = fontResult;
  groups.fonts = h(fontResult);

  // ---- media devices ----
  let devices = null;
  try {
    if (navigator.mediaDevices && navigator.mediaDevices.enumerateDevices) {
      const list = await withTimeout(navigator.mediaDevices.enumerateDevices(), 1500, []);
      devices = list.map((d) => `${d.kind}:${d.deviceId ? "id" : "noid"}`).join(",");
    }
  } catch (e) {
    devices = "err:" + e.message;
  }
  raw.mediaDevices = devices;
  groups.mediaDevices = h(devices);

  // ---- speech synthesis ----
  let voices = null;
  try {
    if (window.speechSynthesis) {
      const v = speechSynthesis.getVoices();
      voices = v.map((x) => `${x.name}:${x.lang}`).sort().join("|");
    }
  } catch (e) {
    voices = "err:" + e.message;
  }
  raw.speechVoices = voices;
  groups.speech = h(voices);

  // ---- headless / automation signals ----
  const nativeCheck = (fn) => {
    try {
      if (typeof fn !== "function") return "missing";
      return /\{\s*\[native code\]\s*\}/.test(Function.prototype.toString.call(fn));
    } catch (e) { return "err"; }
  };
  const getterOf = (obj, prop) => {
    try {
      const d = Object.getOwnPropertyDescriptor(obj, prop);
      return d && d.get ? d.get : null;
    } catch (e) { return null; }
  };
  const stealth = {
    webdriver: n.webdriver,
    chrome: typeof window.chrome,
    pluginsLen: n.plugins ? n.plugins.length : null,
    languagesLen: n.languages ? n.languages.length : null,
    permissionsNotification: null,
    outerEqualsInner: window.outerWidth === window.innerWidth && window.outerHeight === window.innerHeight,
    screenAvailDiff: sw.height - sw.availHeight,
    toStringNavigator: nativeCheck(getterOf(Navigator.prototype, "userAgent")),
    toStringWebdriver: nativeCheck(getterOf(Navigator.prototype, "webdriver")),
    toStringCanvasToDataURL: nativeCheck(HTMLCanvasElement.prototype.toDataURL),
    toStringEvalLength: String(eval).length,
    errorStackHead: (() => { try { throw new Error("x"); } catch (e) { return String(e.stack).split("\n").slice(0, 2).join(" | "); } })(),
    permissions: {},
  };
  try {
    if (navigator.permissions && navigator.permissions.query) {
      for (const name of ["geolocation", "notifications", "camera", "microphone"]) {
        const st = await withTimeout(navigator.permissions.query({ name }), 1000, { state: "timeout" });
        stealth.permissions[name] = st.state;
      }
    }
  } catch (e) {
    stealth.permissionsError = e.message;
  }
  raw.stealth = stealth;
  groups.stealth = h(stealth);

  // ---- storage ----
  let storage = null;
  try {
    storage = { localStorage: typeof window.localStorage, indexedDB: typeof window.indexedDB, cookie: n.cookieEnabled };
    if (navigator.storage && navigator.storage.estimate) {
      const est = await withTimeout(navigator.storage.estimate(), 1500, {});
      storage.quotaMb = Math.round((est.quota || 0) / 1048576);
      storage.usage = est.usage ?? null;
    }
  } catch (e) {
    storage = { error: e.message };
  }
  raw.storage = storage;
  groups.storage = h(storage);

  // ---- misc navigator extensions ----
  raw.misc = {
    userAgentDataFull: n.userAgentData && n.userAgentData.getHighEntropyValues
      ? await withTimeout(n.userAgentData.getHighEntropyValues(["architecture", "bitness", "model", "platformVersion", "uaFullVersion", "wow64"]).then((x) => JSON.stringify(x)), 1500, "timeout")
      : null,
    webgpu: typeof navigator.gpu,
    sharedArrayBuffer: typeof window.SharedArrayBuffer,
    worker: typeof window.Worker,
    WebGL2: typeof window.WebGL2RenderingContext,
    AudioContext: typeof window.AudioContext,
    Notification: typeof window.Notification,
  };
  groups.misc = h(raw.misc);

  const overall = h(groups);
  window.__probeResult = JSON.stringify({ probe: "fastink-fp/1", ua: n.userAgent, groups, overall, raw });
  window.__probeDone = true;
  return window.__probeResult;
})();
window.__probePromise.catch((e) => {
  window.__probeResult = JSON.stringify({ probe: "fastink-fp/1", error: String((e && e.stack) || e), groups: {}, overall: "error", raw: {} });
  window.__probeDone = true;
});
