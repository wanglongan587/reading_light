// 来源声明：本文件的余烬着色器与种子数据生成均为本项目自研（written for this project），
// 未拷贝任何第三方着色器代码；种子用到的 R2 低差异序列与 Mulberry32 是公开算法，本文件为自行实现。
import {
  GLSL_COMMON_HELPERS,
  GLSL_HEADER,
  GLSL_RADIO_UBO,
} from './common';

export const HEARTH_SEED_TEX_WIDTH = 64;
export const HEARTH_SEED_TEX_HEIGHT = 50;
export const HEARTH_DEFAULT_COUNT = HEARTH_SEED_TEX_WIDTH * HEARTH_SEED_TEX_HEIGHT; // 3,200

/**
 * Generates deterministic seed data for 3,200 multi-depth rising embers using
 * an R2 low-discrepancy sequence + Mulberry32 PRNG:
 * R = home U [0..1]
 * G = vertical phase [0..1]
 * B = depth Z [0..1] (0 = near foreground bokeh ember, 1 = deep background cinder)
 * A = random seed [0..1]
 */
export function createHearthSeedData(
  width = HEARTH_SEED_TEX_WIDTH,
  height = HEARTH_SEED_TEX_HEIGHT
): Float32Array {
  const count = width * height;
  const data = new Float32Array(count * 4);
  let state = 0x9e3779b9;
  const nextRand = () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };

  const a1 = 0.7548776662466927;
  const a2 = 0.5698402909980532;

  for (let i = 0; i < count; i++) {
    const idx = i * 4;
    const rawU = (0.5 + i * a1 + (nextRand() - 0.5) * 0.06) % 1.0;
    const uNorm = rawU < 0 ? rawU + 1.0 : rawU;
    // Concentrate slightly toward center hearth plume while keeping full-window drift
    const centered = 0.5 + (uNorm - 0.5) * (0.68 + 0.32 * nextRand());
    const v = (0.5 + i * a2 + (nextRand() - 0.5) * 0.05) % 1.0;
    data[idx] = Math.max(0.02, Math.min(0.98, centered));
    data[idx + 1] = v < 0 ? v + 1.0 : v;
    data[idx + 2] = Math.pow(nextRand(), 0.72);
    data[idx + 3] = nextRand();
  }
  return data;
}

/**
 * Pass 2: 3,200 instanced quad (6 vertices/quad, NO gl.POINTS) rising embers.
 * Driven by native uCracklePulse (with mid-low uOnset fallback) for upward thermal
 * drafts, convective swirl, and uTextRect + 24px depth retreat.
 */
export const HEARTH_EMBER_VERT_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}

uniform sampler2D uParticleSeedTex;
uniform int uSeedTexWidth;

out vec2 vQuadUv;
out vec4 vColor;
out float vSoftness;

