(() => {
  const codes = {
    VENDOR: 0x1F00, RENDERER: 0x1F01, VERSION: 0x1F02, SHADING_LANGUAGE_VERSION: 0x8B8C,
    MAX_TEXTURE_SIZE: 0x0D33, MAX_VIEWPORT_DIMS: 0x0D3A, MAX_TEXTURE_IMAGE_UNITS: 0x8872,
    MAX_VERTEX_ATTRIBS: 0x8869, MAX_VERTEX_TEXTURE_IMAGE_UNITS: 0x8B4C,
    MAX_COMBINED_TEXTURE_IMAGE_UNITS: 0x8B4D, MAX_CUBE_MAP_TEXTURE_SIZE: 0x851C,
    MAX_RENDERBUFFER_SIZE: 0x84E8, MAX_FRAGMENT_UNIFORM_VECTORS: 0x8DFD,
    MAX_VARYING_VECTORS: 0x8DFC, MAX_VERTEX_UNIFORM_VECTORS: 0x8DFB,
    ALIASED_LINE_WIDTH_RANGE: 0x846E, ALIASED_POINT_SIZE_RANGE: 0x846D,
    MAX_SAMPLES: 0x8D57, MAX_COLOR_ATTACHMENTS: 0x8CDF, MAX_DRAW_BUFFERS: 0x8824,
    MAX_3D_TEXTURE_SIZE: 0x8073, MAX_ARRAY_TEXTURE_LAYERS: 0x88FF,
    MAX_ELEMENT_INDEX: 0x8D6B, MAX_VERTEX_UNIFORM_BLOCKS: 0x8A2B,
    MAX_UNIFORM_BLOCK_SIZE: 0x8A30,
  };
  const dump = (gl, is2) => {
    if (!gl) return null;
    const params = {};
    for (const name of Object.keys(codes)) {
      let value;
      try { value = gl.getParameter(codes[name]); } catch (e) { value = 'ERR ' + e; }
      if (value && value.BYTES_PER_ELEMENT) value = Array.from(value);
      params[name] = value;
    }
    const debug = gl.getExtension('WEBGL_debug_renderer_info');
    const precision = {};
    for (const [label, type] of [['VERTEX', 0x8B31], ['FRAGMENT', 0x8B30]]) {
      precision[label] = {};
      for (const [name, p] of [['LOW_FLOAT', 0x8DF0], ['MEDIUM_FLOAT', 0x8DF1], ['HIGH_FLOAT', 0x8DF2],
        ['LOW_INT', 0x8DF3], ['MEDIUM_INT', 0x8DF4], ['HIGH_INT', 0x8DF5]]) {
        const r = gl.getShaderPrecisionFormat(type, p);
        precision[label][name] = r ? { min: r.rangeMin, max: r.rangeMax, precision: r.precision } : null;
      }
    }
    const pixels = new Uint8Array(16);
    try {
      gl.clearColor(0, 0, 0, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.readPixels(0, 0, 2, 2, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    } catch (e) {}
    return {
      is2,
      tag: Object.prototype.toString.call(gl),
      lost: gl.isContextLost(),
      attributes: gl.getContextAttributes(),
      params,
      debugRendererInfo: debug ? {
        UNMASKED_VENDOR_WEBGL: gl.getParameter(debug.UNMASKED_VENDOR_WEBGL),
        UNMASKED_RENDERER_WEBGL: gl.getParameter(debug.UNMASKED_RENDERER_WEBGL),
      } : null,
      extensions: gl.getSupportedExtensions(),
      precision,
      readPixels: Array.from(pixels),
    };
  };
  try {
    const gl = document.createElement('canvas').getContext('webgl');
    const gl2 = document.createElement('canvas').getContext('webgl2');
    return JSON.stringify({
      webglAvailable: !!gl,
      webgl2Available: !!gl2,
      webgl: dump(gl, false),
      webgl2: dump(gl2, true),
    });
  } catch (e) {
    return JSON.stringify({ probeError: String(e) });
  }
})()
