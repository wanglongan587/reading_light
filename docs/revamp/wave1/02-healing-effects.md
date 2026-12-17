# Wave 1 / 02 — Healing (治愈) ambient effects for the radio stage

**Status:** design spec, not implemented. Read-only investigation; the only file created by this
task is this document.

**Sources read (all verified in the working tree, branch `main`):**

| File | What was taken from it |
| --- | --- |
| `web/src/radio/shaders/common.ts` | std140 UBO layout (80 floats / 20 `vec4` / 320 B), `mediaStage()`, `hash12`, `hash22`, `valueNoise`, `fbm3`, `limitSaturation`, `softKneeToneMap`, `cleanToneMap`, `applyOpticalGlassCard`, `BACKDROP_FRAG_SHADER` |
| `web/src/radio/shaders/rainGlass.ts` | persistent half-res RG8 ping-pong mask, mip-LOD fog sampling, gradient-by-finite-difference refraction, card + tone-map tail |
| `web/src/radio/shaders/moonlitCaustics.ts` | extra-uniform precedent (`uRipples[8]`, `uBreathe478`), media thinning, WCAG local boost |
| `web/src/radio/shaders/hearthEmber.ts` | half-res premultiplied particle FBO, instanced-quad vertex shader, `uTextRect` + 24 px feather retreat, `uParamsB.z` scatter |
| `web/src/radio/shaders/pointCloud.ts` | `POINT_COMPOSITE_FRAG_SHADER`, quality branching by `uViewport.w` (renderScale), `getBand()` usage |
| `web/src/radio/engine.ts` | pass order, program cache, `updateUbo`, telemetry smoothing + watchdog, WCAG LPF, render-scale governor, software-GL detection, render loop / reduced-motion semantics |
| `web/src/radio/fallback2d.ts` | `RadioSceneKind`, `resolveRadioScene`, `SCENE_POOL`, Canvas2D `drawFrame` conventions |
| `web/src/radio/index.html`, `web/src/radio/ui.ts`, `web/src/shared/i18n.ts` | preset cards, `sceneLabelFor`, slider-label variants, `sceneXxx` / `sceneXxxDesc` copy keys |
| `crates/core/src/model.rs`, `crates/desktop/src/radio.rs` | `valid_radio_scene`, `station_default_scene` / `SCENE_POOL` sync rule |
| `docs/screenshots/one-window/radio-default.png`, `radio-mixer.png` | actual stage composition (card placement, pane density, lamp position) |

---

## 1. Shared contract (every scene in this document obeys it)

### 1.1 Facts the designs rely on

* **UBO** (`common.ts`): `uViewport(width, height, aspect, renderScale)`, `uTiming(uTime, uTimeScale, uDt, uReducedMotion)`,
  `uParamsA(intensity, mist, refraction, reactivity)`, `uParamsB(cameraMotion, glassOpacity, scatter, playingBit)`,
  `uAudioA(rms, bass, mid, treble)`, `uAudioB(onset, voice, pianoPulse, cracklePulse)`,
  `uBreathDim(breath, dim, hasBackdrop, backdropAspect)`, `uLampPrimary(rgb, fogHealSec)`, `uLampCore(rgb, wcagLumaMod)`,
  `uStageBg(rgb, backdropMode 0=station 1=fluid 2=custom 3=pure)`, `uTextRect(x,y,w,h)`, `uPointer(px,py,down,speed)`,
  `uFluidA/B`, `uBands[6]` (24 bands via `getBand(int)`).
  **No new UBO field is proposed** — adding one means changing `UBO_FLOAT_COUNT` and every offset in `updateUbo`.
* **Backdrop texture** `uBackdropTex` is full-res RGBA8 with a native NPOT mip chain, already multiplied by
  `dimFactor` and `wcagGlobalMod(uLampCore.w)` and saturation-limited in `BACKDROP_FRAG_SHADER`.
  ⇒ **new scenes must not dim the backdrop sample again** (moonlit/hearth currently do; do not copy that),
  but **must** dim their *own* additive light by `clamp(uBreathDim.y, 0.08, 1.0)`.
* **`mediaStage()`** is 1 only when a real texture exists *and* mode is station (0) or custom (2).
  Fluid (1) and pure (3) are procedural stages where the scene is the hero.
* **Tone map:** `cleanToneMap()` does **not** call `limitSaturation`; only `softKneeToneMap()` does (0.76).
  Both apply the "never pure black" floor `max(uStageBg.rgb * 0.40, vec3(0.020, 0.017, 0.016))`.
* **Card:** `applyOpticalGlassCard(col, uBackdropTex, vUv)` blends `sceneCol` with a LOD-4.2 backdrop blur at
  `mix(0.58, 0.40, media)` ⇒ **42 % of the scene (60 % on media) still shows through the card**, so scenes must
  also fade their own light inside `uTextRect`.
* **Time is not always running.** `getTimeScale()` returns 0 when reduced-motion, frozen, paused-idle, inactive or
  page-hidden; `onRaf` then renders **one** frame with `dt = 0` and stops. `uTiming.w = 1` under reduced motion.
  The telemetry watchdog zeroes all audio 145 ms after the last packet. ⇒ every scene needs a non-audio base look,
  must not integrate phase with `dt`, and must not scale phase by audio.
* **Audio smoothing** is a one-pole `k = 1 - exp(-dt * 18)` (~55 ms); `onset`/`piano`/`crackle` are spiky.
  Global luminance modulation is already LPF'd at 0.7 Hz and clamped to ±12 % (`uLampCore.w`);
  local boosts must go through `wcagLocalOnsetBoost()` (≤ +20 %).
* **Pointer** (`main.ts` → `setPointer`): forwarded only from the stage shell / canvas; **speed never decays and
  there is no leave event**, so persistent pointer effects must be gated on `uPointer.z > 0.5` (down).
  While paused-idle the loop is stopped, so pointer input does not repaint.