void main() {
  int inst = gl_InstanceID;
  int texW = max(uSeedTexWidth, 1);
  ivec2 texCoord = ivec2(inst % texW, inst / texW);
  vec4 seedData = texelFetch(uParticleSeedTex, texCoord, 0);

  float homeX = seedData.x;
  float phaseY = seedData.y;
  float depth = seedData.z; // 0 = near bokeh ember, 1 = far spark
  float rnd = seedData.w;

  vec2 corner;
  int vid = gl_VertexID % 6;
  if (vid == 0) corner = vec2(-1.0, -1.0);
  else if (vid == 1) corner = vec2(1.0, -1.0);
  else if (vid == 2) corner = vec2(1.0, 1.0);
  else if (vid == 3) corner = vec2(-1.0, -1.0);
  else if (vid == 4) corner = vec2(1.0, 1.0);
  else corner = vec2(-1.0, 1.0);
  vQuadUv = corner;

  // Effect-forward: the ember plume is the hero. Over a real picture the stage dims (see the
  // composite) instead of the plume thinning into a few sparks.
  float media = mediaStage();
  if (media > 0.5 && fract(rnd * 71.3 + homeX * 13.7) > 0.78) {
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    vColor = vec4(0.0);
    vSoftness = 0.20;
    return;
  }

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float camMotion = clamp(uParamsB.x, 0.0, 1.0) * (1.0 - uTiming.w);
  float scatter = clamp(uParamsB.z, 0.0, 1.0);

  float bass = uAudioA.y;
  float onset = uAudioB.x;
  float crackle = uAudioB.w;
  float thermalDrive = clamp(crackle * 1.2 + onset * 0.65 + bass * 0.25, 0.0, 1.5) * reactivity;

  // Upward convective rise: faster near center plume & during crackle bursts
  float centerWeight = exp(-pow((homeX - 0.5) * 2.1, 2.0));
  float riseSpeed = (0.042 + 0.055 * intensity + 0.035 * (1.0 - depth)) * (0.75 + 0.5 * centerWeight);
  float y = fract(phaseY + t * riseSpeed + thermalDrive * 0.035 * (0.4 + rnd));

  // Convective thermal curl swirl widening gently as embers rise
  float swirlFreq = 1.6 + rnd * 1.9;
  float swirlPhase = t * (0.55 + 0.35 * intensity) + rnd * 6.28318 + phaseY * 4.3;
  float swirlAmp = (0.018 + 0.045 * y) * (0.65 + 0.55 * intensity + 0.30 * thermalDrive);
  float swayX = sin(y * (3.6 + swirlFreq) + swirlPhase) * swirlAmp
              + cos(y * (7.2 + swirlFreq * 1.4) - swirlPhase * 0.7) * swirlAmp * 0.38;

  // Subtle camera parallax & station-change scatter
  vec2 parallax = vec2(sin(t * 0.17), cos(t * 0.13)) * camMotion * 0.028 * (1.1 - depth * 0.75);
  float x = homeX + swayX + parallax.x + (rnd - 0.5) * scatter * 0.35;
  x = fract(x + 1.0);
  float yPos = fract(y + parallax.y * 0.4 + 1.0);
  vec2 uv = vec2(x, yPos);

  // uTextRect + 24px feather depth retreat
  float textRetreat = 0.0;
  if (uTextRect.z > 0.002 && uTextRect.w > 0.002) {
    vec2 feather = vec2(24.0) / max(uViewport.xy, vec2(320.0));
    vec2 rMin = uTextRect.xy - feather;
    vec2 rMax = uTextRect.xy + uTextRect.zw + feather;
    vec2 dMin = smoothstep(rMin - feather, rMin + feather * 0.5, uv);
    vec2 dMax = 1.0 - smoothstep(rMax - feather * 0.5, rMax + feather, uv);
    textRetreat = clamp(dMin.x * dMin.y * dMax.x * dMax.y, 0.0, 1.0);
  }

  // Fine sparks only: no translucent bokeh discs (they read as dirt on a pure stage)
  float baseRadius = mix(0.0016, 0.0050, pow(1.0 - depth, 1.6)) * (0.85 + 0.35 * intensity);
  baseRadius *= (1.0 + thermalDrive * 0.25 * step(0.45, rnd));
  baseRadius *= mix(1.0, 0.56, textRetreat);

  vSoftness = 0.20;

  // Life envelope: embers ignite gently near the hearth bottom and cool/fade toward top
  float topFade = mix(0.58, 0.48, media);
  float topEnd = mix(0.98, 0.88, media);
  float lifeFade = smoothstep(0.0, 0.12, yPos) * (1.0 - smoothstep(topFade, topEnd, yPos));
  float shimmer = 0.72 + 0.28 * sin(t * 2.1 + rnd * 43.0);
  float crackleSpark = clamp(crackle * 1.2 + onset * 0.5, 0.0, 1.0) * reactivity * step(0.58, rnd);

  // Calibrated low-saturation warm hearth colors (anchor to uLampPrimary / uLampCore, sat < 0.78)
  vec3 hotCore = mix(uLampCore.rgb, vec3(0.95, 0.68, 0.38), 0.45);
  vec3 warmEmber = mix(uLampPrimary.rgb, vec3(0.84, 0.42, 0.24), 0.54);
  vec3 coolAsh = mix(uLampPrimary.rgb * 0.65, vec3(0.55, 0.26, 0.18), 0.5);
  vec3 col = mix(hotCore, warmEmber, smoothstep(0.08, 0.52, yPos + depth * 0.2));
  col = mix(col, coolAsh, smoothstep(0.55, 0.92, yPos));
  col = mix(col, hotCore, crackleSpark * 0.45);

  float alpha = mix(0.34, 0.86, 1.0 - depth) * shimmer;
  alpha *= lifeFade;
  alpha *= mix(0.50, 1.05, intensity);
  alpha *= mix(1.0, 0.22, textRetreat);
  alpha *= (1.0 - scatter * 0.45);
  alpha *= mix(1.0, 0.92, media);
  alpha *= clamp(uBreathDim.y, 0.08, 1.0);
  alpha = clamp(alpha + crackleSpark * 0.20 * lifeFade, 0.0, 1.0);

  vColor = vec4(col * alpha, 0.0);

  float aspect = max(uViewport.z, 0.5);
  vec2 ndcCenter = uv * 2.0 - 1.0;
  // Slightly elongate rising sparks vertically for a motion-blur ember feel
  float stretchY = 1.0 + 0.35 * (1.0 - depth);
  vec2 quadScale = vec2(baseRadius / aspect, baseRadius * stretchY);
  gl_Position = vec4(ndcCenter + corner * quadScale, 0.0, 1.0);
}
`;

export const HEARTH_EMBER_FRAG_SHADER = `${GLSL_HEADER}
in vec2 vQuadUv;
in vec4 vColor;
in float vSoftness;
out vec4 fragColor;

