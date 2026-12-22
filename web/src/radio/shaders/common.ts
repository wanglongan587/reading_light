// 来源声明：本文件（UBO 布局与着色器公共辅助函数）为本项目自研（written for this project），
// 未拷贝任何第三方着色器代码；全部 GLSL 字符串均由本项目自行编写。
export const UBO_FLOAT_COUNT = 80;
export const UBO_BYTE_LENGTH = UBO_FLOAT_COUNT * 4; // 320 bytes (20 * vec4)

export const UBO_BINDING_POINT = 0;

export const GLSL_HEADER = `#version 300 es
precision highp float;
precision highp int;
`;

export const GLSL_RADIO_UBO = `
layout(std140) uniform RadioUniforms {
  vec4 uViewport;     // width, height, aspect, renderScale
  vec4 uTiming;       // uTime, uTimeScale, uDt, uReducedMotion
  vec4 uParamsA;      // uIntensity, uMist, uRefraction, uReactivity
  vec4 uParamsB;      // uCameraMotion, uGlassOpacity, uScatter, uPlayingBit
  vec4 uAudioA;       // uRms, uBass, uMid, uTreble
  vec4 uAudioB;       // uOnset, uVoice, uPianoPulse, uCracklePulse
  vec4 uBreathDim;    // uBreathFactor, uDimFactor, uHasBackdrop, uBackdropAspect
  vec4 uLampPrimary;  // r, g, b, uFogHealSec
  vec4 uLampCore;     // r, g, b, uWcagLumaMod
  vec4 uStageBg;      // r, g, b, uBackdropMode (0=station, 1=fluid, 2=custom)
  vec4 uTextRect;     // x, y, w, h (bottom-left UV [0..1], vec4(0) in pure glow)
  vec4 uPointer;      // px, py, pDown, pSpeed (bottom-left UV [0..1])
  vec4 uFluidA;       // r, g, b, uSoftGl (1.0 on a software rasteriser: scenes take their cheap path)
  vec4 uFluidB;       // r, g, b, unused (glow tone of the dual-colour gradient fluid)
  vec4 uBands[6];     // b0..b23 packed into 6 vec4s
};

float getBand(int idx) {
  int vIdx = idx >> 2;
  int cIdx = idx & 3;
  vec4 v = uBands[clamp(vIdx, 0, 5)];
  if (cIdx == 0) return v.x;
  if (cIdx == 1) return v.y;
  if (cIdx == 2) return v.z;
  return v.w;
}

// 1.0 when a real picture / video is the backdrop (station artwork or a custom upload).
// On those stages the artwork is the hero: every scene thins out into a light veil instead
// of painting a second picture (or a haze) on top of it.
float mediaStage() {
  bool hasTex = uBreathDim.z > 0.5;
  bool mediaMode = uStageBg.w < 0.5 || abs(uStageBg.w - 2.0) < 0.5;
  return (hasTex && mediaMode) ? 1.0 : 0.0;
}

// 1.0 on a software rasteriser (SwiftShader / llvmpipe) or once the governor stepped the
// backing resolution down: scenes take their cheap path.
float lowSpecStage() {
  return max(step(uViewport.w, 0.74), step(0.5, uFluidA.w));
}
`;

export const FULLSCREEN_VERT_SHADER = `${GLSL_HEADER}
out vec2 vUv;

void main() {
  // Fullscreen triangle covering [-1, 1] with zero vertex buffer needed
  float x = float((gl_VertexID & 1) << 2) - 1.0;
  float y = float((gl_VertexID & 2) << 1) - 1.0;
  vUv = vec2(x * 0.5 + 0.5, y * 0.5 + 0.5);
  gl_Position = vec4(x, y, 0.0, 1.0);
}
`;

