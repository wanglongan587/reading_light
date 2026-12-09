// Independent, lightweight rain-on-glass study for the throwaway prototype.
// Technique reference: lingering/sliding drop fields, height-gradient refraction,
// mipmapped fog, and pointer clearing. No third-party shader source is imported.

const VERTEX = `#version 300 es
in vec2 aPosition;
out vec2 vUv;
void main(){ vUv = aPosition * .5 + .5; gl_Position = vec4(aPosition,0.,1.); }
`;

const FRAGMENT = `#version 300 es
precision highp float;
in vec2 vUv;
out vec4 outColor;
uniform vec2 uResolution;
uniform vec2 uMediaSize;
uniform float uTime;
uniform float uIntensity;
uniform float uMist;
uniform float uRefraction;
uniform float uHasMedia;
uniform vec2 uPointer;
uniform float uWipe;
uniform float uDarkSpace;
uniform sampler2D uMedia;

#define S(a,b,x) smoothstep(a,b,x)

float hash21(vec2 p){
  p = fract(p * vec2(123.34, 345.45));
  p += dot(p, p + 34.345);
  return fract(p.x * p.y);
}
vec3 hash23(vec2 p){
  float n = hash21(p);
  return fract(vec3(n, hash21(p + n + 17.2), hash21(p + 41.7)) * vec3(1.13,1.37,1.61));
}
float saw(float b,float t){ return S(0.,b,t) * S(1.,b,t); }

vec2 coverUv(vec2 uv){
  float pane = uResolution.x / max(uResolution.y,1.);
  float media = uMediaSize.x / max(uMediaSize.y,1.);
  vec2 q = uv - .5;
  if(pane > media) q.y *= media / pane;
  else q.x *= pane / media;
  return clamp(q + .5, vec2(.002),vec2(.998));
}

vec3 fluid(vec2 uv,float t){
  float wave = sin(uv.x * 3.4 + t * .09) * .055 + sin(uv.y * 4.2 - t * .07) * .035;
  float field = S(-.25,1.05,uv.x * .63 + (1. - uv.y) * .37 + wave);
  vec3 deep = mix(vec3(.055,.115,.105),vec3(.059,.082,.118),uDarkSpace);
  vec3 sage = mix(vec3(.31,.40,.34),vec3(.16,.22,.29),uDarkSpace);
  vec3 col = mix(deep,sage,field * .82);
  vec2 lampAt = vec2(.72 + sin(t*.045)*.025,.31);
  float lamp = exp(-dot((uv-lampAt)*vec2(1.3,1.),(uv-lampAt)*vec2(1.3,1.))*7.5);
  vec3 lampTint = mix(vec3(.58,.37,.16),vec3(.38,.27,.16),uDarkSpace);
  col += lampTint * lamp * mix(.44,.32,uDarkSpace);
  col += vec3(.14,.20,.18) * exp(-length(uv-vec2(.2,.8))*2.4) * .34;
  return col;
}

vec3 backdrop(vec2 uv,float fog){
  if(uHasMedia > .5){
    return textureLod(uMedia,coverUv(uv),fog * 4.8).rgb;
  }
  vec3 clear = fluid(uv,uTime);
  vec3 soft = fluid(mix(uv,vec2(.52,.48),fog*.28),uTime);
  return mix(clear,soft,fog*.65) + vec3(.035,.041,.034) * fog * fog;
}

float stillDrops(vec2 uv,float t){
  vec2 p = uv * 29.;
  vec2 id = floor(p);
  vec2 st = fract(p) - .5;
  vec3 n = hash23(id);
  vec2 center = (n.xy-.5) * .72;
  float d = length(st-center);
  float life = saw(.035,fract(t*.12+n.z));
  return S(.22,.035,d) * (.35+.65*n.x) * life;
}

vec2 slidingDrops(vec2 uv,float t,float scale){
  vec2 original = uv;
  uv.y += t*.34;
  vec2 grid = vec2(7.,3.6)*scale;
  vec2 id = floor(uv*grid);
  float column = hash21(vec2(id.x,4.7));
  uv.y += column;
  id = floor(uv*grid);
  vec3 n = hash23(id);
  vec2 st = fract(uv*grid)-vec2(.5,0.);
  float x = (n.x-.5)*.62;
  float path = original.y*18.;
  x += sin(path+sin(path))*(n.z-.5)*.12;
  float phase = fract(t*.20+n.z);
  // The long first part holds the bead; the last part releases it down the pane.
  float y = (saw(.82,phase)-.5)*.88+.5;
  vec2 p = vec2(x,y);
  float d = length((st-p)*vec2(1.,1.9));
  float head = S(.19,.025,d);
  float taper = sqrt(S(1.,y,st.y));
  float trail = S(.055*taper,.018*taper,abs(st.x-x));
  trail *= S(-.015,.025,st.y-y)*taper*taper;
  float beadsY = fract(original.y*9.)+(st.y-.5);
  float beads = S(.13,.025,length(st-vec2(x,beadsY)));
  return vec2(head + beads*trail*.55,trail);
}

float dropField(vec2 p,float t,float amount){
  float still = stillDrops(p,t) * S(-.35,.8,amount)*1.7;
  vec2 a = slidingDrops(p,t,1.) * S(.12,.82,amount);
  vec2 b = slidingDrops(p*1.73+2.4,t*.89,.93) * S(.0,.58,amount);
  float h = S(.16,1.05,still+a.x+b.x);
  return h;
}
float trailField(vec2 p,float t,float amount){
  vec2 a = slidingDrops(p,t,1.) * S(.12,.82,amount);
  vec2 b = slidingDrops(p*1.73+2.4,t*.89,.93) * S(.0,.58,amount);
  return max(a.y,b.y);
}

void main(){
  float aspect = uResolution.x/max(uResolution.y,1.);
  vec2 p = (vUv-.5)*vec2(aspect,1.)/max(min(aspect,1.),.6)+.5;
  float t = uTime*.72;
  float amount = clamp(uIntensity,0.,1.);
  float h = dropField(p,t,amount);
  float trail = trailField(p,t,amount);

  vec2 gradient = vec2(dFdx(h),dFdy(h));
  vec2 bend = gradient * (.055 + uRefraction*.19);
  bend.x *= uResolution.y/max(uResolution.x,1.);
  vec2 uv = clamp(vUv+bend,vec2(.002),vec2(.998));

  vec2 pointerP = vec2(vUv.x*aspect,vUv.y);
  vec2 pointerAt = vec2(uPointer.x*aspect,uPointer.y);
  float wipe = (1.-S(.035,.145,distance(pointerP,pointerAt)))*uWipe;
  float clear = clamp(max(max(h,trail*.8),wipe),0.,1.);
  float fog = clamp(uMist,0.,1.) * (1.-clear);
  vec3 col = backdrop(uv,fog);

  // Water has a darker rim and a small lamp-facing glint, not a painted white disc.
  float rim = S(.025,.20,h)*(1.-S(.20,.67,h));
  col *= 1.-rim*.17;
  float glint = clamp((-gradient.x+gradient.y)*28.,0.,1.);
  col += vec3(.93,.79,.53)*rim*glint*.24;
  col += vec3(.82,.89,.82)*wipe*.025;

  float vignette = S(1.05,.24,length((vUv-.5)*vec2(.85,1.)));
  col *= .88+.12*vignette;
  outColor = vec4(col,1.);
}
`;

