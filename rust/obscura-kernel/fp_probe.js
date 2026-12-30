(function(){
  var out = {};
  var c = document.createElement('canvas'); c.width = 200; c.height = 40;
  var ctx = c.getContext('2d');
  ctx.fillStyle = '#f60'; ctx.fillRect(0, 0, 200, 40);
  ctx.fillStyle = '#069'; ctx.font = '16px Arial'; ctx.fillText('Obscura probe 123', 10, 24);
  var d = ctx.getImageData(0, 0, 200, 40).data;
  var h = 2166136261 >>> 0;
  for (var i = 0; i < d.length; i++) { h ^= d[i]; h = Math.imul(h, 16777619) >>> 0; }
  out.gid = h.toString(16);
  var url = '';
  try { url = c.toDataURL(); } catch (e) { url = 'ERR ' + e; }
  var h2 = 2166136261 >>> 0;
  for (var j = 0; j < url.length; j++) { h2 ^= url.charCodeAt(j); h2 = Math.imul(h2, 16777619) >>> 0; }
  out.pic = h2.toString(16);
  var fonts = ['Arial','Arial Black','Calibri','Cambria','Consolas','Courier New','Georgia','Impact','Segoe UI','Tahoma','Times New Roman','Trebuchet MS','Verdana','Microsoft YaHei','SimSun','Comic Sans MS'];
  var yes = [];
  for (var k = 0; k < fonts.length; k++) { try { if (document.fonts.check('12px "' + fonts[k] + '"')) yes.push(fonts[k]); } catch (e) {} }
  out.fonts = yes;
  try { out.voices = speechSynthesis.getVoices().map(function(v){ return v.name; }); } catch (e) { out.voices = ['ERR']; }
  try { out.plat = navigator.platform; out.ua = navigator.userAgent; } catch (e) {}
  return JSON.stringify(out);
})()