export const GLSL_COMMON_HELPERS = `
float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

vec2 hash22(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xx + p3.yz) * p3.zy);
}

float valueNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = hash12(i);
  float b = hash12(i + vec2(1.0, 0.0));
  float c = hash12(i + vec2(0.0, 1.0));
  float d = hash12(i + vec2(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm3(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
  for (int i = 0; i < 3; i++) {
    v += a * valueNoise(p);
    p = rot * p * 2.02 + vec2(17.1, 31.7);
    a *= 0.5;
  }
  return v;
}

// HSL saturation limiter (< 0.78) + soft-knee tone mapping c / (1.0 + 0.65 * c)
// Never produces pure #000000 black; anchors to warm walnut night floor.
vec3 limitSaturation(vec3 col, float maxSat) {
  vec3 clamped = clamp(col, 0.0, 1.0);
  float maxC = max(clamped.r, max(clamped.g, clamped.b));
  float minC = min(clamped.r, min(clamped.g, clamped.b));
  float diff = maxC - minC;
  float denom = max(1.0 - abs(maxC + minC - 1.0), 1e-4);
  float hslSat = (diff > 1e-4) ? (diff / denom) : 0.0;
  if (hslSat > maxSat) {
    float luma = dot(clamped, vec3(0.2126, 0.7152, 0.0722));
    col = mix(vec3(luma), clamped, maxSat / hslSat);
  }
  return max(col, vec3(0.0));
}

vec3 softKneeToneMap(vec3 col) {
  vec3 mapped = col / (1.0 + 0.65 * max(col, vec3(0.0)));
  mapped = limitSaturation(mapped, 0.76);
  // Warm walnut sanctuary floor (never #000000)
  vec3 minFloor = max(uStageBg.rgb * 0.45, vec3(0.028, 0.022, 0.020));
  return max(mapped, minFloor);
}

// Clean tone map for the pure stages: identity below the knee so blacks stay black and
// gradients keep their contrast, soft shoulder above, no saturation crush.
vec3 cleanToneMap(vec3 col) {
  vec3 x = max(col, vec3(0.0));
  vec3 over = max(x - 0.82, vec3(0.0));
  vec3 mapped = min(x, vec3(0.82)) + over / (1.0 + over * 2.4);
  vec3 minFloor = max(uStageBg.rgb * 0.40, vec3(0.020, 0.017, 0.016));
  return max(mapped, minFloor);
}

// WCAG 2.3.1 luminance modulation limiter:
// - global modulation clamped to +/- 12%
// - local (< 25% viewport) onset transient boost clamped to +20%
float wcagGlobalMod(float rawMod) {
  return 1.0 + clamp(rawMod, -0.12, 0.12);
}

float wcagLocalOnsetBoost(float onset, float localMask) {
  return 1.0 + clamp(onset, 0.0, 1.0) * clamp(localMask, 0.0, 1.0) * 0.20;
}

// Dual-tone light field: the same two tones as before, but as low, wide washes of light
// moving behind smoked glass instead of two opaque fills. The floor is the pure stage's
// near-black, the seam is a thin specular line, and nothing is grainy.
vec3 dualToneFluid(vec2 uv, float t) {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5);

  float ft = t * 0.030;
  vec2 warp = vec2(
    fbm3(p * 0.80 + vec2(ft, ft * 0.55) + vec2(1.7, 9.2)),
    fbm3(p * 0.80 + vec2(-ft * 0.6, ft * 0.8) + vec2(8.3, 2.8))
  ) - 0.4375;
  vec2 q = p + warp * 1.25;

  // Slow ribbons: a warped sine keeps the two tones in balance
  float n = fbm3(q * 0.95 + vec2(ft * 0.5, -ft * 0.4) + 4.1);
  float ribbons = sin(q.x * 1.45 + q.y * 0.95 + (n - 0.4375) * 9.0 + ft * 0.6);
  float m = smoothstep(-0.90, 0.90, ribbons);
  float seam = exp(-pow(ribbons / 0.085, 2.0));

  vec3 base = mix(vec3(0.010, 0.012, 0.018), uStageBg.rgb * 0.55, 0.45);
  vec3 deep = base + uFluidA.rgb * 0.40;
  vec3 glow = base + uFluidB.rgb * 0.27;
  vec3 col = mix(deep, glow, m);

  // Each tone breathes a little so the field reads as liquid light, not as two flat fills
  float inner = fbm3(q * 2.1 + vec2(-ft * 0.9, ft * 0.6) + 11.3) - 0.4375;
  col *= 1.0 + inner * 0.34;
  col += mix(uFluidB.rgb, vec3(1.0), 0.55) * seam * 0.030;

  float vig = smoothstep(1.50, 0.30, length(p));
  col *= mix(0.82, 1.0, vig);
  return col;
}

// Pure glass stage: a near-black pane with one soft lamp glow behind it, a slow diagonal
// specular sweep (the glass reflection) and sub-pixel grain. Nothing else competes.
vec3 pureGlassStage(vec2 uv, float t) {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5);

  vec3 base = mix(vec3(0.010, 0.012, 0.018), uStageBg.rgb * 0.55, 0.45);

  // Lamp glow behind the pane: wide and low-contrast
  vec2 glowPos = vec2(-0.26 * aspect, 0.20);
  float glow = exp(-dot(p - glowPos, p - glowPos) * 1.35);
  vec3 col = base + uLampPrimary.rgb * glow * 0.085 + uLampCore.rgb * glow * glow * 0.022;

  // Glass reflection: a broad diagonal sheen that drifts very slowly, plus a thin second line
  float diag = p.x * 0.62 + p.y * 0.78;
  float sweep = exp(-pow((diag - sin(t * 0.045) * 0.30) / 0.46, 2.0));
  float line = exp(-pow((diag - 0.34 - sin(t * 0.045) * 0.30) / 0.035, 2.0));
  col += vec3(0.88, 0.94, 1.0) * (sweep * 0.014 + line * 0.010);

  // Pane edge light: a faint rim where the glass meets the frame
  float edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
  col += vec3(0.80, 0.88, 1.0) * smoothstep(0.045, 0.0, edge) * 0.016;

  float vig = smoothstep(1.50, 0.30, length(p));
  col *= mix(0.86, 1.0, vig);
  return col;
}

// Aspect-cover UV mapping for backdrop image texture
vec2 coverUv(vec2 uv, float texAspect, float viewAspect) {
  float ta = max(texAspect, 0.1);
  float va = max(viewAspect, 0.1);
  vec2 scale = vec2(1.0);
  if (va > ta) {
    scale.y = ta / va;
  } else {
    scale.x = va / ta;
  }
  return (uv - 0.5) * scale + 0.5;
}

// Signed distance to rounded rectangle centered at c with half-size hs and corner radius r
float sdRoundBox(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

// In-shader optical frosted glass card behind central lyric/poetry stage (uTextRect)
vec3 applyOpticalGlassCard(vec3 sceneCol, sampler2D backdropTex, vec2 uv) {
  if (uTextRect.z <= 0.002 || uTextRect.w <= 0.002) {
    return sceneCol;
  }
  float aspect = max(uViewport.z, 0.5);
  vec2 rectCenter = uTextRect.xy + uTextRect.zw * 0.5;
  vec2 halfSize = uTextRect.zw * 0.5;

  // Compute SDF in aspect-corrected space for uniform corner radius & 1px rim
  vec2 p = (uv - rectCenter) * vec2(aspect, 1.0);
  vec2 b = halfSize * vec2(aspect, 1.0);
  float radius = min(min(b.x, b.y) * 0.25, 0.024);
  float d = sdRoundBox(p, b, radius);

  float pxSize = 1.0 / max(uViewport.y, 360.0);
  float inside = 1.0 - smoothstep(-pxSize * 1.5, pxSize * 1.5, d);
  if (inside <= 0.001) {
    // Subtle outer ambient drop shadow around card for depth separation
    float shadow = exp(-max(d, 0.0) * 32.0) * 0.22 * uParamsB.y;
    return sceneCol * (1.0 - shadow);
  }

  // Micro-refraction near rounded card bevel, with a touch of chromatic dispersion
  vec2 gradDir = normalize(p / max(b, vec2(1e-4)) + vec2(1e-5));
  float bevel = smoothstep(-0.022, 0.0, d);
  float refrAmt = bevel * 0.012 * uParamsA.z;
  vec2 refrUv = clamp(uv - gradDir * refrAmt, vec2(0.002), vec2(0.998));
  vec2 dispUv = clamp(uv - gradDir * refrAmt * 1.9, vec2(0.002), vec2(0.998));

  // High-LOD optical backdrop sample (lod = 4.2) + scene blend
  vec3 blurredBackdrop = textureLod(backdropTex, refrUv, 4.2).rgb;
  blurredBackdrop.r = mix(blurredBackdrop.r, textureLod(backdropTex, dispUv, 4.2).r, 0.55);
  blurredBackdrop.b = mix(blurredBackdrop.b, textureLod(backdropTex, dispUv, 4.2).b, 0.35);
  // Over a real picture the pane keeps a hint of the artwork but desaturated, so the card
  // reads as smoked glass instead of a colour smear behind the text.
  float media = mediaStage();
  float bdLuma = dot(blurredBackdrop, vec3(0.2126, 0.7152, 0.0722));
  blurredBackdrop = mix(blurredBackdrop, vec3(bdLuma) * vec3(1.02, 0.98, 0.94), 0.62 * media);
  vec3 frosted = mix(sceneCol, blurredBackdrop, mix(0.58, 0.40, media));

  // Warm-tinted glass substrate: light enough to stay glassy, dark enough for crisp type
  float glassAlpha = clamp(0.14 + uParamsB.y * 0.34, 0.12, 0.60);
  glassAlpha = mix(glassAlpha, clamp(0.44 + uParamsB.y * 0.26, 0.44, 0.72), media);
  vec3 walnutTint = mix(vec3(0.086, 0.067, 0.055), uStageBg.rgb, 0.35);
  vec3 cardFill = mix(frosted * 0.80, walnutTint, glassAlpha);
  cardFill *= mix(1.0, 0.90, media);

  // Interior lamp specular sheen near the top-left rim of the glass bevel
  float rimBand = 1.0 - smoothstep(0.0, pxSize * 2.2, abs(d));
  float topWarm = smoothstep(-0.5, 0.7, (uv.y - rectCenter.y) / max(halfSize.y, 0.05) - (uv.x - rectCenter.x) / max(halfSize.x, 0.05) * 0.35);
  vec3 rimColor = mix(uLampPrimary.rgb, uLampCore.rgb, 0.45);
  cardFill += rimColor * rimBand * (0.16 + 0.30 * topWarm);

  // Soft inner highlight along the top edge, like a lit glass slab
  float topEdge = smoothstep(-0.030, 0.0, d) * smoothstep(0.35, 1.0, (uv.y - rectCenter.y) / max(halfSize.y, 0.05));
  cardFill += vec3(0.92, 0.96, 1.0) * topEdge * 0.035;

  return mix(sceneCol, cardFill, inside);
}
`;

