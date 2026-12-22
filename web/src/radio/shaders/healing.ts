// 来源声明：本文件的 8 个治愈场景着色器均为本项目自研（written for this project），
// 未拷贝任何第三方着色器代码；噪声与色调辅助函数来自 ./common.ts。
import {
  GLSL_COMMON_HELPERS,
  GLSL_HEADER,
  GLSL_RADIO_UBO,
} from './common';

/**
 * Healing (治愈) full-screen scenes for the radio stage.
 *
 * Every scene here is one fragment program drawn straight over the mipmapped backdrop
 * texture, so a scene costs one full-screen pass and no extra GPU resource (the only
 * exception is `snowfall_hush`, which re-uses the rain pane's persistent wipe mask).
 *
 * Shared rules (see HEALING_PREAMBLE):
 *  - the scene is the hero: a real picture yields (dims + softens) instead of the effect
 *    thinning out, which is what made the stage look flat before;
 *  - the lyric card area is feathered out (`hzCard`) so scene light never fights the text;
 *  - nothing is integrated with dt and no phase is audio-scaled (a phase jump is a pop);
 *  - own light is dimmed by uBreathDim.y and WCAG-modulated, the backdrop is not dimmed twice;
 *  - the tail is grain -> optical glass card -> saturation cap -> clean tone map (floor).
 */

const HEALING_PREAMBLE = `
uniform sampler2D uBackdropTex;
in vec2 vUv;
out vec4 fragColor;

// 1.0 outside the lyric card, 0.0 under it (24 px feather): scene light never fights the text.
float hzCard(vec2 uv) {
  if (uTextRect.z <= 0.002 || uTextRect.w <= 0.002) return 1.0;
  vec2 feather = vec2(24.0) / max(uViewport.xy, vec2(320.0));
  vec2 rMin = uTextRect.xy - feather;
  vec2 rMax = uTextRect.xy + uTextRect.zw + feather;
  vec2 dMin = smoothstep(rMin - feather, rMin + feather * 0.5, uv);
  vec2 dMax = 1.0 - smoothstep(rMax - feather * 0.5, rMax + feather, uv);
  // dMin * dMax is 1 inside the card; the scene wants the outside.
  return 1.0 - clamp(dMin.x * dMin.y * dMax.x * dMax.y, 0.0, 1.0);
}

// Effect-forward stage: a real picture is softened, slightly desaturated and dimmed so the
// scene reads as the hero instead of the effect thinning into a veil.
vec3 hzBackdrop(vec2 uv, float lod) {
  float media = mediaStage();
  vec3 bg = textureLod(uBackdropTex, clamp(uv, vec2(0.002), vec2(0.998)), lod).rgb;
  float luma = dot(bg, vec3(0.2126, 0.7152, 0.0722));
  bg = mix(bg, vec3(luma), 0.22 * media);
  return bg * mix(1.0, 0.58, media);
}

vec3 hzFinish(vec3 col) {
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);
  return cleanToneMap(limitSaturation(col, 0.76));
}
`;

export function healingShader(body: string): string {
  return `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}
${HEALING_PREAMBLE}
${body}
`;
}

/* ------------------------------------------------------------------ aurora_veil */

