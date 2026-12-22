// 思路参考：docs/research/round3/R07-webgl-ambient-shaders.md §6 提案 1/2/4（叶影窗光 / 茶烟 / 烛影屏风）；
// 实现为本项目自研（written for this project），未复用任何第三方着色器代码
// （噪声只用 ./common.ts 里的 valueNoise / fbm3）。
//
// Three more single-pass healing scenes, all "a small light in a room":
//  - leaf_shadows  — afternoon foliage shadows drifting over a sunlit patch of paper;
//  - tea_steam     — three wisps of steam rising from a cup and spreading out;
//  - candle_screen — one candle behind a slatted screen, light leaking through the gaps.
//
// Shared rules (same as shaders/healing.ts): one full-screen fragment program over the mipmapped
// backdrop, no extra texture / framebuffer / UBO field; the lyric card area is feathered out
// (`hzCard`); nothing integrates dt and no phase is audio-scaled; own light is dimmed by
// uBreathDim.y and WCAG-modulated while the backdrop is left alone; the tail is hzFinish().
import { healingShader } from './healing';

/* ---------------------------------------------------------------- leaf_shadows */

export const LEAF_SHADOWS_FRAG_SHADER = healingShader(`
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
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.6, mist));

  // Window light: a slanted patch of sun with two mullion bars, thrown from the upper left.
  vec2 w = vec2(p.x * 0.94 - p.y * 0.34, p.x * 0.34 + p.y * 0.94) - vec2(0.08, 0.02);
  float sunPatch = smoothstep(0.60, 0.42, abs(w.x)) * smoothstep(0.48, 0.32, abs(w.y));
  float bar = smoothstep(0.024, 0.009, abs(w.x + 0.03)) + smoothstep(0.021, 0.008, abs(w.y - 0.04));
  sunPatch *= 1.0 - 0.55 * clamp(bar, 0.0, 1.0);

  // Foliage: two thresholded noise layers (leaf-sized) under a slow canopy mask, so the leaves
  // cluster into branches with gaps of sun between them. The domain drifts very slowly.
  // A thresholded value noise spans about two cells, so 30 cells per pane height is what makes
  // the first layer read as leaves instead of clouds.
  float sway = t * 0.04;
  vec2 q1 = p * vec2(30.0, 24.0) + vec2(sway, sway * 0.35);
  vec2 q2 = p * vec2(16.0, 12.0) + vec2(-sway * 0.8, sway * 0.5) + 3.7;
  float n1 = lowSpec > 0.5 ? valueNoise(q1) : fbm3(q1 * 0.5);
  float n2 = valueNoise(q2 + vec2(0.0, sway * 1.4));
  float drift = 0.02 * sin(t * 0.05);
  float leaf1 = smoothstep(0.46 + drift, 0.60 + drift, n1);
  float leaf2 = smoothstep(0.50 - drift, 0.64 - drift, n2);
  float canopy = smoothstep(0.34, 0.66, valueNoise(p * vec2(2.6, 2.0) + vec2(sway * 0.5, 1.3)));
  float shade = clamp(leaf1 * 0.70 + leaf2 * 0.50, 0.0, 1.0) * mix(0.40, 1.0, canopy);
  // Leaves live on the sunlit patch and a little beyond it; the far pane stays quiet.
  shade *= mix(0.35, 1.0, sunPatch);

  vec3 sunCol = mix(vec3(1.0, 0.86, 0.62), uLampCore.rgb, 0.35);
  sunCol = mix(sunCol, uLampPrimary.rgb, 0.18 * mid * reactivity);

  // The paper darkens where the leaves block the sun; the sunlit patch is the scene's own light.
  vec3 col = bg * (1.0 - 0.32 * shade * card * own * mix(1.0, 0.55, media));
  vec3 light = sunCol * sunPatch * (1.0 - 0.82 * shade) * (0.15 + 0.19 * intensity)
             * (1.0 + 0.10 * bass * reactivity) * mix(1.0, 0.55, media);
  light *= card * own;

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`);

/* ------------------------------------------------------------------- tea_steam */

/**
 * One strand of steam: a Gaussian ribbon whose centre line is displaced by low-frequency noise
 * that grows with height, fading out as it rises. `lean` is the sideways drift per pane height.
 */
