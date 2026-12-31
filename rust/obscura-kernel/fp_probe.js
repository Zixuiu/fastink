(async function () {
  function fnv(s) {
    var h = 2166136261 >>> 0;
    for (var i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619) >>> 0; }
    return h.toString(16);
  }
  function dataHash(data) {
    var h = 2166136261 >>> 0;
    for (var i = 0; i < data.length; i++) { h ^= data[i]; h = Math.imul(h, 16777619) >>> 0; }
    return h.toString(16);
  }
  var out = {};
  try {
    out.ua = navigator.userAgent;
    out.platform = navigator.platform;
    out.hw = navigator.hardwareConcurrency;
    out.mem = navigator.deviceMemory;
    out.lang = navigator.language;
    out.langs = Array.from(navigator.languages || []);
  } catch (e) { out.navErr = String(e); }
  try {
    out.tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
    out.tzOffset = new Date(1700000000000).getTimezoneOffset();
    out.dateString = new Date(1700000000000).toString();
    out.dtfSample = new Intl.DateTimeFormat('en-US', { dateStyle: 'short', timeStyle: 'short' }).format(new Date(1700000000000));
  } catch (e) { out.tzErr = String(e); }
  try {
    out.screen = [screen.width, screen.height, screen.availWidth, screen.availHeight];
    out.window = [innerWidth, innerHeight, outerWidth, outerHeight];
    out.dpr = devicePixelRatio;
  } catch (e) { out.screenErr = String(e); }
  try {
    var c = document.createElement('canvas'); c.width = 200; c.height = 40;
    var ctx = c.getContext('2d');
    ctx.fillStyle = '#f60'; ctx.fillRect(0, 0, 200, 40);
    ctx.fillStyle = '#069'; ctx.font = '16px Arial'; ctx.fillText('Obscura probe 123', 10, 24);
    out.canvasText = dataHash(ctx.getImageData(0, 0, 200, 40).data);
    out.canvasTextPic = fnv(c.toDataURL());
  } catch (e) { out.canvasTextErr = String(e); }
  try {
    var r = document.createElement('canvas'); r.width = 100; r.height = 30;
    var rx = r.getContext('2d');
    rx.fillStyle = '#f00'; rx.fillRect(0, 0, 100, 30);
    out.canvasRect = fnv(r.toDataURL());
  } catch (e) { out.canvasRectErr = String(e); }
  try {
    var fonts = ['Arial','Arial Black','Calibri','Cambria','Consolas','Courier New','Georgia','Impact','Segoe UI','Tahoma','Times New Roman','Trebuchet MS','Verdana','Microsoft YaHei','SimSun','Comic Sans MS'];
    var yes = [];
    for (var k = 0; k < fonts.length; k++) { try { if (document.fonts.check('12px "' + fonts[k] + '"')) yes.push(fonts[k]); } catch (e) {} }
    out.fonts = yes;
  } catch (e) { out.fontsErr = String(e); }
  try {
    out.voices = speechSynthesis.getVoices().map(function (v) { return v.name; });
  } catch (e) { out.voices = ['ERR ' + e]; }
  try {
    var AC = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    var ac = new AC(1, 44100, 44100);
    var osc = ac.createOscillator();
    osc.frequency.value = 10000;
    osc.connect(ac.destination);
    osc.start(0);
    var buf = await ac.startRendering();
    var d = buf.getChannelData(0);
    var sum = 0;
    for (var i = 4500; i < 5000; i++) sum += Math.abs(d[i]);
    out.audio = sum;
  } catch (e) { out.audio = 'ERR ' + e; }
  try {
    var ac = new (window.AudioContext || window.webkitAudioContext)();
    out.audioContext = {
      sampleRate: ac.sampleRate,
      state: ac.state,
      baseLatency: ac.baseLatency,
      maxChannelCount: ac.destination.maxChannelCount,
      channelCount: ac.destination.channelCount,
      hasCompressor: typeof ac.createDynamicsCompressor,
      hasAnalyser: typeof ac.createAnalyser,
      hasGain: typeof ac.createGain,
      hasStereoPanner: typeof ac.createStereoPanner,
    };
    var c2 = new (window.OfflineAudioContext || window.webkitOfflineAudioContext)(1, 128, 44100);
    out.offlineAudio = {
      hasCompressor: typeof c2.createDynamicsCompressor,
      maxChannelCount: c2.destination.maxChannelCount,
    };
  } catch (e) { out.audioContext = 'ERR ' + e; }
  try {
    out.speech = speechSynthesis.getVoices().map(function (v) { return v.name + ':' + v.lang; });
    out.speechToString = Function.prototype.toString.call(speechSynthesis.getVoices);
  } catch (e) { out.speech = 'ERR ' + e; }
  try {
    out.screenDetails = {
      width: screen.width, height: screen.height,
      availWidth: screen.availWidth, availHeight: screen.availHeight,
      colorDepth: screen.colorDepth, pixelDepth: screen.pixelDepth,
      isExtended: screen.isExtended,
      orientation: screen.orientation && screen.orientation.type,
      tag: Object.prototype.toString.call(screen),
      ownKeys: Object.keys(screen),
    };
  } catch (e) { out.screenDetails = 'ERR ' + e; }
  try {
    out.devices = (await navigator.mediaDevices.enumerateDevices()).map(function (d) { return d.kind + ':' + (d.deviceId ? 'id' : 'noid'); });
    out.enumerateDevicesToString = Function.prototype.toString.call(navigator.mediaDevices.enumerateDevices);
  } catch (e) { out.devices = 'ERR ' + e; }
  try {
    var bat = await navigator.getBattery();
    out.battery = { charging: bat.charging, level: bat.level, chargingTime: bat.chargingTime, dischargingTime: bat.dischargingTime };
  } catch (e) { out.battery = 'ERR ' + e; }
  try {
    var gl = document.createElement('canvas').getContext('webgl');
    if (gl) {
      var dbg = gl.getExtension('WEBGL_debug_renderer_info');
      out.webgl = {
        vendor: gl.getParameter(gl.VENDOR),
        renderer: gl.getParameter(gl.RENDERER),
        unmaskedVendor: dbg ? gl.getParameter(dbg.UNMASKED_VENDOR_WEBGL) : null,
        unmaskedRenderer: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : null,
        version: gl.getParameter(gl.VERSION),
        slVersion: gl.getParameter(gl.SHADING_LANGUAGE_VERSION),
        extensionCount: (gl.getSupportedExtensions() || []).length,
      };
    } else {
      out.webgl = null;
    }
  } catch (e) { out.webgl = 'ERR ' + e; }
  return JSON.stringify(out);
})()