export const AURORA_VEIL_FRAG_SHADER = healingShader(`
// One curtain: a wavy hem, a long upward tail and fine vertical ray striations.
vec2 hzAuroraBand(vec2 p, float t, float seed, float tailK) {
  float warp = fbm3(vec2(p.x * 0.9 + seed * 7.0, t * 0.045)) - 0.4375;
  float y0 = warp * 0.20;
  float rays = valueNoise(vec2(p.x * 18.0 + warp * 3.0, t * 0.10 + seed));
  rays = mix(0.35, 1.0, rays);
  float dy = p.y - y0;
  float tail = smoothstep(-0.03, 0.08, dy) * exp(-max(dy, 0.0) * tailK);
  float hem = exp(-abs(dy) * 14.0) * 0.30;
  return vec2((tail + hem) * rays, dy);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  float a = 0.0;
  float tint = 0.0;
  for (int i = 0; i < 4; i++) {
    if (lowSpec > 0.5 && i >= 2) break;
    float fi = float(i);
    float seed = 0.17 + fi * 0.61;
    float tailK = 1.7 - 0.5 * bass * reactivity - 0.15 * fi;
    // Curtains step down the pane: the nearest one hangs lowest.
    vec2 q = vec2(p.x * (1.0 - 0.10 * fi) + fi * 0.37, p.y - (0.26 - 0.06 * fi));
    vec2 band = hzAuroraBand(q, t, seed, tailK);
    float w = 1.0 - 0.18 * fi;
    a += band.x * w;
    tint += band.x * w * smoothstep(0.0, 0.30, band.y);
  }
  a *= mix(1.0, 0.90, media) * card;

  vec3 auroraCol = mix(vec3(0.14, 0.62, 0.50), vec3(0.44, 0.36, 0.74), clamp(tint / max(a, 1e-3), 0.0, 1.0));
  auroraCol = mix(auroraCol, uLampPrimary.rgb, 0.16 + 0.10 * mid * reactivity);

  vec3 light = auroraCol * a * (0.22 + 0.17 * intensity);
  light += auroraCol * exp(-pow((p.y + 0.38) / 0.18, 2.0)) * 0.040 * intensity * card;
  light *= clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);

/* ---------------------------------------------------------------- firefly_glade */

export const FIREFLY_GLADE_FRAG_SHADER = healingShader(`
float hzFireflyLayer(vec2 p, float t, float scale, float seed, float gate) {
  vec2 g = p * scale;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  if (h.x > gate) return 0.0;
  vec2 c = (h - 0.5) * 0.55;
  c += 0.16 * vec2(sin(t * (0.11 + 0.07 * h.y) + h.x * 6.2831),
                   cos(t * (0.09 + 0.06 * h.x) + h.y * 6.2831));
  float d = length(f - c);
  // A slow breath, never a blink; a third of the flies never go fully dark.
  float breathe = 0.5 + 0.5 * sin(t * (0.35 + 0.25 * h.y) + h.x * 40.0);
  breathe = max(smoothstep(0.05, 0.75, breathe), 0.35 * step(h.y, 0.45));
  float core = exp(-d * d * 420.0);
  float halo = exp(-d * d * 30.0) * 0.30;
  return (core + halo) * breathe;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 2.0, mist));

  float gate = 0.42 + 0.30 * voice * reactivity + 0.10 * intensity;
  float flies = hzFireflyLayer(p, t, 11.0, 3.7, gate);
  if (lowSpec < 0.5) flies += 0.6 * hzFireflyLayer(p, t, 18.0, 11.3, gate * 0.8);

  float meadow = smoothstep(0.02, -0.10, p.y + 0.34 + (fbm3(vec2(p.x * 3.0, 1.7)) - 0.4375) * 0.18);
  vec3 flyCol = mix(vec3(0.72, 0.86, 0.44), uLampCore.rgb, 0.35);

  vec3 light = flyCol * flies * (0.34 + 0.26 * intensity) * (1.0 + 0.45 * bass * reactivity);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 col = bg * (1.0 - meadow * 0.45 * (1.0 - media)) + light;
  fragColor = vec4(hzFinish(col), 1.0);
}
`);

/* ------------------------------------------------------------------ mist_shafts */

export const MIST_SHAFTS_FRAG_SHADER = healingShader(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  float lod = mix(1.2, 4.0, mist);
  if (media > 0.5) lod = min(lod, 2.2);
  vec3 bg = hzBackdrop(vUv, lod);

  // The sun sits off the top-left corner, so every visible ray angle stays inside (-PI/2, 0):
  // the atan seam never shows.
  vec2 sun = vec2(-0.62 * aspect, 0.58);
  vec2 d = p - sun;
  float ang = atan(d.y, d.x);
  float dist = length(d);
  float a1 = valueNoise(vec2(ang * 5.0 + t * 0.02, 1.7));
  float a2 = 0.5;
  if (lowSpec < 0.5) a2 = valueNoise(vec2(ang * 13.0 - t * 0.03, 7.3));
  float shafts = smoothstep(0.30, 0.70, a1 * 0.65 + a2 * 0.35);
  float ray = shafts * exp(-dist * 0.55) * smoothstep(0.0, 0.25, dist);

  float fog = 0.0;
  for (int i = 0; i < 3; i++) {
    if (lowSpec > 0.5 && i >= 1) break;
    float fi = float(i);
    fog += fbm3(p * vec2(0.9 + 0.5 * fi, 2.2) + vec2(t * (0.012 + 0.008 * fi), fi * 4.0)) * (0.5 - 0.12 * fi);
  }

  vec3 shaftCol = mix(uLampCore.rgb, vec3(1.0, 0.86, 0.66), 0.5);
  shaftCol = mix(shaftCol, uLampPrimary.rgb, 0.20 * voice * reactivity);

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float hand = exp(-dot(p - ptrP, p - ptrP) * 18.0) * step(0.5, uPointer.z);

  vec3 light = shaftCol * ray * (0.22 + 0.18 * intensity) * (1.0 + 0.25 * bass * reactivity);
  light += vec3(0.80, 0.86, 0.92) * fog * (0.045 + 0.055 * mist) * (1.0 + 0.30 * mid * reactivity);
  light *= 1.0 - 0.5 * hand;
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);

/* --------------------------------------------------------------- snowfall_hush */

/**
 * One flake tier of `snowfall_hush`.
 *
 * `cells` is the jittered grid density per pane height (fewer cells means bigger flakes), `fall`
 * the fall speed in pane heights per second and `radius` the flake radius range in cell units.
 * Tiers are ordered near to far: near flakes are large and fall fast, far flakes are small and
 * slow, so the pane reads as falling snow instead of a static star field.
 */
export interface SnowfallTier {
  readonly cells: number;
  readonly fall: number;
  readonly radius: readonly [number, number];
  readonly weight: number;
  readonly seed: number;
}

/**
 * Default density ceiling of `snowfall_hush`: the share of grid cells that carry a flake. The
 * stage never draws more than this, whatever the density tier or the ?fullDensity=1 override.
 */
export const SNOWFALL_DENSITY_CAP = 0.6;

export const SNOWFALL_TIERS: readonly SnowfallTier[] = [
  { cells: 12, fall: 0.085, radius: [0.05, 0.16], weight: 0.64, seed: 1.3 },
  { cells: 22, fall: 0.052, radius: [0.07, 0.14], weight: 0.40, seed: 5.1 },
  { cells: 40, fall: 0.030, radius: [0.08, 0.16], weight: 0.20, seed: 9.7 },
];

function snowfallTierCall(tier: SnowfallTier): string {
  return `${tier.weight.toFixed(2)} * hzSnowLayer(p, t, ${tier.cells.toFixed(1)}, ${tier.fall.toFixed(3)}, ${tier.seed.toFixed(1)}, vec2(${tier.radius[0].toFixed(3)}, ${tier.radius[1].toFixed(3)}))`;
}

export const SNOWFALL_HUSH_FRAG_SHADER = healingShader(`
uniform sampler2D uMaskTex; // R = wiped clarity, G = wet rim (shared with the rain pane)