export class RainWindow {
  constructor(canvas, options = {}) {
    this.canvas = canvas;
    this.params = { intensity: 0.58, mist: 0.32, refraction: 0.46, ...options.params };
    this.reducedMotion = Boolean(options.reducedMotion);
    this.motionEnabled = Boolean(options.animate);
    this.darkSpace = Boolean(options.dark);
    this.scene = options.scene || 'fluid';
    this.mediaKind = 'fluid';
    this.media = null;
    this.mediaUrl = null;
    this.pointer = [0.5, 0.5];
    this.wipe = 0;
    this.time = 8;
    this.frames = 0;
    this.raf = 0;
    this.lastFrame = 0;
    this.visible = true;
    this.active = true;
    this.compileOk = false;
    this.renderer = 'canvas2d';
    this.error = '';
    this.onMediaChange = options.onMediaChange || (() => {});
    this.init();
  }

  init() {
    const gl = this.canvas.getContext('webgl2', {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      powerPreference: 'low-power',
      preserveDrawingBuffer: false,
    });
    if (!gl) {
      this.error = 'WebGL2 unavailable; static Canvas2D fallback active';
      this.initFallback();
      return;
    }
    this.gl = gl;
    try {
      const compile = (type, source) => {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
          throw new Error(gl.getShaderInfoLog(shader) || 'Shader compilation failed');
        }
        return shader;
      };
      const program = gl.createProgram();
      gl.attachShader(program, compile(gl.VERTEX_SHADER, VERTEX));
      gl.attachShader(program, compile(gl.FRAGMENT_SHADER, FRAGMENT));
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
        throw new Error(gl.getProgramInfoLog(program) || 'Shader link failed');
      }
      this.program = program;
      gl.useProgram(program);
      const buffer = gl.createBuffer();
      this.buffer = buffer;
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const position = gl.getAttribLocation(program, 'aPosition');
      gl.enableVertexAttribArray(position);
      gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
      this.uniforms = Object.fromEntries([
        'uResolution', 'uMediaSize', 'uTime', 'uIntensity', 'uMist', 'uRefraction',
        'uHasMedia', 'uPointer', 'uWipe', 'uDarkSpace', 'uMedia',
      ].map((name) => [name, gl.getUniformLocation(program, name)]));
      this.texture = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, this.texture);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
      gl.uniform1i(this.uniforms.uMedia, 0);
      this.compileOk = true;
      this.renderer = 'webgl2';
    } catch (error) {
      this.error = error.message;
      this.gl = null;
      this.initFallback();
      return;
    }
    this.bindObservers();
    this.bindPointer();
    this.setScene(this.scene);
    this.start();
  }

  bindObservers() {
    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(this.canvas);
    this.intersectionObserver = new IntersectionObserver(([entry]) => {
      this.visible = entry.isIntersecting;
      if (this.visible) this.start();
      else this.stopFrames();
    });
    this.intersectionObserver.observe(this.canvas);
    this.visibilityHandler = () => {
      if (document.hidden) this.stopFrames();
      else this.start();
    };
    document.addEventListener('visibilitychange', this.visibilityHandler);
    this.resize();
  }

  bindPointer() {
    this.pointerHandler = (event) => {
      const rect = this.canvas.getBoundingClientRect();
      this.pointer = [(event.clientX - rect.left) / rect.width, 1 - (event.clientY - rect.top) / rect.height];
      this.wipe = 1;
      if (!this.raf) this.draw(this.time);
    };
    this.canvas.addEventListener('pointermove', this.pointerHandler);
  }

  resize() {
    const rect = this.canvas.getBoundingClientRect();
    const scale = Math.min(window.devicePixelRatio || 1, 1.25);
    const width = Math.max(2, Math.round(rect.width * scale));
    const height = Math.max(2, Math.round(rect.height * scale));
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
      this.draw(this.time);
    }
  }

  setParams(params) {
    Object.assign(this.params, params);
    if (!this.raf) this.draw(this.time);
  }

  setDarkSpace(dark) {
    this.darkSpace = Boolean(dark);
    if (!this.raf) this.draw(this.time);
  }

  setReducedMotion(reduced) {
    this.reducedMotion = Boolean(reduced);
    if (this.reducedMotion) {
      this.stopFrames();
      this.draw(8);
    } else {
      this.start();
    }
  }

  setMotionEnabled(enabled) {
    this.motionEnabled = Boolean(enabled);
    if (this.motionEnabled) this.start();
    else {
      this.stopFrames();
      this.draw(this.time);
    }
  }

  setScene(scene) {
    this.scene = scene;
    this.releaseMedia();
    if (scene === 'night' || scene.startsWith('asset:')) {
      const image = new Image();
      image.onload = () => {
        this.media = image;
        this.mediaKind = 'image';
        this.uploadMedia();
        this.draw(this.time);
        this.onMediaChange(this.mediaKind);
      };
      image.onerror = () => {
        this.error = '窗景载入失败，已保留默认流体';
        this.scene = 'fluid';
        this.draw(this.time);
      };
      image.src = scene === 'night'
        ? new URL('../../assets/scene-night.png', import.meta.url).href
        : new URL(`../../assets/${scene.slice('asset:'.length)}`, import.meta.url).href;
    } else {
      this.mediaKind = 'fluid';
      if (this.gl) this.gl.uniform1f(this.uniforms.uHasMedia, 0);
      this.draw(this.time);
      this.onMediaChange(this.mediaKind);
    }
  }

  setFile(file) {
    const imageOk = /^image\/(png|jpeg|webp|gif)$/.test(file.type);
    const videoOk = /^video\/(mp4|webm)$/.test(file.type);
    if (!imageOk && !videoOk) throw new Error('请选择 PNG、JPG、WebP、MP4 或 WebM 文件');
    this.releaseMedia();
    this.mediaUrl = URL.createObjectURL(file);
    if (imageOk) {
      const image = new Image();
      image.onload = () => {
        this.media = image;
        this.mediaKind = 'image';
        this.scene = 'custom';
        this.uploadMedia();
        this.draw(this.time);
        this.onMediaChange(this.mediaKind);
      };
      image.onerror = () => { this.error = '这张图片无法读取，请换一张试试'; };
      image.src = this.mediaUrl;
    } else {
      const video = document.createElement('video');
      video.muted = true;
      video.loop = true;
      video.playsInline = true;
      video.preload = 'auto';
      video.onloadeddata = async () => {
        try { await video.play(); } catch { /* A still first frame remains available. */ }
        this.media = video;
        this.mediaKind = 'video';
        this.scene = 'custom';
        this.uploadMedia();
        this.draw(this.time);
        this.onMediaChange(this.mediaKind);
      };
      video.onerror = () => { this.error = '这段视频无法解码，请使用 H.264 MP4 或 WebM'; };
      video.src = this.mediaUrl;
    }
  }

  uploadMedia() {
    if (!this.gl || !this.media) return;
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, this.media);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.uniform2f(this.uniforms.uMediaSize, this.media.videoWidth || this.media.naturalWidth, this.media.videoHeight || this.media.naturalHeight);
    gl.uniform1f(this.uniforms.uHasMedia, 1);
  }

  releaseMedia() {
    if (this.media && this.media.tagName === 'VIDEO') this.media.pause();
    if (this.mediaUrl) URL.revokeObjectURL(this.mediaUrl);
    this.mediaUrl = null;
    this.media = null;
    if (this.gl) this.gl.uniform1f(this.uniforms.uHasMedia, 0);
  }

  start() {
    if (!this.gl || !this.active || !this.visible || document.hidden) return;
    if (this.reducedMotion || !this.motionEnabled) {
      this.draw(8);
      return;
    }
    if (!this.raf) this.raf = requestAnimationFrame((now) => this.tick(now));
  }

  stopFrames() {
    if (this.raf) cancelAnimationFrame(this.raf);
    this.raf = 0;
  }

  tick(now) {
    this.raf = 0;
    if (!this.active || !this.visible || document.hidden || this.reducedMotion || !this.motionEnabled) return;
    if (now - this.lastFrame >= 1000 / 30) {
      const delta = this.lastFrame ? Math.min((now - this.lastFrame) / 1000, 0.08) : 0;
      this.lastFrame = now;
      this.time += delta;
      this.wipe *= Math.pow(0.2, delta);
      if (this.mediaKind === 'video' && this.media?.readyState >= 2) this.uploadMedia();
      this.draw(this.time);
    }
    this.raf = requestAnimationFrame((next) => this.tick(next));
  }

  draw(time) {
    if (!this.gl || !this.program) return;
    const gl = this.gl;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.useProgram(this.program);
    gl.uniform2f(this.uniforms.uResolution, this.canvas.width, this.canvas.height);
    if (!this.media) gl.uniform2f(this.uniforms.uMediaSize, 16, 9);
    gl.uniform1f(this.uniforms.uTime, time);
    gl.uniform1f(this.uniforms.uIntensity, this.params.intensity);
    gl.uniform1f(this.uniforms.uMist, this.params.mist);
    gl.uniform1f(this.uniforms.uRefraction, this.params.refraction);
    gl.uniform1f(this.uniforms.uHasMedia, this.media ? 1 : 0);
    gl.uniform2f(this.uniforms.uPointer, this.pointer[0], this.pointer[1]);
    gl.uniform1f(this.uniforms.uWipe, this.wipe);
    gl.uniform1f(this.uniforms.uDarkSpace, this.darkSpace ? 1 : 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    this.frames += 1;
  }

  initFallback() {
    this.renderer = 'canvas2d';
    this.fallback = this.canvas.getContext('2d');
    this.fallbackDraw();
    this.resizeObserver = new ResizeObserver(() => this.fallbackDraw());
    this.resizeObserver.observe(this.canvas);
  }

  fallbackDraw() {
    if (!this.fallback) return;
    const rect = this.canvas.getBoundingClientRect();
    this.canvas.width = Math.max(2, Math.round(rect.width));
    this.canvas.height = Math.max(2, Math.round(rect.height));
    const ctx = this.fallback;
    const gradient = ctx.createLinearGradient(0, 0, this.canvas.width, this.canvas.height);
    gradient.addColorStop(0, '#18342e');
    gradient.addColorStop(0.58, '#53685a');
    gradient.addColorStop(1, '#ad8149');
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);
    for (let i = 0; i < 46; i += 1) {
      const x = ((i * 83) % 997) / 997 * this.canvas.width;
      const y = ((i * 137) % 991) / 991 * this.canvas.height;
      const r = 1.5 + (i % 4);
      ctx.fillStyle = 'rgba(235,240,226,.14)';
      ctx.beginPath();
      ctx.ellipse(x, y, r, r * 1.3, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = 'rgba(21,35,31,.16)';
      ctx.stroke();
    }
  }

  getDebug() {
    return {
      compileOk: this.compileOk,
      renderer: this.renderer,
      error: this.error,
      running: Boolean(this.raf),
      reducedMotion: this.reducedMotion,
      motionEnabled: this.motionEnabled,
      darkSpace: this.darkSpace,
      frames: this.frames,
      mediaKind: this.mediaKind,
      scene: this.scene,
      params: { ...this.params },
    };
  }

  destroy() {
    this.active = false;
    this.stopFrames();
    this.releaseMedia();
    this.resizeObserver?.disconnect();
    this.intersectionObserver?.disconnect();
    if (this.visibilityHandler) document.removeEventListener('visibilitychange', this.visibilityHandler);
    if (this.pointerHandler) this.canvas.removeEventListener('pointermove', this.pointerHandler);
    if (this.gl) {
      const gl = this.gl;
      if (this.texture) gl.deleteTexture(this.texture);
      if (this.buffer) gl.deleteBuffer(this.buffer);
      if (this.program) gl.deleteProgram(this.program);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      this.gl = null;
    }
  }
}