* **Quality ladder:** `RENDER_SCALE_STEPS = [1.0, 0.85, 0.72, 0.58, 0.50]`; the governor steps down when the
  20-frame EWMA of CPU frame time exceeds 22 ms (2 steps after 3 samples on software GL).
  `uViewport.w` carries the current renderScale ⇒ **scenes branch on `uViewport.w < 0.75` for a cheap path**
  (same doctrine as the point cloud's `stride`).
* **Existing GPU resources, always allocated** (`rebuildFramebuffers`): `backdropFbo/Tex` (full-res, mipmapped),
  `particleFbo/Tex` (half-res RGBA8), `pointFbo/Tex` (full-res RGBA8), `rainMaskFbos/Texs[2]` (half-res RG8
  ping-pong, preserved across resize by `blitFramebuffer`). **No new FBO or texture is needed by any scene below.**

### 1.2 Scene skeleton (all 8 scenes)

```glsl
// fragment shader tail shared by every new scene
float cardRetreat(vec2 uv) {                       // mirrors HEARTH_EMBER_VERT_SHADER's 24 px feather
  if (uTextRect.z <= 0.002 || uTextRect.w <= 0.002) return 1.0;
  vec2 feather = vec2(24.0) / max(uViewport.xy, vec2(320.0));
  vec2 rMin = uTextRect.xy - feather;
  vec2 rMax = uTextRect.xy + uTextRect.zw + feather;
  vec2 dMin = smoothstep(rMin - feather, rMin + feather * 0.5, uv);
  vec2 dMax = 1.0 - smoothstep(rMax - feather * 0.5, rMax + feather, uv);
  return clamp(dMin.x * dMin.y * dMax.x * dMax.y, 0.0, 1.0);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);        // screen-height units, y up
  float t = uTiming.x;                             // frozen when paused / reduced motion
  float intensity  = clamp(uParamsA.x, 0.0, 1.0);
  float mist       = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float media   = mediaStage();
  float dim     = clamp(uBreathDim.y, 0.08, 1.0);
  float breath  = clamp(uBreathDim.x, 0.0, 1.0);
  float card    = cardRetreat(vUv);                // 0 under the lyric card, 1 outside
  float lowSpec = step(uViewport.w, 0.74);         // governor has stepped the scale down

  vec3 bg = textureLod(uBackdropTex, vUv, bgLod);  // already dimmed + WCAG-modulated by pass 1;
                                                // bgLod is per scene (see each scene's "Backdrop sampling")
  vec3 light = <scene light>;                      // additive, media-thinned, card-thinned
  light *= dim * wcagGlobalMod(uLampCore.w) * card;

  vec3 col = bg + light;
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;  // anti-banding grain (every existing scene does this)
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);
  fragColor = vec4(cleanToneMap(limitSaturation(col, 0.74)), 1.0);
}
```

Hard rules encoded above: card before tone map, `limitSaturation` before `cleanToneMap` (because
`cleanToneMap` has no saturation limiter), floor applied last ⇒ never pure black, no `#define` or helper name
may collide with `GLSL_COMMON_HELPERS` (`hash12`, `hash22`, `valueNoise`, `fbm3`, `limitSaturation`,
`softKneeToneMap`, `cleanToneMap`, `dualToneFluid`, `pureGlassStage`, `coverUv`, `sdRoundBox`,
`applyOpticalGlassCard`, `mediaStage`, `getBand`, `wcagGlobalMod`, `wcagLocalOnsetBoost`).
GLSL ES 3.00 reminders: `precision highp float` is already in `GLSL_HEADER`; no implicit int→float
(`2.0`, not `2`); loop bounds constant; `textureLod` is available on the NPOT mipmapped backdrop.

### 1.3 Cost model used below

1 **VE** = one `valueNoise` (4 × `hash12` + 3 mixes ≈ 50 ALU ops). Reference: a **wet** `rain_glass` pixel costs
≈ 15 hash evaluations + ~120 smoothsteps + 4 fog taps ≈ **40 VE**; a dry glass pixel ≈ 12 VE.
Ratios below are *vs. the wet rain_glass pixel* at the same resolution.

---

## 2. Integration checklist (what an implementer must touch, once, for all 8)

| # | File | Change |
| --- | --- | --- |
| 1 | `web/src/radio/fallback2d.ts` | add the ids to `RadioSceneKind` **and** to the `resolveRadioScene()` whitelist (lines 141-157) |
| 2 | `crates/core/src/model.rs` | add the ids to `valid_radio_scene()` (line 535) — otherwise the Rust side rewrites the scene to the station default |
| 3 | `web/src/radio/engine.ts` | new `progXxx` fields + `ensurePrograms()` branch (line 1308); new `renderFrame()` branch (the scene chain starts at line 2011); **extend the guard at line 1976** (`scene !== 'rain_glass' && scene !== 'hearth_ember' && scene !== 'moonlit_caustics'`) or the new scene falls into the point-cloud branch and paints as `dust_particles` (`pointPresetIndex()` returns 0 for unknown ids) |
| 4 | `web/src/radio/index.html` | one `.preset-card` per scene with `data-scene`, `data-i18n-text="sceneXxx"` / `"sceneXxxDesc"` |
| 5 | `web/src/shared/i18n.ts` | 2 keys × 2 locales in the `RadioCopy` interface (lines 54-86), zh block (194-226) and en block (334-366) |
| 6 | `web/src/radio/ui.ts` | `sceneLabelFor()` switch (line 791). `syncParamLabels()` (line 492) falls through to the `base` slider vocabulary, which is acceptable for wave 1 |
| 7 | `web/tests/radio.spec.ts` | the ordered scene-list assertion (line ~658) and the "every preset compiles / links / paints non-black" loop (line ~679) must include the new ids |
| 8 | — | **Do not** add the new ids to `SCENE_POOL` / `station_default_scene()` in wave 1: that would change existing station defaults and the "auto follows the station" e2e assertions |

---

## 3. The eight scenes

### 3.1 `aurora_veil` — 极光帷幕 / Aurora Veil

* **Card:** zh `极光帷幕`, en `Aurora Veil`; desc zh `极光垂幕 · 缓慢流转` (8 chars), en `Slow curtains of polar light`.
  Keys: `sceneAuroraVeil`, `sceneAuroraVeilDesc`.
* **Visual:** three to four tall translucent curtains hanging from the upper third of the pane, each with fine
  vertical ray striations, a crisp lower hem and a long soft upper falloff. Teal-green core, violet-rose fringe
  higher up. Nothing in the lower third except a faint horizon haze — the pane keeps its lamp glow.
* **Technique:** fragment-only, no extra pass.

```glsl
float auroraBand(vec2 p, float t, float seed, float bassK) {
  float base = 0.58 + 0.09 * sin(t * 0.05 + seed * 6.2831);
  float warp = fbm3(vec2(p.x * 0.9 + seed * 7.0, t * 0.045)) - 0.4375;      // 3 octaves
  float y0 = base + warp * 0.28;
  float rays = valueNoise(vec2(p.x * 14.0 + warp * 3.0, t * 0.12 + seed));    // 1D striation
  rays = mix(0.55, 1.0, rays);
  float dy = p.y - y0;
  float curtain = smoothstep(-0.02, 0.10, dy) * exp(-max(dy, 0.0) * bassK);  // sharp hem, long tail
  return curtain * rays;
}
// main: 4 curtains, far → near
float a = 0.0; float tint = 0.0;
for (int i = 0; i < 4; i++) {
  float fi = float(i);
  float seed = 0.17 + fi * 0.61;
  float k = 3.4 - 0.8 * bass * reactivity - 0.3 * fi;                        // bass lengthens the tail
  float band = auroraBand(p * vec2(1.0 - 0.12 * fi, 1.0) + vec2(fi * 0.4, 0.0), t, seed, k);
  float w = 1.0 - 0.22 * fi;
  a += band * w;
  tint += band * w * smoothstep(0.0, 0.45, p.y - 0.55);
}
a *= mix(1.0, 0.30, media) * card;
vec3 auroraCol = mix(vec3(0.16, 0.62, 0.50), vec3(0.42, 0.34, 0.70), clamp(tint / max(a, 1e-3), 0.0, 1.0));
auroraCol = mix(auroraCol, uLampPrimary.rgb, 0.18);                            // lamp harmony, keeps sat low
light = auroraCol * a * (0.09 + 0.09 * intensity);
light += auroraCol * exp(-pow((p.y + 0.30) / 0.22, 2.0)) * 0.020 * intensity * (1.0 - media);  // horizon haze
```

* **Backdrop sampling:** one `textureLod(uBackdropTex, vUv, mix(0.0, 1.6, mist))` — the mist slider softens the
  whole pane behind the curtains. No refraction.
* **Audio:** `uAudioA.y` (bass) lengthens the curtain tail (≤ 0.8 of 3.4) and lifts gain through
  `wcagGlobalMod(uLampCore.w)`; `uAudioA.z` (mid) raises ray contrast `mix(0.55, 1.0, rays)` → `mix(0.40, 1.0, …)`;
  `uAudioB.y` (voice) pulls the colour 18 % → 30 % toward `uLampPrimary`. **No onset / piano / crackle.**
  Overall strength: weak (shape and extent, never a brightness spike).
* **Pointer:** a soft "wind" — curtains within ~0.2 of the pointer bend away and brighten ≤ 6 %:
  `y0 += 0.06 * exp(-dot(d,d) * 8.0) * (uPointer.z > 0.5 ? 1.0 : 0.4);` Stateless.
* **Cost:** 4 × (3 VE + 1 VE) + 3 VE haze = **19 VE + 1 tap ≈ 0.5×**. Software GL / `lowSpec`: 2 curtains, haze
  without fbm (`smoothstep` band), i.e. ~7 VE.
* **Reduced motion / paused:** `t` frozen ⇒ a still of the current curtain shapes; no camera drift
  (`uParamsB.x` is already multiplied by `1 - uTiming.w` in the existing shaders).
* **Media stage:** amplitude ×0.30, horizon haze off, curtains confined to the top 40 %
  (`a *= smoothstep(0.35, 0.60, vUv.y)`), colour pulled 40 % toward the backdrop's own luminance so it reads as a
  light veil over the artwork rather than a second picture.
* **Canvas2D sketch** (after `drawPureStage` / `drawFluid` / `drawCoverMedia`, before the walnut card rect):
  `ctx.globalCompositeOperation = 'lighter'`; for 4 curtains, draw a 60 %-wide `createLinearGradient` band
  (teal → violet → transparent, alpha 0.10–0.16) whose centre x is `w * (0.2 + 0.2 * i + 0.05 * Math.sin(t * 0.05 + i))`
  and whose top is skewed by `Math.sin(t * 0.05 + i * 2)`; then 24 thin vertical ray rects (2–4 px wide) with
  alpha `0.04 + 0.05 * Math.sin(t * 0.12 + j)`. ~18 lines, no per-pixel work.

### 3.2 `firefly_glade` — 萤火林间 / Firefly Glade

* **Card:** zh `萤火林间`, en `Firefly Glade`; desc zh `萤火明灭 · 林间慢行` (8), en `Fireflies breathing in dark grass`.
  Keys: `sceneFireflyGlade`, `sceneFireflyGladeDesc`.
* **Visual:** 40–70 warm-green points drifting through the lower two thirds in loose clusters, each fading in and
  out over 3.5–8 s (a slow breath, never a blink), the nearest ones carrying a soft out-of-focus halo. A dark
  meadow silhouette with two layers of reeds anchors the bottom edge. No stars elsewhere — this is a ground-level scene.
* **Technique:** fragment-only, hashed-cell field (the `hfStaticDrops` idea, slowed to a wander).

```glsl
float fireflyLayer(vec2 p, float t, float scale, float seed, float countGate) {
  vec2 g = p * scale;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  if (h.x > countGate) return 0.0;                                           // audio/voice opens more flies
  vec2 c = (h - 0.5) * 0.55;
  c += 0.16 * vec2(sin(t * (0.11 + 0.07 * h.y) + h.x * 6.2831),
                   cos(t * (0.09 + 0.06 * h.x) + h.y * 6.2831));              // 60–90 s wander
  float d = length(f - c);
  float breathe = 0.5 + 0.5 * sin(t * (0.35 + 0.25 * h.y) + h.x * 40.0);     // 3.5–8 s
  breathe = max(smoothstep(0.15, 0.95, breathe), 0.25 * step(h.y, 0.30));    // ~30 % never fully off
  float core = exp(-d * d * 900.0);
  float halo = exp(-d * d * 60.0) * (0.22 + 0.10 * bass * reactivity);
  return (core + halo) * breathe;
}
// main
vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);            // pointer in p-space
float ptrActive = step(0.5, uPointer.z);                                    // speed never decays: gate on `down`
float gate = 0.30 + 0.40 * voice * reactivity + 0.15 * intensity;
float flies = fireflyLayer(p, t, 9.0, 3.7, gate) + 0.6 * fireflyLayer(p, t, 15.0, 11.3, gate * 0.8);
float meadow = smoothstep(0.02, -0.10, p.y + 0.34 + (fbm3(vec2(p.x * 3.0, 1.7)) - 0.4375) * 0.18);
vec3 flyCol = mix(vec3(0.72, 0.86, 0.44), uLampCore.rgb, 0.35);
light = flyCol * flies * (0.20 + 0.22 * intensity) * mix(1.0, 0.55, media);
light *= 1.0 - meadow * (1.0 - media) * 0.65;                                // flies hide behind the reeds
```

* **Backdrop sampling:** one `textureLod(uBackdropTex, vUv, mix(0.0, 2.0, mist))`; no refraction.
* **Audio:** `uAudioB.y` (voice) and `uParamsA.w` open the *count gate* (more flies, they never pop because the
  breathe envelope gates them); `uAudioA.y` (bass) widens the halo ≤ +45 %. `uAudioA.x` (rms) is available for a
  ≤ 12 % gain lift through `wcagGlobalMod`. **No onset.** Strength: weak-to-medium, and only on *how many*, not *how bright*.
* **Pointer:** flies within ~0.18 of the pointer drift away and brighten slightly — a hand moving through grass:
  `c += normalize(f - c + 1e-4) * 0.10 * exp(-dot(pp,p) * 40.0) * (uPointer.z > 0.5 ? 1.0 : 0.0)`, where
  `pp = p - ptrP` and `ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5)`. Stateless.
  `uParamsB.z` (station-change scatter) may push `c` outward by up to 0.12.
* **Cost:** 2 cell layers (2 × `hash22`, 4 `exp`, 4 trig) + 1 `fbm3` (3 VE) + 1 tap ≈ **6 VE + 1 tap ≈ 0.2×** —
  the cheapest scene in the set. `lowSpec`: one layer, meadow from a plain `smoothstep` (no fbm).
* **Reduced motion / paused:** static frame; the `step(h.y, 0.30)` floor guarantees the still is never empty.
* **Media stage:** count ×0.4 (gate ×0.55), alpha ×0.55, **no meadow silhouette** (it would paint over the artwork).
* **Canvas2D sketch:** `lighter`; 48 flies from a `hash(i)` table, position `x = (u + 0.05 * Math.sin(t * 0.11 + i)) * w`,
  `y = h * (0.35 + 0.6 * v)`; alpha = `Math.max(0.05, Math.pow(0.5 + 0.5 * Math.sin(t * (0.35 + 0.25 * r) + i), 2))` ×
  0.55; draw a 2-stop radial gradient (core `rgba(190,225,120,a)`, edge 0) with radius `3–9 px * dpr`; skip flies
  whose rank exceeds `0.30 + 0.4 * voice`. ~16 lines.

### 3.3 `snowfall_hush` — 落雪无声 / Snowfall Hush

* **Card:** zh `落雪无声`, en `Snowfall Hush`; desc zh `雪落无声 · 窗角结霜` (8), en `Slow snow, frost at the corners`.
  Keys: `sceneSnowfallHush`, `sceneSnowfallHushDesc`.
* **Visual:** three depth layers of soft flakes drifting down with a slight lateral sway (near layer large and
  out of focus, far layer tiny), a slow frost creeping in from the pane corners that blurs what is behind it, and a
  faint cool rim light on the glass.
* **Technique:** fragment-only **plus the existing persistent mask pass, reused verbatim** — `RAIN_MASK_FRAG_SHADER`
  already implements "finger wipes the pane, the film heals over `uLampPrimary.w` (6–14 s)". The snow composite just
  reinterprets `uMaskTex.r` as *wiped clarity*. **Zero new programs, zero new FBOs** (the engine only needs to run
  the mask pass for this scene id too).

```glsl
float snowLayer(vec2 p, float t, float scale, float speed, float seed) {
  vec2 g = p * scale;
  g.y += t * speed;                                     // flakes move down (p.y is up)
  g.x += sin(g.y * 0.6 + seed) * 0.35;                  // sway
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  vec2 c = (h - 0.5) * 0.6;
  float d = length(f - c);
  float size = mix(0.035, 0.075, h.x);
  float flake = smoothstep(size, size * 0.35, d);
  return flake * (0.75 + 0.25 * sin(t * 0.4 + h.y * 30.0));
}
// main
float flakes = 0.50 * snowLayer(p, t, 22.0, 0.055, 1.3)
             + 0.32 * snowLayer(p, t, 40.0, 0.085, 5.1)
             + 0.20 * snowLayer(p, t, 70.0, 0.120, 9.7);        // ~1.8–4 px/s at 720p: very slow
vec2 mask = texture(uMaskTex, vUv).rg;                           // R = wiped clarity, G = wet rim
float frostBase = smoothstep(0.55, 1.15, length(p) * 1.25 + (fbm3(p * 3.0) - 0.4375) * 0.35);
float frost = frostBase * (1.0 - clamp(mask.r, 0.0, 1.0)) * mix(1.0, 0.35, media);
vec3 bg = textureLod(uBackdropTex, vUv, mix(0.0, 2.2, mist) + frost * 3.4);
bg = mix(bg, bg * 1.08 + 0.020, frost * frost);                   // frost scatters a little light
light = mix(vec3(0.82, 0.90, 1.0), uLampCore.rgb, 0.30) * flakes * (0.10 + 0.12 * intensity);
light += vec3(0.78, 0.88, 1.0) * (frost * 0.022 + mask.g * 0.03);
```

* **Backdrop sampling:** 1 tap, LOD driven by `mist` and by the local frost amount (same idea as the rain fog).
* **Audio:** `uAudioA.y` (bass) → flake size +15 % (`size *= 1.0 + 0.15 * bass * reactivity`); `uAudioA.x` (rms) →
  frost creep, i.e. the `smoothstep` edge moves ≤ 0.05. **No onset / piano / crackle.** Weak.
* **Pointer:** dragging wipes the frost (persistent mask, heals over `uFogHealSec`), exactly as on the rain pane;
  flakes within 0.12 of the pointer are pushed sideways statelessly.
* **Cost:** 3 cell layers + 1 `fbm3` + 1 mask tap + 1 backdrop tap + the half-res mask pass (1 tap at ¼ pixel
  count) ≈ **8 VE + 2 taps ≈ 0.3×**. `lowSpec` / software GL: 2 layers and **skip the mask pass** (frost becomes a
  pure function of position, `mask = vec2(0.0)`).
* **Reduced motion / paused:** the mask shader already forces `dt = 0` when `uTiming.w > 0.5`, so no decay and no
  new strokes; flakes freeze in place. Reads as a snowy window.
* **Media stage:** frost ×0.35 (frost blur would smear the artwork), flake alpha ×0.5, layer count unchanged.
* **Canvas2D sketch:** 90 flakes as `ctx.arc` with alpha by depth layer, `y = ((v + t * speed_i) % 1) * h`,
  `x = (u + 0.02 * Math.sin(t * 0.5 + i)) * w`, radius `1.5–5 px * dpr`, fill `rgba(225,235,255,a)`; plus four
  corner `createRadialGradient`s (alpha 0.05–0.09, `rgba(200,220,255)`) for the frost. ~18 lines.

### 3.4 `sakura_drift` — 樱落 / Sakura Drift

* **Card:** zh `樱落`, en `Sakura Drift`; desc zh `花瓣缓落 · 随风轻旋` (8), en `Petals falling, slowly turning`.
  Keys: `sceneSakuraDrift`, `sceneSakuraDriftDesc`.
* **Visual:** ~700 petals in three depth layers drifting diagonally down-left, each tumbling slowly (rotation plus
  a foreshortening "flip"), pale pink with a warm lamp glint; the nearest petals are large and soft, the far ones
  tiny. Density stays low so the pane remains calm.
* **Technique:** **particle pass** — the only scene here that needs one. Reuses `particleFbo/Tex` (half-res RGBA8
  premultiplied) and `pointSeedTex` (256×144 RGBA32F: R,G = R2 low-discrepancy position, B = depth, A = random),
  with a new instanced-quad vertex shader + a 12-line petal fragment shader; the composite mirrors
  `HEARTH_COMPOSITE_FRAG_SHADER`. **No new texture, no new FBO.**

```glsl
// vertex (instanced quads, 6 verts/instance, NO gl.POINTS — same rule as hearth/point cloud)
int inst = gl_InstanceID * uStride;                       // stride 4 default, 12 on software GL
vec4 s = texelFetch(uParticleSeedTex, ivec2(inst % 256, inst / 256), 0);
float depth = s.z;
if (s.w > 0.30 + 0.55 * voice * reactivity) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }   // audio opens the count
float t = uTiming.x;
float fall = mix(0.020, 0.046, s.w) * (1.15 - 0.45 * depth);         // screen heights / s
float y = fract(s.y - t * fall);
float sway = sin(t * (0.18 + 0.14 * s.w) + s.x * 40.0) * 0.035 * (1.0 + 0.30 * mid * reactivity);
float x = fract(s.x - t * 0.008 * (0.5 + s.w) + sway);
float ang  = t * (0.25 + 0.35 * s.w) + s.w * 6.2831;                  // slow tumble
float flip = 0.35 + 0.65 * abs(sin(t * (0.30 + 0.25 * s.w) + s.x * 20.0));
float size = mix(0.020, 0.006, depth) * (0.8 + 0.4 * intensity);
// pointer push (stateless) + uTextRect 24 px feather retreat, then:
vQuadUv = corner;  vColor = vec4(col * alpha, 0.0);  vShape = flip;

// fragment
float petal(vec2 q, float flip) {
  q.x /= max(flip, 0.25);                                  // tumble foreshortening
  q.y -= 0.15;
  float body  = smoothstep(1.0, 0.72, length(q * vec2(1.0, 0.72)));
  float notch = smoothstep(0.30, 0.10, length(q - vec2(0.0, -0.95)));
  return body * (1.0 - 0.85 * notch);
}
```

* **Backdrop sampling:** composite uses 1 backdrop tap at `mix(0.0, 1.8, mist)` plus 3 taps of `uParticleTex`
  (centre + ±1.5 texel) for a cheap soft bloom. No refraction.
* **Audio:** `uAudioB.y` (voice) opens the petal count (cull threshold); `uAudioA.z` (mid) widens the sway ≤ +30 %;
  `uAudioA.y` (bass) grows the near layer ≤ +10 %. **No onset.** Weak, and again on *how many*, not *how bright*.
* **Pointer:** petals within ~0.14 of the pointer are pushed sideways and rotated slightly; `uPointer.z` (down)
  doubles the push. Stateless — no mask, no history.
* **Cost:** 768 instanced quads at half resolution (vertex work trivial) + composite 4 taps ≈ **≈ 0.15×** plus a
  small fixed vertex cost; the cheapest *composite* in the set. Software GL: `uStride = 12` (≈ 256 petals), no bloom taps.
* **Reduced motion / paused:** `t` frozen ⇒ petals hang still like a paused frame; the count gate must not depend
  on audio alone (base threshold 0.30).
* **Media stage:** cull 60 % of petals (same idiom as hearth's `fract(rnd * 71.3 + homeX * 13.7) > 0.30`), alpha
  ×0.6, bloom off — the artwork stays the hero.
* **Canvas2D sketch:** 60 petals; for each, `ctx.save(); ctx.translate(x, y); ctx.rotate(ang); ctx.scale(1, flip);`
  `ctx.beginPath(); ctx.ellipse(0, 0, r, r * 0.62, 0, 0, Math.PI * 2); ctx.fillStyle = 'rgba(250,214,222,a)'; ctx.fill(); ctx.restore();`
  with `x = ((u - t * 0.008 + 0.03 * Math.sin(t * 0.2 + i)) % 1) * w`, `y = ((v + t * fall_i) % 1) * h`. ~18 lines.

### 3.5 `ink_wash_hills` — 水墨远山 / Ink Wash Hills

* **Card:** zh `水墨远山`, en `Ink Wash Hills`; desc zh `远山淡墨 · 留白呼吸` (8), en `Ink-wash ridges on quiet paper`.
  Keys: `sceneInkWashHills`, `sceneInkWashHillsDesc`.
* **Visual:** four to five receding mountain ridges drawn as translucent sumi-e washes — each farther ridge
  lighter, cooler and softer-edged, with a dark wet rim just under the ridge line and a wash that thins downward.
  A slow mist band rises and falls between the layers; the top third stays empty (留白); the near ridge anchors the
  bottom. This is the best *still* of the set.
* **Technique:** fragment-only, ridge height = 1D fbm, painter's algorithm far → near.

```glsl
float inkLayer(vec2 p, float base, float amp, float freq, float soft, float seed, float t) {
  float h = base + amp * (fbm3(vec2(p.x * freq + seed, seed * 3.1 + t * 0.006)) - 0.4375) * 2.0;   // 3 octaves
  float d = h - p.y;                                               // > 0 below the ridge line
  float body = smoothstep(-0.004, soft, d);                        // wet edge, wider = farther
  float rim  = exp(-max(d, 0.0) * 90.0);                           // dark wet line
  float fade = exp(-max(d, 0.0) * 1.6);
  return body * (0.55 * fade + 0.45 * rim);
}
// main: 5 ridges far → near
float dark = 0.0;
for (int i = 0; i < 5; i++) {
  float fi = float(i);
  float near = fi / 4.0;                                           // 0 far … 1 near
  float base = mix(0.72, 0.16, near);
  float amp  = mix(0.06, 0.17, near) * (1.0 + 0.06 * mid * reactivity);
  float freq = mix(3.2, 1.4, near);
  float soft = mix(0.090, 0.012, near);
  float a = inkLayer(p, base, amp, freq, soft, 1.7 + fi * 2.3, t) * mix(0.30, 0.95, near);
  dark = mix(dark, a, clamp(a, 0.0, 1.0));                         // painter's algorithm
}
float mistBand = exp(-pow((p.y - (0.42 + 0.03 * sin(t * 0.05) + 0.03 * bass * reactivity)) / 0.10, 2.0))
               * (0.55 + 0.45 * fbm3(p * vec2(1.5, 4.0) + vec2(t * 0.01, 0.0)));
vec3 washTone = mix(vec3(0.55, 0.60, 0.66), uLampCore.rgb, 0.25);
// procedural stages: ridges are pale washes (additive); media: ridges only darken the artwork
vec3 procedural = bg + washTone * (dark * (0.060 + 0.050 * intensity) + mistBand * 0.030) * card;
vec3 onMedia    = bg * (1.0 - 0.30 * dark * card);
light = mix(procedural, onMedia, media) - bg;                      // keeps the skeleton `bg + light` form
```

* **Backdrop sampling:** one `textureLod(uBackdropTex, vUv, 5.0)` for the paper tone on procedural stages, one
  LOD-0 tap on the media path. No refraction.
* **Audio:** `uAudioA.y` (bass) moves the mist band ≤ 0.03; `uAudioA.z` (mid) scales ridge amplitude ±6 %;
  `uAudioB.y` (voice) warms `washTone` toward `uLampPrimary`. **No onset.** Very weak by design — this scene should
  feel like a painting that breathes.
* **Pointer:** the ink bleeds where the pointer rests — a soft wet bloom
  (`dark += exp(-dot(d,d) * 30.0) * 0.10 * uPointer.z`) and the mist parts slightly. Stateless.
* **Cost:** 5 × 3 VE + 3 VE mist + 1 VE grain + 1–2 taps ≈ **19 VE + 2 taps ≈ 0.5×**. `lowSpec`: 3 ridges, mist band
  without fbm.
* **Reduced motion / paused:** static painting; the mist band still has a base level so the still is complete.
* **Media stage:** multiplicative variant only (never paint a second picture over artwork), ridges confined to the
  bottom 45 %, no mist band, no paper grain.
* **Canvas2D sketch:** for 4 layers far → near, build a ridge polygon from three sines
  (`y = base + amp * (sin(x * f1 + s) + 0.5 * sin(x * f2 + 2s) + 0.25 * sin(x * f3 + 3s))`), fill with a vertical
  `createLinearGradient` (dark at the ridge line → transparent 120 px below), `globalAlpha` 0.18 (far) → 0.55 (near);
  then one wide blurred white ellipse (`ctx.filter = 'blur(24px)'`, alpha 0.05) for the mist. ~24 lines.

### 3.6 `tide_lull` — 潮汐 / Tide Lull

* **Card:** zh `潮汐`, en `Tide Lull`; desc zh `潮来潮往 · 浪线轻呼吸` (9), en `Slow tide breathing in and out`.
  Keys: `sceneTideLull`, `sceneTideLullDesc`.
* **Visual:** a low shore at dusk: a dark sea plane in the lower 45 %, three slow swash lines that advance up the
  sand and retreat on a ~14 s cycle (staggered), a thin foam edge, and a faint mirrored reflection of the upper
  pane on the wet sand. **No caustics** — `moonlit_caustics` already owns those.
* **Technique:** fragment-only, perspective plane + phase-staggered fronts.

```glsl
float horizon = 0.52;
float depth = 1.0 / max(horizon - p.y, 0.02);                       // 1 at the horizon → large near the viewer
vec2 sea = vec2((p.x - 0.5) * depth * 0.35, depth * 1.2 - t * 0.02);
float swell = fbm3(sea * vec2(0.6, 1.4) + vec2(0.0, t * 0.03));     // 3 octaves
float swash = 0.0;
for (int i = 0; i < 3; i++) {
  float ph = fract(t * 0.07 + float(i) * 0.37);                     // ~14 s cycle, staggered
  float front = mix(0.10, 0.42, smoothstep(0.0, 1.0, ph));
  float amp = 0.35 + 0.65 * sin(ph * 3.14159);                      // never fully off (good still frame)
  float line = exp(-pow((p.y - front) * 60.0, 2.0)) * amp;
  float foam = smoothstep(0.020, 0.0, abs(p.y - front - 0.004 * sin(p.x * 30.0 + t * 0.3)));
  swash += line * 0.6 + foam * 0.25 * amp;
}
float plane = smoothstep(horizon + 0.01, horizon - 0.03, p.y);      // 1 on the sea / sand
vec3 refl = textureLod(uBackdropTex, vec2(vUv.x, horizon + (horizon - vUv.y) * 0.8), 2.0).rgb;
vec3 seaCol = bg * mix(1.0, 0.55 + 0.25 * swell, plane) + refl * 0.22 * plane * (1.0 - media);
light = seaCol - bg;                                                // keeps the skeleton `bg + light` form
light += mix(uLampCore.rgb, vec3(0.85, 0.92, 1.0), 0.5) * swash * (0.050 + 0.050 * intensity) * mix(1.0, 0.35, media);
```

* **Backdrop sampling:** 1 tap at LOD 0 for the sky/plane plus 1 mirrored tap at LOD 2.0 for the wet-sand
  reflection (skipped on media).
* **Audio:** `uAudioA.y` (bass) and `uAudioA.x` (rms) scale foam brightness and swell contrast **through
  `wcagGlobalMod(uLampCore.w)` only** — the swash *phase* must never be audio-modulated (a phase jump is a visible
  pop). Weak.
* **Pointer:** pressing on the sea plane spawns one stateless ring:
  `ring = exp(-pow((length(p - ptr) - fract(t * 0.25) * 0.35) * 30.0, 2.0)) * (1.0 - fract(t * 0.25)) * uPointer.z`.
* **Cost:** 1 `fbm3` (3 VE) + a 3-iteration exp loop + 2 taps ≈ **5 VE + 2 taps ≈ 0.3×**. `lowSpec`: 2 swash lines,
  `valueNoise` instead of `fbm3`.
* **Reduced motion / paused:** frozen phase; the `0.35 + 0.65 * sin(...)` floor keeps at least one line visible.
* **Media stage:** the sea plane becomes a veil (`bg * (1.0 - 0.18 * plane)`), foam ×0.35, no reflection tap.
* **Canvas2D sketch:** a dark gradient rect from `h * 0.48` down (alpha 0.35 → 0.15); three horizontal wavy
  strokes: `y = h * (0.90 - 0.30 * smoothstep(ph))`, `ctx.moveTo(0, y); ctx.quadraticCurveTo(w * 0.5, y + 6 * Math.sin(t * 0.3 + i), w, y)`,
  `strokeStyle = rgba(215,230,245, 0.10 + 0.14 * amp)`, `lineWidth = 2 * dpr`. ~16 lines.

### 3.7 `mist_shafts` — 晨雾光束 / Morning Mist Shafts

* **Card:** zh `晨雾光束`, en `Morning Mist Shafts`; desc zh `晨雾漫窗 · 光束斜落` (8), en `Morning mist, slanting light shafts`.
  Keys: `sceneMistShafts`, `sceneMistShaftsDesc`.
* **Visual:** a warm low sun behind thick morning mist; five to seven soft diagonal light shafts that rotate a few
  degrees and breathe in strength; three mist layers drifting horizontally at different depths; a soft sun glow in
  the upper-left corner. Low contrast, warm, slow.
* **Technique:** fragment-only, shafts = angular noise around an off-screen light origin.

```glsl
vec2 sun = vec2(-0.28 * aspect, 0.86);                             // off the top-left corner
vec2 d = p - sun;
float ang = atan(d.y, d.x);                                        // seam at ±π points straight left = off-screen
float dist = length(d);
float a1 = valueNoise(vec2(ang * 5.0 + t * 0.02, 1.7));            // broad shafts
float a2 = valueNoise(vec2(ang * 13.0 - t * 0.03, 7.3));           // fine shafts (skipped on lowSpec)
float shafts = smoothstep(0.35, 0.85, a1 * 0.65 + a2 * 0.35);
float ray = shafts * exp(-dist * 0.9) * smoothstep(0.0, 0.25, dist);
float fog = 0.0;                                                    // mist layers (not the `mist` slider)
for (int i = 0; i < 3; i++) {
  float fi = float(i);
  fog += fbm3(p * vec2(0.9 + 0.5 * fi, 2.2) + vec2(t * (0.012 + 0.008 * fi), fi * 4.0)) * (0.5 - 0.12 * fi);
}
vec3 shaftCol = mix(uLampCore.rgb, vec3(1.0, 0.86, 0.66), 0.5);   // warm, sat < 0.78 by construction
vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
float ptrActive = step(0.5, uPointer.z);
light  = shaftCol * ray * (0.10 + 0.10 * intensity) * mix(1.0, 0.45, media);
light += vec3(0.80, 0.86, 0.92) * fog * (0.030 + 0.040 * mist) * mix(1.0, 0.35, media);   // `mist` = slider
light *= 1.0 - 0.5 * exp(-dot(p - ptrP, p - ptrP) * 18.0) * ptrActive;   // a hand in the light
```

* **Backdrop sampling:** 1 tap at `mix(1.0, 4.0, mist)` — the mist slider is literally the fog density; on media
  the LOD is capped at 1.2 so the artwork is never smeared. No refraction.
* **Audio:** `uAudioA.y` (bass) lifts shaft strength through `wcagGlobalMod`; `uAudioA.z` (mid) drifts the mist
  density; `uAudioB.y` (voice) warms `shaftCol`. **No onset.** Weak.
* **Pointer:** shafts part and the mist thins within ~0.2 of the pointer; `uPointer.z` adds a small warm bloom.
  Stateless.
* **Cost:** 2 VE + 3 × 3 VE + `atan` + 1–2 taps ≈ **11 VE + 2 taps ≈ 0.4×**. `lowSpec`: 1 mist layer, skip `a2`.
* **Reduced motion / paused:** static mist and shafts — the scene is designed to be a good still.
* **Media stage:** mist ×0.35 with LOD ≤ 1.2, shafts ×0.45 and radially masked away from the card
  (`ray *= smoothstep(0.15, 0.55, length(p - cardCenter))`).
* **Canvas2D sketch:** `lighter`; 6 shaft wedges from the top-left corner (`ctx.moveTo(0, 0)`, two lines to the
  opposite edge) filled with a linear gradient (alpha 0.07 → 0), each wedge's angle = `0.15 + i * 0.11 + 0.03 * Math.sin(t * 0.02 + i)`
  and alpha × `(0.6 + 0.4 * Math.sin(t * 0.05 + i * 1.7))`; then two blurred white ellipses
  (`ctx.filter = 'blur(30px)'`, alpha 0.05) drifting in x. ~20 lines.

### 3.8 `jellyfish_drift` — 深海水母 / Jellyfish Drift

* **Card:** zh `深海水母`, en `Jellyfish Drift`; desc zh `水母缓游 · 微光呼吸` (8), en `Jellyfish pulsing in deep water`.
  Keys: `sceneJellyfishDrift`, `sceneJellyfishDriftDesc`.
* **Visual:** three to five translucent bells drifting upward slowly, each pulsing on a 5–6 s cycle with trailing
  tentacles, a bioluminescent rim, and a deep blue-teal water tone with slow "marine snow". The calmest motion
  profile of the set.
* **Technique:** fragment-only, bell SDF + polar tentacle strands.

```glsl
float jelly(vec2 p, vec2 c, float r, float ph, float seed) {
  vec2 q = (p - c) / r;
  float pulse = 0.5 + 0.5 * sin(ph);                                // 0..1 contraction
  q.x *= 1.0 + 0.18 * pulse * (1.0 + 0.10 * bass * reactivity);     // widens when relaxed
  float dome = length(q - vec2(0.0, 0.15)) - 0.75;
  float below = smoothstep(-0.25, 0.05, q.y);
  float bell = smoothstep(0.06, -0.02, dome) * below;
  float rim  = exp(-abs(dome) * 22.0) * below;                     // glowing edge
  float ty = clamp(-q.y - 0.15, 0.0, 2.2);
  float sway = sin(ty * 3.0 - ph + seed) * 0.10 * ty;
  float strand = 0.0;
  for (int k = 0; k < 5; k++) {                                     // 3 on lowSpec
    float kx = (float(k) - 2.0) * 0.16;
    float dx = abs(q.x - kx - sway);
    strand += exp(-dx * dx * 900.0 / (1.0 + ty * 3.0)) * exp(-ty * 1.2);
  }
  return bell * 0.30 + rim * 0.55 + strand * 0.35;
}
// main: 5 jellies, positions from a hash, drifting up at 0.012–0.020 screen heights / s with wrap
vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
float j = 0.0;
for (int i = 0; i < 5; i++) {
  float fi = float(i);
  vec2 h = hash22(vec2(fi * 7.13, 2.9));
  vec2 c = vec2((h.x - 0.5) * aspect * 0.85 + 0.03 * sin(t * 0.07 + fi),
                fract(h.y + t * mix(0.012, 0.020, h.x)) * 1.3 - 0.65);
  j += jelly(p, c, mix(0.06, 0.16, h.y), t * (1.05 + 0.15 * h.x) + fi * 1.9, fi * 3.7);
}
vec3 water = mix(uFluidA.rgb * 0.6 + uStageBg.rgb * 0.4, bg, 0.5);
light  = (water - bg) * 0.35 * (1.0 - media);                       // deep-water tint, procedural stages only
light += mix(vec3(0.45, 0.78, 0.86), uLampCore.rgb, 0.30) * j * (0.070 + 0.070 * intensity) * mix(1.0, 0.60, media);
```

* **Backdrop sampling:** 1 tap at LOD 2.5 (water blur) blended 50 % with the water tone; on media the water tint is
  dropped and LOD 0 is used. No refraction.
* **Audio:** `uAudioA.y` (bass) widens the relaxed bell ≤ +10 %; `uAudioB.y` (voice) lifts the rim glow through
  `wcagGlobalMod`; `uAudioA.w` (treble) brightens the marine snow (≤ +30 % of an already tiny term).
  **The pulse rate is never audio-driven** — that is what keeps it calm.
* **Pointer:** jellies within ~0.25 of the pointer drift away (offset `c` by up to 0.05) and their rim brightens
  ≤ 15 %; `uPointer.z` adds a soft ring. Stateless.
* **Cost:** 5 jellies × (2 smoothstep + 6 `exp`) + 1 marine-snow cell layer + 2 taps ≈ **≈ 0.45×**. `lowSpec`:
  3 jellies with 3 tentacles each.
* **Reduced motion / paused:** bells freeze at their current phase — still reads as jellyfish.
* **Media stage:** water tint off, jelly alpha ×0.6, count 3, marine snow off.
* **Canvas2D sketch:** for 3 jellies: `ctx.save(); ctx.translate(x, y); ctx.scale(1 + 0.18 * pulse, 1);` a dome path
  (`ctx.arc(0, 0, r, Math.PI, 0)` closed with a scalloped quadratic curve) filled with a radial gradient
  (rim `rgba(150,220,235,0.35)` → centre `rgba(150,220,235,0.06)`); 4 tentacle strokes as quadratic curves with
  `lineWidth = 1.2 * dpr`, alpha 0.25; `ctx.restore()`. ~24 lines.

---

## 4. Cost summary

| Scene | Extra pass | Noise (VE) | Taps | ≈ vs. wet `rain_glass` | `lowSpec` path |
| --- | --- | --- | --- | --- | --- |
| `firefly_glade` | — | 6 | 1 | 0.2× | 1 layer, no fbm |
| `sakura_drift` | half-res particle (768 quads) | 0 | 4 | 0.15× + vertex | stride 12, no bloom |
| `snowfall_hush` | existing RG8 mask (reused) | 8 | 2 | 0.3× | 2 layers, mask pass off |
| `tide_lull` | — | 5 | 2 | 0.3× | 2 lines, `valueNoise` |
| `mist_shafts` | — | 11 | 2 | 0.4× | 1 mist layer, no fine shafts |
| `jellyfish_drift` | — | ~6 + 30 `exp` | 2 | 0.45× | 3 jellies × 3 tentacles |
| `aurora_veil` | — | 19 | 1 | 0.5× | 2 curtains, no haze fbm |
| `ink_wash_hills` | — | 19 | 2 | 0.5× | 3 ridges, no mist fbm |

All eight are at or below the cost of the existing rain pane, so none of them should push the render-scale governor
(`RENDER_SCALE_STEPS`) down a step on hardware that currently holds 1.0.

---

## 5. Recommended implementation order (payoff per unit of cost)

1. **`aurora_veil`** — fragment-only, no new pass, biggest "new mood" payoff for ~19 VE; also the scene that most
   obviously needs the media-thinning discipline, so it validates the shared skeleton early.
2. **`firefly_glade`** — cheapest of all (6 VE), very high healing value, exercises the hashed-cell idiom.
3. **`mist_shafts`** — fragment-only, medium cost, strong warm mood; validates the `mist` slider as a real fog control.
4. **`snowfall_hush`** — fragment-only composite **plus a three-line engine change** to run the existing rain mask
   pass for a second scene; proves the persistent-mask reuse with zero new GPU resources.
5. **`ink_wash_hills`** — fragment-only, most distinctive look, and the best still frame; needs the additive-vs-
   multiplicative media split, which is the one genuinely new shading idea here.
6. **`tide_lull`** — cheap, but the horizon composition has to be tuned around the card; do it after the skeleton is
   proven.
7. **`jellyfish_drift`** — fragment-only but the heaviest loop structure (5 jellies × 5 tentacles); easy to get
   wrong visually, so it benefits from the tuned palette of the earlier scenes.
8. **`sakura_drift`** — highest engineering cost (new vertex + fragment program, instance budget, blend state),
   even though its runtime cost is the lowest. Do it last, reusing `pointSeedTex` and `particleFbo`.

---

## 6. Top three pitfalls an implementer will hit

1. **The scene id has to be registered in five places, and one of them is silent.**
   `RadioSceneKind` + `resolveRadioScene()` (fallback2d.ts), `valid_radio_scene()` (crates/core/src/model.rs — if
   it is missing, the Rust side silently rewrites the scene to the station default), the `index.html` preset card,
   the `i18n.ts` keys and `sceneLabelFor()` (ui.ts). On top of that, `renderFrame()`'s guard
   `scene !== 'rain_glass' && scene !== 'hearth_ember' && scene !== 'moonlit_caustics'` (engine.ts:1976) sends any
   unregistered id into the point-cloud branch, where `pointPresetIndex()` returns 0 and the new scene paints as
   `dust_particles` with no error at all. `web/tests/radio.spec.ts` also asserts the exact ordered scene list from
   the DOM, so it fails until updated.

2. **Tone-map and floor discipline is not automatic.**
   `cleanToneMap()` — the helper every existing scene ends with — **does not call `limitSaturation`** (only
   `softKneeToneMap()` does). A new scene that adds coloured light must call `limitSaturation(col, 0.74)` itself or
   it can exceed the ~0.78 HSL cap. The "never pure black" guarantee comes only from the tone map's floor, applied
   *after* `applyOpticalGlassCard`, so nothing may write `fragColor` between the card and the tone map. And the
   backdrop texture is **already** dimmed and WCAG-modulated by pass 1: dim your own additive light, but do not dim
   the backdrop sample again (moonlit/hearth currently double-dim; do not copy that).

3. **Time and audio are not always live.**
   `uTiming.x` freezes when paused-idle, frozen, reduced-motion, inactive or page-hidden, and `onRaf` then renders a
   single frame with `dt = 0` and stops the loop; the telemetry watchdog zeroes every audio field 145 ms after the
   last packet. So: every scene needs a non-audio base look (a paused stage must not go flat), phases must never be
   integrated with `dt` or scaled by audio (a phase jump is a visible pop), a persistent-mask pass with `dt = 0`
   will never heal, and the reduced-motion frame is a *still* that must look complete on its own. Pointer speed
   (`uPointer.w`) never decays and there is no leave event, so anything persistent must be gated on
   `uPointer.z > 0.5`.

*Runner-up (worth a comment in the code, not a blocker):* GLSL name collisions — the fragment shaders are assembled
by concatenating `GLSL_COMMON_HELPERS`, so a new file must not redefine `hash12`, `valueNoise`, `fbm3`,
`mediaStage`, `cleanToneMap`, `sdRoundBox`, … and must not reuse the `#define HFS` style macros of `rainGlass.ts`.

---

## 7. Considered and not selected (so they are not re-proposed later)

* **Dandelion seeds / paper lanterns / soft bokeh** — beautiful, but each is a variation on the same "sparse warm
  points" idea already covered by `firefly_glade` and `dust_particles`.
* **Pond ripples** — already owned by `moonlit_caustics` (8-slot ripple ring buffer + fluted glass).
* **Slow starfield with meteors** — overlaps `star_river` / `dust_particles`; a meteor is also a fast, high-arousal
  element.
* **Ocean caustics** — `moonlit_caustics` is literally that scene; `tide_lull` was designed to avoid the overlap.