const float HZ_SNOW_DENSITY_CAP = ${SNOWFALL_DENSITY_CAP.toFixed(2)};

float hzSnowLayer(vec2 p, float t, float cells, float fall, float seed, vec2 radius) {
  vec2 g = p * cells;
  g.y += t * fall * cells;
  g.x += sin(g.y * 0.6 + seed) * 0.35;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  // Only HZ_SNOW_DENSITY_CAP of the cells carry a flake (the default density ceiling).
  float keep = step(hash12(id + seed * 3.7), HZ_SNOW_DENSITY_CAP);
  vec2 c = (h - 0.5) * 0.4;
  float d = length(f - c);
  float size = mix(radius.x, radius.y, h.x);
  float flake = smoothstep(size, size * 0.2, d);
  // The halo stays inside the cell so a flake is never cut off at a cell edge.
  float halo = smoothstep(size * 1.6, size * 0.4, d) * 0.16;
  return (flake + halo) * keep * (0.75 + 0.25 * sin(t * 0.4 + h.y * 30.0));
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float rms = uAudioA.x;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec2 mask = texture(uMaskTex, vUv).rg;
  float frostBase = smoothstep(0.55, 1.15, length(p) * 1.25 + (fbm3(p * 3.0) - 0.4375) * 0.35 + 0.05 * rms * reactivity);
  float frost = frostBase * (1.0 - clamp(mask.r, 0.0, 1.0)) * mix(1.0, 0.55, media);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 2.2, mist) + frost * 3.4);
  bg = mix(bg, bg * 1.10 + 0.030, frost * frost);

  float flakes = ${snowfallTierCall(SNOWFALL_TIERS[0])} + ${snowfallTierCall(SNOWFALL_TIERS[1])};
  // The finest tier is the first thing a low-spec stage drops.
  if (lowSpec < 0.5) flakes += ${snowfallTierCall(SNOWFALL_TIERS[2])};
  flakes *= 1.0 + 0.15 * bass * reactivity;

  vec3 light = mix(vec3(0.82, 0.90, 1.0), uLampCore.rgb, 0.30) * flakes * (0.22 + 0.18 * intensity);
  light += vec3(0.78, 0.88, 1.0) * (frost * 0.070 + mask.g * 0.040);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);