void main() {
  float r2 = dot(vQuadUv, vQuadUv);
  if (r2 > 1.0) discard;

  float r = sqrt(r2);
  float bokehDisc = (1.0 - smoothstep(vSoftness, 1.0, r))
                  * (1.0 + 0.22 * smoothstep(0.45, 0.85, r) * (1.0 - smoothstep(0.85, 1.0, r)));
  float emberCore = exp(-r2 * 3.4) * (1.0 - smoothstep(0.72, 1.0, r));

  fragColor = vec4(vColor.rgb * emberCore, 0.0);
}
`;

/**
 * Pass 3: Hearth Ember Composite (hearth_ember).
 * - Convective rising-air UV heat distortion refracting the exterior warm backdrop (textureLod)
 * - "Same Window, Same Lamp" warm hearth bed glow + interior lamp reflection
 * - Native uCracklePulse & fallback uOnset localized hearth flicker (WCAG 2.3.1 compliant)
 * - Half-res premultiplied ember FBO + applyOpticalGlassCard + softKneeToneMap
 */
export const HEARTH_COMPOSITE_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uBackdropTex;
uniform sampler2D uParticleTex;

in vec2 vUv;
out vec4 fragColor;

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((vUv.x - 0.5) * aspect, vUv.y - 0.5);

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);

  float onset = uAudioB.x;
  float crackle = uAudioB.w;
  float pulse = clamp(crackle * 1.15 + onset * 0.65, 0.0, 1.2) * reactivity;
  float media = mediaStage();

  // Convective rising-air UV heat distortion (stronger above the lower hearth plume)
  float heatZone = smoothstep(0.95, 0.08, vUv.y) * (0.45 + 0.55 * exp(-pow((vUv.x - 0.5) * 1.5, 2.0)));
  vec2 heatCoord = vec2(vUv.x * aspect * 3.4, vUv.y * 4.2 - t * 0.55);
  float h1 = fbm3(heatCoord);
  float h2 = fbm3(heatCoord * 1.7 + vec2(3.1, -t * 0.42));
  vec2 heatGrad = vec2(h1 - 0.5, (h2 - 0.5) * 0.7);
  // Effect-forward: the shimmer belongs to the hearth, so it stays readable over a picture too.
  float shimmerAmp = (0.004 + 0.016 * refraction) * heatZone * (0.75 + 0.45 * pulse) * mix(1.0, 0.75, media);
  vec2 heatUv = clamp(vUv + heatGrad * shimmerAmp, vec2(0.002), vec2(0.998));

  // Refracted exterior backdrop via WebGL2 native mipmaps (shown as authored, no tint veil)
  float bgLod = mix(0.0, 2.2, mist);
  vec3 bg = textureLod(uBackdropTex, heatUv, bgLod).rgb;
  // The artwork yields to the hearth: a calmer, darker exterior lets the embers read.
  bg *= mix(1.0, 0.66, media);
  vec3 hearthWash = mix(uLampPrimary.rgb, vec3(0.84, 0.46, 0.25), 0.42);

  // "Same Window, Same Lamp" — lower hearth ember glow + interior desk lamp rim
  vec2 hearthPos = vec2(0.0, -0.56);
  float hearthDist2 = dot((p - hearthPos) * vec2(0.75, 1.15), (p - hearthPos) * vec2(0.75, 1.15));
  // Confined to the lower quarter so the pane above stays pure
  float hearthGlow = exp(-hearthDist2 * (5.2 - 0.9 * intensity));

  // Localized (<25% viewport) crackle/onset hearth flicker strictly clamped by WCAG 2.3.1 (<= +20%)
  float localHearthSpot = exp(-dot(p - vec2(0.0, -0.40), p - vec2(0.0, -0.40)) * 10.5);
  float localBoost = wcagLocalOnsetBoost(pulse, localHearthSpot);

  float breathHearth = 0.88 + 0.12 * breath;
  vec3 hearthCore = mix(uLampCore.rgb, vec3(0.96, 0.68, 0.38), 0.42);
  // The hearth wash stays lighter on a real picture (a full brown haze would look dirty),
  // but it is no longer switched off: the hearth must still read as a hearth.
  float wash = 1.0 - 0.35 * media;
  bg += hearthWash * hearthGlow * (0.22 + 0.14 * intensity) * breathHearth * localBoost * wash;
  bg += hearthCore * hearthGlow * hearthGlow * 0.12 * localBoost * wash;

  // Interactive pointer warm thermal stir (local, small)
  if (uPointer.z > 0.5 || uPointer.w > 0.02) {
    vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
    float ptrGlow = exp(-dot(p - ptrP, p - ptrP) * 26.0);
    bg += hearthCore * ptrGlow * 0.10 * clamp(uPointer.z + uPointer.w, 0.0, 1.0);
  }

  // Additive fine embers over the clean stage
  vec4 embers = texture(uParticleTex, vUv);
  vec3 col = (bg + embers.rgb * 1.5) * dimFactor;
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  // Central optical frosted glass lyric card (uTextRect)
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;