/**
 * Pass 1: Renders either the aspect-covered backdrop image OR the Monet fluid
 * backdrop into uBackdropFBO, which then gets `gl.generateMipmap(gl.TEXTURE_2D)`.
 */
export const BACKDROP_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uImageTex;
in vec2 vUv;
out vec4 fragColor;

void main() {
  float t = uTiming.x;
  float hasTex = uBreathDim.z;
  float texAspect = uBreathDim.w;
  float mode = uStageBg.w; // 0=station, 1=fluid, 2=custom, 3=pure glass
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);
  float wcagMod = wcagGlobalMod(uLampCore.w);

  vec3 col;
  float satLimit = 0.76;

  if (hasTex > 0.5 && mode != 1.0 && mode != 3.0) {
    // Subtle breathing camera drift scaled by uCameraMotion & (1 - uReducedMotion)
    float motion = uParamsB.x * (1.0 - uTiming.w);
    vec2 drift = vec2(sin(t * 0.13), cos(t * 0.11)) * 0.012 * motion;
    float zoom = 1.0 - 0.015 * motion * (0.5 + 0.5 * sin(t * 0.09));
    vec2 cuv = coverUv((vUv - 0.5) * zoom + 0.5 + drift, texAspect, uViewport.z);
    cuv = clamp(cuv, vec2(0.002), vec2(0.998));

    // Uploaded / station media is shown as authored: no colour cast, no dimming veil
    col = texture(uImageTex, cuv).rgb * 0.96;
    satLimit = 0.88;
  } else if (mode == 3.0) {
    col = pureGlassStage(vUv, t);
  } else {
    col = dualToneFluid(vUv, t);
  }

  // Sleep-timer dim & WCAG-safe gentle luminance modulation
  col *= dimFactor * wcagMod;
  col = limitSaturation(col, satLimit);
  fragColor = vec4(max(col, vec3(0.025, 0.020, 0.018)), 1.0);
}
`;