/* -------------------------------------------------------------- ink_wash_hills */

export const INK_WASH_HILLS_FRAG_SHADER = healingShader(`
float hzInkLayer(vec2 p, float base, float amp, float freq, float soft, float seed, float t) {
  float h = base + amp * (fbm3(vec2(p.x * freq + seed, seed * 3.1 + t * 0.006)) - 0.4375) * 2.0;
  float d = h - p.y;
  float body = smoothstep(-0.004, soft, d);
  float rim = exp(-max(d, 0.0) * 90.0);
  float fade = exp(-max(d, 0.0) * 1.6);
  return body * (0.55 * fade + 0.45 * rim);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, media > 0.5 ? mix(0.0, 1.6, mist) : 5.0);

  float dark = 0.0;
  for (int i = 0; i < 5; i++) {
    if (lowSpec > 0.5 && i >= 3) break;
    float fi = float(i);
    float near = fi / 4.0;
    // The ridges live in the band under the lyric card: the upper pane stays empty (留白).
    float base = mix(-0.10, -0.40, near);
    float amp = mix(0.03, 0.08, near) * (1.0 + 0.06 * mid * reactivity);
    float freq = mix(3.2, 1.4, near);
    float soft = mix(0.090, 0.012, near);
    float a = hzInkLayer(p, base, amp, freq, soft, 1.7 + fi * 2.3, t) * mix(0.45, 0.95, near);
    // Darkest wash wins (far ridges are painted first, near ridges cover them).
    dark = max(dark, a);
  }

  float mistBand = exp(-pow((p.y - (-0.26 + 0.03 * sin(t * 0.05) + 0.03 * bass * reactivity)) / 0.10, 2.0))
                 * (0.55 + 0.45 * fbm3(p * vec2(1.5, 4.0) + vec2(t * 0.01, 0.0)));

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float bleed = exp(-dot(p - ptrP, p - ptrP) * 30.0) * 0.10 * step(0.5, uPointer.z);
  dark = clamp(dark + bleed, 0.0, 1.0);

  vec3 washTone = mix(vec3(0.55, 0.60, 0.66), uLampCore.rgb, 0.25);
  washTone = mix(washTone, uLampPrimary.rgb, 0.20 * voice * reactivity);

  // Pale washes on every stage; over a real picture the ridge also deepens the artwork so it
  // reads as ink on the picture instead of a second painting.
  // Ink on paper: the sky lifts a little, the ridges sink, and a pale wash sits on the ridge.
  float sky = 1.0 - dark;
  vec3 col = bg * (1.0 + 0.22 * sky * card) * (1.0 - 0.50 * dark * card);
  col += washTone * (dark * (1.10 + 0.60 * intensity) + mistBand * 0.060 * (1.0 - media)) * card;
  col *= clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col), 1.0);
}
`);

