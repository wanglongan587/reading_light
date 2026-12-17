import {
  GLSL_COMMON_HELPERS,
  GLSL_HEADER,
  GLSL_RADIO_UBO,
} from './common';

/**
 * Pass 1b: Half-resolution RG8 Ping-Pong persistent wipe mask.
 * R = user wipe clarity (finger clears the fog and flattens drops)
 * G = wetness pushed aside along the wipe rim (thin meniscus sheen)
 * mask = max(prev * exp(-dt / uFogHealSec), curStroke)
 */
export const RAIN_MASK_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uPrevMaskTex;
uniform vec4 uPrevPointer; // prevPx, prevPy, hasPrev, seedOffset
in vec2 vUv;
out vec4 fragColor;

// Distance from point p to segment [a, b] in aspect-corrected space
float sdSegment(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a;
  vec2 ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 prev = texture(uPrevMaskTex, vUv).rg;

  float dt = (uTiming.w > 0.5) ? 0.0 : clamp(uTiming.z, 0.0, 0.1);
  float healSec = clamp(uLampPrimary.w, 6.0, 14.0);
  vec2 decayed = prev * vec2(exp(-dt / healSec), exp(-dt / (healSec * 0.6)));

  float curWipe = 0.0;
  float curWet = 0.0;

  // Pointer wipe stroke (aspect-corrected capsule brush)
  if (uPointer.z > 0.5) {
    vec2 p = vec2(vUv.x * aspect, vUv.y);
    vec2 cur = vec2(uPointer.x * aspect, uPointer.y);
    vec2 prv = (uPrevPointer.z > 0.5)
      ? vec2(uPrevPointer.x * aspect, uPrevPointer.y)
      : cur;

    float d = sdSegment(p, prv, cur);
    float speedBoost = clamp(uPointer.w * 0.012, 0.0, 0.022);
    float brushR = 0.060 + speedBoost;
    curWipe = smoothstep(brushR, brushR * 0.30, d);
    // Wet rim pushed aside by the finger
    float rim = smoothstep(brushR * 1.30, brushR * 0.92, d) * (1.0 - smoothstep(brushR * 0.80, brushR * 0.40, d));
    curWet = rim * 0.85;
  }

  fragColor = vec4(clamp(max(decayed, vec2(curWipe, curWet)), 0.0, 1.0), 0.0, 1.0);
}
`;

/**
 * Pass 3: Rain on glass, ported from the Shadertoy classic "Heartfelt" (BigWings).
 *
 * Technique (unchanged in spirit, re-hosted on the Radio stage):
 *  - hfStaticDrops: 40x40 hashed grid of lingering beads that fade in and out
 *  - hfDropLayer:   two scrolling layers of sliding drops; each drop lingers, gathers,
 *                   then slides (Saw timing), leaving a tapered wiped trail and beads
 *  - hfDrops:       sums the height field, smoothsteps it, and returns the wiped trail
 *  - The refraction normal is the cheap finite-difference gradient of that height field
 *  - Fog is a mip-LOD blur of the exterior; drops and trails cut clean windows through it
 *
 * Stage integration: persistent RG8 wipe mask, interior lamp glint, optical lyric card.
 */
export const RAIN_GLASS_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uBackdropTex;
uniform sampler2D uMaskTex;

in vec2 vUv;
out vec4 fragColor;

#define HFS(a, b, t) smoothstep(a, b, t)

// --- Heartfelt hash helpers -------------------------------------------------

vec3 hfN13(float p) {
  vec3 p3 = fract(vec3(p) * vec3(0.1031, 0.11369, 0.13787));
  p3 += dot(p3, p3.yzx + 19.19);
  return fract(vec3((p3.x + p3.y) * p3.z, (p3.x + p3.z) * p3.y, (p3.y + p3.z) * p3.x));
}

float hfN(float t) {
  return fract(sin(t * 12345.564) * 7658.76);
}

// Window that is ~1 for t in [b, 1-b] with soft edges (drop linger / slide timing)
float hfSaw(float b, float t) {
  return HFS(0.0, b, t) * HFS(1.0, b, t);
}

// --- Heartfelt drop fields --------------------------------------------------

// One layer of sliding drops. Returns vec2(dropHeight, wipedTrail).
vec2 hfDropLayer(vec2 uv, float t) {
  vec2 UV = uv;

  uv.y += t * 0.75;
  vec2 a = vec2(6.0, 3.0);
  vec2 grid = a * 2.0;
  vec2 id = floor(uv * grid);

  float colShift = hfN(id.x);
  uv.y += colShift;

  id = floor(uv * grid);
  vec3 n = hfN13(id.x * 35.2 + id.y * 2376.1);
  vec2 st = fract(uv * grid) - vec2(0.5, 0.0);

  float x = n.x - 0.5;

  // Sinuous column path
  float y = UV.y * 20.0;
  float wiggle = sin(y + sin(y));
  x += wiggle * (0.5 - abs(x)) * (n.z - 0.5);
  x *= 0.7;

  // Linger, then slide
  float ti = fract(t + n.z);
  y = (hfSaw(0.85, ti) - 0.5) * 0.9 + 0.5;
  vec2 p = vec2(x, y);

  float d = length((st - p) * a.yx);
  float mainDrop = HFS(0.4, 0.0, d);

  // Tapered trail above the drop
  float r = sqrt(HFS(1.0, y, st.y));
  float cd = abs(st.x - x);
  float trail = HFS(0.23 * r, 0.15 * r * r, cd);
  float trailFront = HFS(-0.02, 0.02, st.y - y);
  trail *= trailFront * r * r;

  // Beads left behind inside the trail
  y = fract(UV.y * 10.0) + (st.y - 0.5);
  float dd = length(st - vec2(x, y));
  float droplets = HFS(0.3, 0.0, dd);
  float m = mainDrop + droplets * r * trailFront;

  return vec2(m, trail);
}

// Lingering beads: fade in, hold, fade out
float hfStaticDrops(vec2 uv, float t) {
  uv *= 40.0;

  vec2 id = floor(uv);
  uv = fract(uv) - 0.5;
  vec3 n = hfN13(id.x * 107.45 + id.y * 3543.654);
  vec2 p = (n.xy - 0.5) * 0.7;
  float d = length(uv - p);

  float fade = hfSaw(0.025, fract(t + n.z));
  float c = HFS(0.3, 0.0, d) * fract(n.z * 10.0) * fade;
  return c;
}

// Returns vec2(dropHeight, wipedTrail)
vec2 hfDrops(vec2 uv, float t, float l0, float l1, float l2) {
  float s = hfStaticDrops(uv, t) * l0;
  vec2 m1 = hfDropLayer(uv, t) * l1;
  vec2 m2 = hfDropLayer(uv * 1.85, t) * l2;

  float c = HFS(0.3, 1.0, s + m1.x + m2.x);
  float trail = max(m1.y * l1, m2.y * l2);
  return vec2(c, trail);
}

// Mip blur of the exterior. A 4-tap rotated grid hides the boxy look of a single trilinear
// tap; near-sharp glass (lod < 0.35) only needs one tap.
vec3 fogSample(vec2 uv, float lod) {
  if (lod < 0.35) {
    return textureLod(uBackdropTex, uv, lod).rgb;
  }
  vec2 texel = exp2(lod) / vec2(textureSize(uBackdropTex, 0));
  vec3 c = textureLod(uBackdropTex, uv + texel * vec2(0.62, 0.22), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(-0.22, 0.62), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(-0.62, -0.22), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(0.22, -0.62), lod).rgb;
  return c * 0.25;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  float minDim = min(aspect, 1.0);
  // Aspect-corrected coordinates in screen-height units (drops keep their size on any pane)
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0) / minDim;

  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float onset = uAudioB.x;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);

  // Persistent RG8 wipe mask (R = clarity, G = wet rim)
  vec2 mask = texture(uMaskTex, vUv).rg;
  float wipe = clamp(mask.r, 0.0, 1.0);
  float wet = clamp(mask.g, 0.0, 1.0);

  // Heartfelt runs its clock at 0.2x so drops linger, gather, then slide
  float t = uTiming.x * 0.2;

  // Rain amount: slider first, audio only nudges it (WCAG 2.3.1: no flashing)
  float media = mediaStage();
  float rainAmount = clamp(intensity + (bass * 0.05 + onset * 0.04) * reactivity, 0.0, 1.0);
  // Effect-forward: the pane is the hero. A real picture yields (dims + fogs) instead of the
  // rain thinning out, which is what made the stage read as a flat photo with a few specks.
  rainAmount *= mix(1.0, 0.92, media);
  float l0 = HFS(-0.5, 1.0, rainAmount) * 2.0;
  float l1 = HFS(0.25, 0.75, rainAmount);
  float l2 = HFS(0.0, 0.5, rainAmount);

  vec2 c = hfDrops(p, t, l0, l1, l2);
  // The gradient only exists on water: bare glass skips the two extra field evaluations
  vec2 g = vec2(0.0);
  if (c.x > 0.0005) {
    // 2px step keeps the normal smooth at the drop rim (normalised to the classic 0.001 units)
    const float e = 0.002;
    float cx = hfDrops(p + vec2(e, 0.0), t, l0, l1, l2).x;
    float cy = hfDrops(p + vec2(0.0, e), t, l0, l1, l2).x;
    g = vec2(cx - c.x, cy - c.x) * (0.001 / e);
  }

  // Wiping the pane flattens the water film
  float dropFade = 1.0 - wipe * 0.92;
  float h = c.x * dropFade;
  float trail = c.y * (1.0 - wipe * 0.55);
  g *= dropFade;

  // --- Refraction: cheap finite-difference normal of the height field ---
  float distortion = mix(0.06, 0.62, refraction);
  vec2 offs = g * distortion * minDim / vec2(aspect, 1.0);
  vec2 uvR = clamp(vUv + offs, vec2(0.002), vec2(0.998));

  // --- Fog: mip-LOD blur of the exterior, cut clean by drops, trails and wipes ---
  float fogBase = clamp(mist * (1.0 - 0.16 * breath), 0.0, 1.0) * mix(1.0, 0.80, media);
  float trailClear = trail * trail * 0.72;
  float clear = clamp(max(max(h, trailClear), wipe), 0.0, 1.0);
  float fog = fogBase * (1.0 - clear);

  // A drop minifies the scene ~10-100x at its rim: sample it through the mip chain so the
  // refracted image stays smooth instead of aliasing into a sawtooth outline
  float band = 4.0 * h * (1.0 - h);
  float inDrop = HFS(0.0, 0.06, h);
  float lod = mix(fog * 5.6, 0.7 + 2.3 * band, inDrop);
  vec3 col = fogSample(uvR, lod);
  // The artwork yields to the pane: the water relief needs a calmer, darker exterior to read.
  col *= mix(1.0, 0.74, media);

  // Condensation scatters a little of the exterior light; wiping the pane removes it.
  // Quadratic in the fog amount so the default pane stays clean and heavy steam reads clearly.
  col = mix(col, col * 1.10 + 0.022, fog * fog * mix(1.0, 0.80, media));

  // --- Water-drop relief: thin dark meniscus, caustic crescent, pinpoint lamp glint ---
  // Low-amplitude film (faint trail beads) gets almost no relief, so the pane stays clean
  float strength = HFS(0.0, 0.55, h);
  float rim = HFS(0.0, 0.32, h) * HFS(0.78, 0.32, h) * strength;
  vec2 gdir = g / max(length(g), 1e-5);
  float towardLight = -dot(gdir, vec2(-0.55, 0.835));
  col *= 1.0 - rim * (0.22 + 0.16 * max(towardLight, 0.0)) * mix(1.0, 0.85, media);
  col *= 1.0 + 0.06 * h;
  vec3 glint = mix(uLampCore.rgb, vec3(1.0), 0.30);
  col += glint * rim * pow(max(-towardLight, 0.0), 2.0) * 0.15;
  col += glint * pow(max(towardLight, 0.0), 10.0) * HFS(0.45, 0.80, h) * strength * 0.30;
  col += glint * wet * 0.045;

  // Soft optical vignette (no frame bars, no flat veil)
  col *= mix(0.84, 1.0, smoothstep(1.35, 0.40, length(p)));

  // Central optical frosted glass lyric card (uTextRect)
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;
