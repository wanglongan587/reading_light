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
 * Pass 3: Rain on glass — Glow Reading's own bead + rivulet field.
 *
 * Technique (written for this project, no third-party shader code):
 *  - glowBeads:     one jittered grid of condensation beads that swell, hold and evaporate
 *  - glowRivulets:  two scrolling layers of sliding drops. Every column cell owns one drop that
 *                   gathers, lets go (stick-slip easing) and slides, stretching as it falls and
 *                   leaving a tapered film with beads in it
 *  - glowDrops:     sums the height field, smoothsteps it, and returns the wiped trail
 *  - The refraction normal is the cheap finite-difference gradient of that height field
 *  - Fog is a mip-LOD blur of the exterior; drops and trails cut clean windows through it
 *
 * Randomness comes from an integer mix (PCG-style), so cells stay stable and well spread on
 * low-precision GPUs instead of banding the way sine hashes do.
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

// --- Glow rain: integer hash + bead / rivulet fields ------------------------

uint glowMix(uint x) {
  x ^= x >> 16;
  x *= 0x7feb352dU;
  x ^= x >> 15;
  x *= 0x846ca68bU;
  x ^= x >> 16;
  return x;
}

uint glowCell(vec2 cell, float seed) {
  ivec2 c = ivec2(floor(cell));
  uint h = glowMix(uint(c.x) * 0x9E3779B1U + glowMix(uint(c.y) * 0x85EBCA77U + uint(seed) * 0xC2B2AE3DU));
  return h;
}

float glowRand(uint h) {
  return float(h) * (1.0 / 4294967296.0);
}

vec3 glowRand3(vec2 cell, float seed) {
  uint h = glowCell(cell, seed);
  return vec3(glowRand(h), glowRand(glowMix(h + 0x68E31DA4U)), glowRand(glowMix(h + 0xB5297A4DU)));
}

// Condensation beads: swell in, hold, evaporate. One bead per jittered cell.
float glowBeads(vec2 p, float t, float seed) {
  vec2 q = p * 38.0;
  vec2 id = floor(q);
  vec2 f = fract(q) - 0.5;
  vec3 n = glowRand3(id, seed);

  vec2 c = (n.xy - 0.5) * 0.62;
  float r = mix(0.20, 0.40, n.z);
  float d = length(f - c) / r;
  float life = fract(t * (0.55 + 0.90 * n.z) + n.x);
  float fade = sin(life * 3.14159265);
  // Most beads stay faint; a few gather enough water to read as a lens.
  return HFS(1.0, 0.0, d) * fade * (0.18 + 0.82 * pow(n.y, 1.4));
}

// One layer of sliding drops. Returns vec2(dropHeight, wipedTrail).
// Cells are twice as tall as they are wide, so a drop travels a long way before it hands over.
vec2 glowRivulets(vec2 p, float t, float cols, float seed) {
  vec2 q = p * vec2(cols, cols * 0.5);
  float cx = floor(q.x);
  float fx = fract(q.x) - 0.5;

  float col = glowRand(glowCell(vec2(cx, 0.0), seed + 7.0));
  // The stream scrolls down the pane; every column runs at its own pace.
  float v = q.y + t * (0.50 + 0.75 * col) + col * 23.0;
  float cy = floor(v);
  float fy = fract(v);
  vec3 n = glowRand3(vec2(cx, cy), seed);
  // Roughly half of the cells stay dry, so the pane never looks like a grid.
  float occupied = step(0.45, glowRand(glowMix(glowCell(vec2(cx, cy), seed) + 0x51ED270BU)));

  // Stick, then slip: the bead gathers for most of its cycle and lets go at the end.
  float ph = fract(t * (0.60 + 0.65 * n.z) + n.x);
  float slip = HFS(0.50, 0.94, ph);
  slip *= slip;
  float dropV = mix(0.88, 0.10, slip);

  // Meander: the path depends on the stream coordinate, so the trail follows the drop.
  float wob = 0.085 * sin(v * 5.3 + n.y * 6.2831) + 0.040 * sin(v * 11.7 + n.x * 6.2831);
  float xoff = (n.x - 0.5) * 0.40 + wob * (0.35 + 0.65 * slip);

  float grow = HFS(0.0, 0.45, ph);
  float rx = mix(0.120, 0.200, n.y) * (0.60 + 0.40 * grow);
  float stretch = mix(1.0, 1.35, slip);
  // Cell height is 2 cell-widths on screen, so a round drop needs the vertical radius halved.
  vec2 dd = vec2((fx - xoff) / rx, (fy - dropV) * 2.0 / (rx * stretch));
  float body = HFS(1.0, 0.30, length(dd));

  // Film left behind: tapers upward, thins with age, never crosses the cell top.
  float above = fy - dropV;
  float trailLen = min(0.05 + slip * 0.80, 1.0 - dropV);
  float fadeUp = 1.0 - HFS(0.0, trailLen, above);
  float tw = rx * 0.38 * (0.35 + 0.65 * fadeUp);
  float inTrail = step(0.0, above) * fadeUp * (1.0 - HFS(0.86, 1.0, fy));
  float trail = HFS(tw, tw * 0.30, abs(fx - xoff)) * inTrail;

  // Beads stranded inside the film.
  float by = fract(v * 4.0 + n.y * 3.0) - 0.5;
  float beadR = max(tw * 0.75, 0.008);
  float beads = HFS(1.0, 0.0, length(vec2(fx - xoff, by * 0.5)) / beadR) * inTrail;

  float life = HFS(0.0, 0.08, ph) * (1.0 - HFS(0.90, 1.0, ph)) * occupied;
  float h = max(body, beads * 0.40) * life;
  return vec2(h, max(trail * 0.85, beads * 0.70) * life);
}

// Returns vec2(dropHeight, wipedTrail)
vec2 glowDrops(vec2 p, float t, float l0, float l1, float l2) {
  float s = glowBeads(p, t, 1.0) * l0;
  vec2 m1 = glowRivulets(p, t, 13.0, 3.0) * l1;
  vec2 m2 = glowRivulets(p * 1.85 + vec2(0.37, 0.11), t, 13.0, 5.0) * l2;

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

  // The pane's own clock runs at 0.2x so drops linger, gather, then slide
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

  vec2 c = glowDrops(p, t, l0, l1, l2);
  // The gradient only exists on water: bare glass skips the two extra field evaluations
  vec2 g = vec2(0.0);
  if (c.x > 0.0005) {
    // 2px step keeps the normal smooth at the drop rim (normalised to the classic 0.001 units)
    const float e = 0.002;
    float cx = glowDrops(p + vec2(e, 0.0), t, l0, l1, l2).x;
    float cy = glowDrops(p + vec2(0.0, e), t, l0, l1, l2).x;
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