/* -------------------------------------------------------------------- tide_lull */

export const TIDE_LULL_FRAG_SHADER = healingShader(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.6, mist));

  float horizon = 0.02;
  float depth = 1.0 / max(horizon - p.y, 0.02);
  vec2 sea = vec2((p.x - 0.5) * depth * 0.35, depth * 1.2 - t * 0.02);
  float swell = lowSpec > 0.5 ? valueNoise(sea * vec2(0.6, 1.4) + vec2(0.0, t * 0.03))
                              : fbm3(sea * vec2(0.6, 1.4) + vec2(0.0, t * 0.03));

  float swash = 0.0;
  for (int i = 0; i < 3; i++) {
    if (lowSpec > 0.5 && i >= 2) break;
    float ph = fract(t * 0.07 + float(i) * 0.37);
    float front = mix(-0.44, -0.12, smoothstep(0.0, 1.0, ph))
                + 0.012 * sin(p.x * 9.0 + t * 0.30 + float(i) * 2.1);
    float amp = 0.35 + 0.65 * sin(ph * 3.14159);
    float line = exp(-pow((p.y - front) * 70.0, 2.0)) * amp;
    float foam = smoothstep(0.014, 0.0, abs(p.y - front)) * amp;
    swash += line * 0.7 + foam * 0.30;
  }

  float plane = smoothstep(horizon + 0.01, horizon - 0.03, p.y);
  vec3 col = bg * mix(vec3(1.0), vec3(0.50, 0.62, 0.78) * (0.60 + 0.40 * swell), plane);
  if (media < 0.5) {
    vec3 refl = textureLod(uBackdropTex, vec2(vUv.x, clamp(0.5 + (0.5 - vUv.y) * 0.8, 0.002, 0.998)), 2.0).rgb;
    col += refl * 0.22 * plane;
  }

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float ringT = fract(t * 0.25);
  float ring = exp(-pow((length(p - ptrP) - ringT * 0.35) * 30.0, 2.0)) * (1.0 - ringT) * step(0.5, uPointer.z);

  vec3 light = mix(uLampCore.rgb, vec3(0.85, 0.92, 1.0), 0.5) * (swash * (0.16 + 0.14 * intensity) + ring * 0.10);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`);

/* ------------------------------------------------------------- jellyfish_drift */

export const JELLYFISH_DRIFT_FRAG_SHADER = healingShader(`
float hzJelly(vec2 p, vec2 c, float r, float ph, float seed, float widen) {
  vec2 q = (p - c) / r;
  float pulse = 0.5 + 0.5 * sin(ph);
  q.x *= 1.0 + 0.18 * pulse * widen;
  float dome = length(q - vec2(0.0, 0.15)) - 0.75;
  float below = smoothstep(-0.25, 0.05, q.y);
  float bell = smoothstep(0.06, -0.02, dome) * below;
  float rim = exp(-abs(dome) * 22.0) * below;
  float ty = clamp(-q.y - 0.15, 0.0, 2.2);
  float sway = sin(ty * 3.0 - ph + seed) * 0.10 * ty;
  float strand = 0.0;
  for (int k = 0; k < 5; k++) {
    float kx = (float(k) - 2.0) * 0.16;
    float dx = abs(q.x - kx - sway);
    strand += exp(-dx * dx * 900.0 / (1.0 + ty * 3.0)) * exp(-ty * 1.2);
  }
  return bell * 0.30 + rim * 0.55 + strand * 0.35;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float treble = uAudioA.w;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, media > 0.5 ? 0.0 : 2.5);

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float j = 0.0;
  for (int i = 0; i < 5; i++) {
    if (lowSpec > 0.5 && i >= 3) break;
    float fi = float(i);
    vec2 h = hash22(vec2(fi * 7.13, 2.9));
    vec2 c = vec2((h.x - 0.5) * aspect * 0.90 + 0.03 * sin(t * 0.07 + fi),
                  fract(h.y + t * mix(0.012, 0.020, h.x)) * 1.2 - 0.60);
    vec2 toPtr = c - ptrP;
    c += normalize(toPtr + vec2(1e-4)) * 0.05 * exp(-dot(toPtr, toPtr) * 16.0);
    float r = mix(0.09, 0.22, h.y);
    // Cheap reject: a jelly only touches a small part of the pane.
    vec2 dc = p - c;
    if (dot(dc, dc) > r * r * 16.0) continue;
    j += hzJelly(p, c, r, t * (1.05 + 0.15 * h.x) + fi * 1.9, fi * 3.7, 1.0 + 0.10 * bass * reactivity);
  }

  vec3 water = mix(uFluidA.rgb * 0.6 + uStageBg.rgb * 0.4, bg, 0.5);
  vec3 col = bg + (water - bg) * 0.35 * (1.0 - media);

  // marine snow
  vec2 sg = p * 26.0 + vec2(0.0, t * 0.03);
  vec2 sid = floor(sg);
  vec2 sh = hash22(sid);
  float snow = smoothstep(0.10, 0.0, length(fract(sg) - 0.5 - (sh - 0.5) * 0.6)) * step(0.72, sh.x);

  vec3 light = mix(vec3(0.45, 0.78, 0.86), uLampCore.rgb, 0.30) * j * (0.18 + 0.16 * intensity);
  light += vec3(0.70, 0.84, 0.92) * snow * (0.050 + 0.040 * treble * reactivity) * (1.0 - media);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`);

/* ----------------------------------------------------------------- sakura_drift */

export const SAKURA_DRIFT_FRAG_SHADER = healingShader(`
float hzPetalLayer(vec2 p, float t, float scale, float fall, float seed) {
  vec2 g = p * scale;
  g.y += t * fall;
  g.x += t * fall * 0.35 + sin(g.y * 0.7 + seed) * 0.25;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  if (h.y > 0.55) return 0.0;
  vec2 c = (h - 0.5) * 0.5;
  float ang = t * (0.25 + 0.35 * h.x) + h.x * 6.2831;
  float flip = 0.35 + 0.65 * abs(sin(t * (0.30 + 0.25 * h.y) + h.x * 20.0));
  vec2 q = f - c;
  float ca = cos(ang);
  float sa = sin(ang);
  q = vec2(ca * q.x + sa * q.y, -sa * q.x + ca * q.y);
  q.x /= max(flip, 0.25);
  q.y -= 0.06;
  float body = smoothstep(0.18, 0.13, length(q * vec2(1.0, 0.72)));
  float notch = smoothstep(0.07, 0.02, length(q - vec2(0.0, -0.16)));
  return body * (1.0 - 0.85 * notch);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  float sway = 1.0 + 0.30 * mid * reactivity;
  float petals = 0.60 * hzPetalLayer(p, t, 14.0, 0.050 * sway, 1.9);
  petals += 0.50 * hzPetalLayer(p, t, 24.0, 0.036 * sway, 6.1);
  if (lowSpec < 0.5) petals += 0.35 * hzPetalLayer(p, t, 38.0, 0.026 * sway, 11.7);
  petals *= 0.60 + 0.40 * clamp(0.30 + 0.55 * voice * reactivity + 0.30 * intensity, 0.0, 1.0);

  vec3 petalCol = mix(vec3(1.0, 0.80, 0.84), uLampCore.rgb, 0.28);
  vec3 light = petalCol * petals * (0.20 + 0.16 * intensity) * mix(1.0, 0.85, media);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);