export const TEA_STEAM_FRAG_SHADER = healingShader(`
float hzSteamStrand(vec2 p, vec2 src, float t, float seed, float lean, float lowSpec) {
  float dy = p.y - src.y;
  if (dy < -0.03 || dy > 1.10) return 0.0;
  float rise = max(dy, 0.0);
  float wob = valueNoise(vec2(rise * 4.4 - t * 0.11 + seed, seed * 1.7)) - 0.5;
  float wob2 = lowSpec > 0.5 ? 0.0 : (valueNoise(vec2(rise * 8.0 - t * 0.17 + seed * 2.3, 4.1)) - 0.5) * 0.5;
  float cx = src.x + lean * rise + (wob + wob2) * (0.04 + 0.34 * rise);
  float width = 0.018 + 0.115 * rise;
  float dx = (p.x - cx) / width;
  float body = exp(-dx * dx);
  float fade = smoothstep(-0.03, 0.05, dy) * exp(-rise * 1.7);
  return body * fade;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float voice = uAudioB.y;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  // The cup sits low and to the left of the lyric card; three strands rise, spread and thin out.
  vec2 src = vec2(-0.34 * aspect, -0.26);
  float steam = hzSteamStrand(p, src, t, 1.3, 0.10, lowSpec);
  steam += 0.80 * hzSteamStrand(p, src + vec2(0.035, 0.0), t, 4.7, -0.06, lowSpec);
  if (lowSpec < 0.5) steam += 0.60 * hzSteamStrand(p, src + vec2(-0.03, 0.01), t, 8.9, 0.02, lowSpec);
  steam = clamp(steam, 0.0, 1.2) * (0.78 + 0.32 * breath);

  // Cup mouth: a small warm rim of light where the tea still gives off heat.
  vec2 d = p - src;
  d.y *= 3.4;
  float cup = exp(-dot(d, d) * 60.0);

  vec3 steamCol = mix(vec3(0.86, 0.90, 0.94), uLampCore.rgb, 0.30);
  steamCol = mix(steamCol, uLampPrimary.rgb, 0.16 * voice * reactivity);

  vec3 light = steamCol * steam * (0.24 + 0.22 * intensity) * mix(1.0, 0.70, media);
  light += uLampCore.rgb * cup * (0.08 + 0.06 * intensity);
  light *= card * own;

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);

/* --------------------------------------------------------------- candle_screen */

export const CANDLE_SCREEN_FRAG_SHADER = healingShader(`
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
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.5, mist));

  // The candle sits behind the screen, low and a little left of the lyric card.
  vec2 src = vec2(-0.20 * aspect, -0.20);
  vec2 d = p - src;
  // Low-frequency flicker: 0.7 Hz and slower, never more than 12 % in total.
  float flicker = 1.0 + 0.07 * sin(t * 4.4) + 0.04 * sin(t * 1.9 + 1.3);
  float halo = exp(-dot(d, d) * 2.6) * flicker;
  vec2 dc = d * vec2(1.0, 0.55);
  float core = exp(-dot(dc, dc) * 26.0) * flicker;

  // Vertical slats of the screen: light leaks through the gaps, the bars stay dark.
  float s = fract(p.x * 11.0 + 0.5);
  float gap = smoothstep(0.06, 0.22, s) * (1.0 - smoothstep(0.78, 0.94, s));
  if (lowSpec < 0.5) {
    float s2 = fract(p.x * 24.0 + 0.25);
    gap *= mix(1.0, 0.72 + 0.28 * smoothstep(0.10, 0.40, s2) * (1.0 - smoothstep(0.60, 0.90, s2)), 0.55);
  }
  // One horizontal rail across the screen.
  gap *= 1.0 - 0.80 * smoothstep(0.016, 0.006, abs(p.y - 0.06));

  vec3 candleCol = mix(vec3(1.0, 0.72, 0.40), uLampPrimary.rgb, 0.35);

  // Slatted light through the gaps, plus a little unslatted scatter around the screen edges.
  vec3 light = candleCol * halo * (0.10 + 0.14 * intensity) * mix(0.16, 1.0, gap);
  light += candleCol * core * (0.10 + 0.08 * intensity);
  light += candleCol * halo * 0.035;
  light *= (1.0 + 0.10 * bass * reactivity) * mix(1.0, 0.70, media);
  light *= card * own;

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);
