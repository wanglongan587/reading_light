import {
  GLSL_COMMON_HELPERS,
  GLSL_HEADER,
  GLSL_RADIO_UBO,
} from './common';

/**
 * Point cloud stage (Mineradio-inspired design language, independent implementation).
 *
 * One instanced quad cloud (36,864 points, additive, 1-3px) morphs between presets:
 *   0 star_dust        sparse twinkling field with one slow dust current
 *   1 cover_mosaic     the backdrop image rebuilt as a fine point mosaic
 *   2 star_river       five flowing lanes + a sparse upper field
 *   3 eclipse_halo     eight tilted orbital rings, bass-driven radius
 *   4 neon_drizzle     chromatic rain streaks
 *   5 prism_flock      folded wings migrating in flocks
 *   6 abyssal_bloom    petal bowl with bioluminescent edge
 *   7 sonic_topography 24-band audio terrain
 *   8 vinyl_orbit      turntable: grooves, bow-tie sheen, label, tonearm
 *   9 tunnel_drum      rings flying past the listener (drum / tunnel)
 *  10 planet           lit gas giant with a gapped ring
 *
 * Everything is driven by the Radio UBO (audio bands, breath, pointer, sliders).
 * NO gl.POINTS: 6-vertex quads per instance, premultiplied additive blend.
 */

export const POINT_SEED_TEX_WIDTH = 256;
export const POINT_SEED_TEX_HEIGHT = 144;
export const POINT_DEFAULT_COUNT = POINT_SEED_TEX_WIDTH * POINT_SEED_TEX_HEIGHT; // 36,864

export const POINT_PRESETS = [
  'star_dust',
  'cover_mosaic',
  'star_river',
  'eclipse_halo',
  'neon_drizzle',
  'prism_flock',
  'abyssal_bloom',
  'sonic_topography',
  'vinyl_orbit',
  'tunnel_drum',
  'planet',
] as const;

export type PointPreset = (typeof POINT_PRESETS)[number];

export function pointPresetIndex(preset: string): number {
  const idx = (POINT_PRESETS as readonly string[]).indexOf(preset);
  return idx < 0 ? 0 : idx;
}

/**
 * Deterministic seed texture:
 * R,G = R2 low-discrepancy (u, v)  -> lattice-free field distribution
 * B   = depth [0..1]               -> 0 near, 1 far
 * A   = random seed [0..1]
 */
export function createPointSeedData(
  width = POINT_SEED_TEX_WIDTH,
  height = POINT_SEED_TEX_HEIGHT
): Float32Array {
  const count = width * height;
  const data = new Float32Array(count * 4);
  let state = 0x2f6e2b1;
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
    const u = (0.5 + i * a1 + (nextRand() - 0.5) * 0.02) % 1.0;
    const v = (0.5 + i * a2 + (nextRand() - 0.5) * 0.02) % 1.0;
    data[idx] = u < 0 ? u + 1.0 : u;
    data[idx + 1] = v < 0 ? v + 1.0 : v;
    data[idx + 2] = nextRand();
    data[idx + 3] = nextRand();
  }
  return data;
}

export const POINT_CLOUD_VERT_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}

uniform sampler2D uParticleSeedTex;
uniform sampler2D uBackdropTex;
uniform int uSeedTexWidth;
uniform int uStride; // draw every n-th seed (low-spec path keeps the cloud evenly spread)
uniform int uPreset;
uniform int uPrevPreset;
uniform float uMorph; // 0 = settled on uPreset, >0 = morphing from uPrevPreset

out vec2 vQuadUv;
out vec4 vColor;

const float PI = 3.14159265359;

float hash11(float n) {
  return fract(sin(n) * 43758.5453123);
}

float twinkle(float t, float seed, float rate) {
  return pow(0.5 + 0.5 * sin(t * rate + seed * 6.2831853), 6.0);
}

struct Stage {
  float aspect;
  float t;
  float intensity;
  float mist;
  float refraction;
  float reactivity;
  float bass;
  float mid;
  float treble;
  float beat;
  float breath;
  vec2 pointer; // stage space, origin at centre
  vec3 lampPrimary;
  vec3 lampCore;
};

Stage gStage;

vec2 rot2(vec2 p, float a) {
  float c = cos(a);
  float s = sin(a);
  return vec2(p.x * c - p.y * s, p.x * s + p.y * c);
}

// ---------------------------------------------------------------------------
// Preset shapes. Output: pos (x in [-aspect/2, aspect/2], y in [-0.5, 0.5], z >= 0 depth)
//
// Side-placed shapes (vinyl, planet) park themselves left of the lyric card so the focal
// part is never hidden behind it, and clamp to the frame so nothing is cut off.
// ---------------------------------------------------------------------------

float cardLeftEdge() {
  return uTextRect.z > 0.002 ? (uTextRect.x - 0.5) * gStage.aspect : 0.0;
}

float cardCenterY() {
  return uTextRect.z > 0.002 ? (uTextRect.y + uTextRect.w * 0.5 - 0.5) : -0.02;
}

void shapeStarDust(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float depth = seed.z;
  float rnd = seed.w;
  float rnd2 = hash11(rnd * 91.7 + 3.1);

  // One slow dust current: a drifting band where the field is denser (the rest stays sparse)
  float drift = gStage.t * 0.011;
  float cx = fract(seed.x + drift * (0.55 + 0.45 * (1.0 - depth))) - 0.5;
  float cy = seed.y - 0.5;
  float bandY = -0.10 + sin(cx * 2.6 + gStage.t * 0.07) * 0.085 + sin(cx * 5.3 - gStage.t * 0.05) * 0.03;
  float current = exp(-pow((cy - bandY) / (0.085 + 0.05 * depth), 2.0));
  float lit = step(rnd2, 0.12 + gStage.intensity * 0.18 + current * 0.55);

  pos = vec3(
    cx * gStage.aspect * 1.12 + sin(gStage.t * 0.05 + rnd * 20.0) * 0.018 * (1.0 - depth),
    cy * 1.12 + cos(gStage.t * 0.04 + rnd * 17.0) * 0.018 * (1.0 - depth),
    depth * 0.9
  );
  float tw = twinkle(gStage.t, rnd, 0.5 + rnd2 * 1.4 + gStage.treble * 1.2 * gStage.reactivity);
  alpha = lit * (0.30 + 0.70 * tw) * (0.75 + 0.25 * (1.0 - depth)) * (0.80 + 0.20 * current);
  sizePx = mix(1.6, 3.0, pow(rnd2, 2.8)) * (1.0 + gStage.bass * 0.30 * gStage.reactivity);
  col = mix(gStage.lampCore, vec3(1.0), 0.55 + 0.35 * rnd);
  col = mix(col, gStage.lampPrimary, 0.18 * rnd2 + 0.12 * current);
}

void shapeCoverMosaic(vec4 seed, vec2 gridUv, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  vec3 src = textureLod(uBackdropTex, clamp(gridUv, 0.004, 0.996), 1.5).rgb;
  float luma = dot(src, vec3(0.2126, 0.7152, 0.0722));
  float rnd = seed.w;
  float wave = 0.0035 * (1.0 + gStage.bass * 2.2 * gStage.reactivity);
  pos = vec3(
    (gridUv.x - 0.5) * gStage.aspect + sin(gStage.t * 0.30 + gridUv.y * 6.0) * wave,
    (gridUv.y - 0.5) + cos(gStage.t * 0.25 + gridUv.x * 6.0) * wave,
    (1.0 - luma) * 0.22
  );
  col = src * 1.18 + gStage.lampPrimary * 0.035;
  alpha = (0.62 + 0.38 * luma) * (0.75 + 0.25 * gStage.intensity);
  sizePx = 2.1 + luma * 1.2 + gStage.mist * 0.6;
  col *= 0.92 + 0.08 * sin(gStage.t * 0.8 + rnd * 40.0);
}

void shapeStarRiver(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float lane = floor(seed.y * 6.0);
  float laneLocal = fract(seed.y * 6.0);
  float rnd = seed.w;
  float h1 = hash11(rnd * 1.71 + 0.3);
  float h2 = hash11(rnd * 2.13 + 1.7);
  float h3 = hash11(rnd * 5.10 + 4.2);
  float h4 = hash11(rnd * 9.00 + 7.9);
  float W = gStage.aspect * 1.02;
  float H = 0.46;

  if (lane < 5.0) {
    float speed = 0.026 + h1 * 0.050 + lane * 0.005;
    float flow = fract(h2 + gStage.t * speed);
    // One shared curve per lane keeps the five currents readable as ribbons, not haze
    float lanePhase = lane * 1.31 + h3 * 0.42;
    float curve = sin(flow * 6.2831853 * (0.90 + lane * 0.07) + lanePhase + gStage.t * 0.22);
    float sway = sin(flow * 6.2831853 * 2.0 + lanePhase * 1.7 - gStage.t * 0.13) * 0.22;
    float x = (flow - 0.5) * W * (1.08 + h1 * 0.18);
    float y = (lane - 2.0) * H * 0.215
            + (curve + sway) * H * (0.085 + lane * 0.012)
            + (laneLocal - 0.5) * H * 0.058
            + (h4 - 0.5) * H * 0.020
            - 0.13;
    float edge = smoothstep(0.0, 0.18, flow) * (1.0 - smoothstep(0.82, 1.0, flow));
    float tw = twinkle(gStage.t, rnd, 0.9 + h4 * 0.7);
    pos = vec3(x, y, 0.10 + h3 * 0.5);
    alpha = edge * (0.34 + 0.66 * tw + gStage.treble * 0.10 * gStage.reactivity) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.6 + h4 * 1.3 + tw * 0.7 + gStage.bass * 0.5 * gStage.reactivity;
    vec3 colA = mix(gStage.lampPrimary, vec3(0.62, 0.86, 1.0), 0.35);
    vec3 colB = mix(gStage.lampCore, vec3(1.0), 0.5);
    col = mix(colA, colB, clamp(lane * 0.11 + tw * 0.42 + 0.12, 0.0, 1.0));
  } else {
    // Sparse upper field
    float tw = twinkle(gStage.t, rnd, 0.4 + h1 * 0.9);
    float dust = step(h2, 0.30 + 0.40 * gStage.intensity);
    pos = vec3(
      (seed.x - 0.5) * gStage.aspect * 1.15 + sin(gStage.t * 0.03 + rnd * 9.0) * 0.02,
      0.08 + seed.y * 0.46 + cos(gStage.t * 0.025 + rnd * 7.0) * 0.012,
      0.35 + h3 * 0.55
    );
    alpha = dust * (0.22 + 0.62 * tw);
    sizePx = 1.6 + h4 * 1.4;
    col = mix(gStage.lampCore, vec3(0.90, 0.96, 1.0), 0.6);
  }
}

void shapeEclipseHalo(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float ringIndex = floor(seed.y * 8.0);
  float ringLocal = fract(seed.y * 8.0);
  float ringN = (ringIndex + 0.5) / 8.0;
  float ringSeed = hash11(ringIndex * 19.73 + 2.1);
  float rnd = seed.w;
  float theta = seed.x * 2.0 * PI + ringIndex * 0.47 + gStage.t * (0.035 + ringN * 0.026);
  float drive = smoothstep(0.06, 0.76, gStage.bass) * 0.17 + gStage.beat * 0.08;
  float ridge = exp(-pow((ringLocal - 0.5) / (0.17 + ringSeed * 0.045), 2.0));
  float radius = (0.92 + ringN * 3.18 + (ringLocal - 0.5) * 0.24 + drive * (0.18 + ringN * 0.34)) * 0.112;
  float eccentric = 0.49 + ringN * 0.20;
  float xh = cos(theta) * radius * (1.18 + ringN * 0.10);
  float yh = sin(theta) * radius * eccentric;
  float zh = (ringN - 0.5) * 1.34 + sin(theta * 2.0 + ringSeed * 6.0) * (0.10 + ringN * 0.09);
  float tilt = -0.34 + ringN * 0.72;
  float ct = cos(tilt);
  float st = sin(tilt);
  vec3 p3 = vec3(xh, yh * ct - zh * st, yh * st + zh * ct);
  pos = vec3(p3.x, p3.y + 0.02, 0.28 + p3.z * 0.16);

  vec3 coldRim = vec3(0.48, 0.82, 1.0);
  vec3 antiqueGold = vec3(0.93, 0.72, 0.38);
  vec3 halo = mix(coldRim, antiqueGold, smoothstep(0.18, 0.84, ringN + sin(theta) * 0.08));
  halo = mix(halo, vec3(0.98, 0.96, 0.88), ridge * (0.28 + gStage.treble * 0.18));
  col = halo;
  float corona = pow(0.5 + 0.5 * sin(theta * (13.0 + ringIndex) - gStage.t * 0.52 + ringSeed * 9.0), 8.0);
  alpha = (0.22 + ridge * 0.78 + corona * (0.10 + gStage.treble * 0.18))
        * smoothstep(0.02, 0.14, seed.y) * (1.0 - smoothstep(0.93, 1.0, seed.y))
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.7 + ridge * 0.9 + corona * 0.5 + gStage.bass * 0.4 * gStage.reactivity;
  col *= 0.9 + 0.1 * sin(gStage.t * 1.3 + rnd * 30.0);
}

void shapeNeonDrizzle(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float column = floor(seed.x * 52.0);
  float columnN = (column + 0.5) / 52.0;
  float rnd = seed.w;
  float columnSeed = hash11(column * 7.31 + 0.9);
  float streakId = floor(seed.y * 29.0);
  float streakLocal = fract(seed.y * 29.0);
  float streakSeed = hash11(streakId * 13.7 + column * 3.3);
  float speed = 0.20 + columnSeed * 0.38 + streakSeed * 0.12;
  float fall = fract(streakSeed + gStage.t * speed * 0.42);
  float streakLen = 0.045 + columnSeed * 0.075;
  float sway = sin(fall * 9.0 + column * 1.7) * 0.006;

  pos = vec3(
    (columnN - 0.5) * gStage.aspect * 1.04 + sway,
    0.60 - fall * 1.20 + streakLocal * streakLen,
    0.12 + columnSeed * 0.6
  );

  vec3 neonA = vec3(0.20, 0.88, 1.0);
  vec3 neonB = vec3(1.0, 0.26, 0.63);
  vec3 neonC = vec3(1.0, 0.72, 0.30);
  vec3 rainColor = mix(neonA, neonB, smoothstep(0.18, 0.78, streakSeed));
  rainColor = mix(rainColor, neonC, smoothstep(0.84, 0.99, streakSeed));
  col = rainColor;
  float head = 1.0 - streakLocal; // head is the leading (lowest) end
  float tailFade = smoothstep(1.0, 0.0, streakLocal);
  float tw = twinkle(gStage.t, rnd, 1.2 + streakSeed * 1.6);
  alpha = tailFade * (0.26 + 0.58 * head * head + 0.20 * tw + gStage.beat * 0.25 * gStage.reactivity)
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + head * 1.4 + gStage.treble * 0.5 * gStage.reactivity;
}

void shapePrismFlock(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float flockIndex = floor(seed.y * 12.0);
  float flockSeed = hash11(flockIndex * 23.73 + 4.0);
  float rnd = seed.w;
  float gx = mod(flockIndex, 4.0) - 1.5;
  float gy = floor(flockIndex / 4.0) - 1.0;
  float migrate = gStage.t * (0.018 + flockSeed * 0.018);
  vec2 flockCenter = vec2(
    gx * 2.42 + sin(migrate + flockSeed * 8.0) * 0.48,
    gy * 2.10 + cos(migrate * 0.83 + flockSeed * 9.0) * 0.36
  ) * 0.20;

  float wingSide = seed.x < 0.5 ? -1.0 : 1.0;
  float wingX = abs(fract(seed.x * 2.0) - 0.5) * 2.0; // 0 body -> 1 tip
  float wingRow = fract(seed.y * 12.0);
  float flap = sin(gStage.t * (0.72 + flockSeed * 0.35) + flockIndex * 1.7)
             * (0.34 + gStage.mid * 0.42 * gStage.reactivity + gStage.beat * 0.16);
  // Folded wing: a swept triangle whose dihedral angle follows the flap
  vec2 wing = vec2(
    wingSide * wingX * (0.90 + 0.10 * wingRow),
    wingX * (0.28 + flap * 0.55) * (1.0 - wingRow * 0.85) - wingRow * 0.10
  );
  float heading = -0.20 + (flockSeed - 0.5) * 0.70;
  vec2 folded = rot2(wing, heading) * 0.165;
  pos = vec3(flockCenter + folded, 0.20 + flockSeed * 0.35 + (rnd - 0.5) * 0.05);

  vec3 prismLeft = vec3(0.42, 0.94, 0.82);
  vec3 prismRight = vec3(0.96, 0.62, 0.92);
  vec3 prism = mix(prismLeft, prismRight, smoothstep(-0.8, 0.8, wing.x / 0.115));
  prism = mix(prism, vec3(1.0, 0.91, 0.64), smoothstep(0.72, 1.0, wingX));
  col = prism;
  float wingMask = smoothstep(0.05, 0.35, wingX) * (1.0 - smoothstep(0.75, 1.0, wingRow));
  float tw = twinkle(gStage.t, rnd, 0.8 + flockSeed);
  alpha = (0.30 + 0.62 * wingMask + 0.18 * tw) * (0.60 + 0.40 * gStage.intensity);
  sizePx = 1.6 + wingMask * 0.9 + gStage.treble * 0.5 * gStage.reactivity;
}

void shapeAbyssalBloom(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float r = pow(seed.y, 0.72);
  float rnd = seed.w;
  float theta = seed.x * 2.0 * PI + r * 0.72 + gStage.t * 0.018;
  float petalWave = 0.5 + 0.5 * cos(theta * 9.0 - r * 3.8);
  float drive = smoothstep(0.06, 0.74, gStage.bass) * 0.26 + gStage.beat * 0.10;
  float radius = r * (3.30 + drive) * (0.78 + petalWave * 0.34) * 0.118;
  float petalFold = sin(theta * 9.0 - r * 5.4 + gStage.t * 0.13);
  float bowl = (1.0 - r) * 1.12 - r * r * 0.52;
  float z = bowl + petalFold * (0.13 + r * 0.47) + sin(theta * 3.0 + gStage.t * 0.07) * 0.08;
  float tilt = -0.30;
  float cb = cos(tilt);
  float sb = sin(tilt);
  float px = cos(theta) * radius;
  float py = sin(theta) * radius * 0.82;
  pos = vec3(px, py * cb - z * sb * 0.085 - 0.02, 0.25 + (py * sb + z * cb) * 0.14);

  vec3 abyss = vec3(0.05, 0.20, 0.34);
  vec3 violet = vec3(0.42, 0.36, 0.92);
  vec3 pearl = vec3(0.86, 0.97, 0.95);
  vec3 bloomColor = mix(abyss, violet, smoothstep(0.18, 0.88, r + petalWave * 0.10));
  float luminousEdge = smoothstep(0.64, 0.98, r) * (0.55 + petalWave * 0.45);
  bloomColor = mix(bloomColor, pearl, luminousEdge * (0.55 + gStage.treble * 0.25));
  col = bloomColor;
  float filament = pow(0.5 + 0.5 * sin(theta * 18.0 + r * 19.0 - gStage.t * 0.26), 7.0);
  alpha = (0.30 + petalWave * 0.40 + filament * 0.34 + luminousEdge * 0.42)
        * smoothstep(0.01, 0.10, r)
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + luminousEdge * 0.9 + filament * 0.5 + gStage.bass * 0.4 * gStage.reactivity;
  col *= 0.9 + 0.1 * sin(gStage.t * 1.1 + rnd * 30.0);
}

void shapeSonicTopography(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float row = seed.y;           // 0 near -> 1 far
  float rnd = seed.w;
  int bandIdx = clamp(int(seed.x * 23.99), 0, 23);
  float energy = getBand(bandIdx) * gStage.reactivity;
  float ripple = sin(seed.x * 46.0 + gStage.t * 1.4 + row * 7.0) * 0.004;
  float height = (energy * 0.34 + ripple) * (1.0 - row * 0.55);
  float persp = 1.0 - row * 0.46;
  pos = vec3(
    (seed.x - 0.5) * gStage.aspect * 1.70 * persp,
    -0.36 + row * 0.44 + height,
    row * 0.85
  );
  vec3 base = vec3(0.05, 0.08, 0.14);
  vec3 cool = vec3(0.05, 0.48, 1.0);
  vec3 warm = vec3(1.0, 0.30, 0.14);
  col = mix(base, cool, smoothstep(0.0, 0.35, energy));
  col = mix(col, warm, smoothstep(0.35, 0.95, energy));
  float tw = twinkle(gStage.t, rnd, 0.7 + rnd);
  alpha = (0.38 + energy * 0.62 + tw * 0.10) * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + energy * 1.8 + gStage.beat * 0.4;
}

// Turntable: fine concentric grooves with the classic bow-tie sheen, a warm label and a
// tonearm line. The bass sends one thin ring outward through the grooves.
void shapeVinylOrbit(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float rnd = seed.w;
  float h1 = hash11(rnd * 3.31 + 0.7);
  float h2 = hash11(rnd * 7.77 + 2.9);
  float spin = gStage.t * (0.26 + 0.12 * gStage.bass * gStage.reactivity);
  float tilt = -0.22;
  float squash = 0.44;
  float R = 0.30;
  float k = R / 0.405;
  vec2 center = vec2(
    max(cardLeftEdge() - R * 0.80, -0.5 * gStage.aspect + R + 0.02),
    cardCenterY() - 0.035
  );

  if (seed.y < 0.045) {
    // Tonearm: pivot (upper right of the platter) -> head resting on the outer groove
    float s = seed.x;
    vec2 pivot = center + vec2(0.335, 0.205);
    vec2 head = center + vec2(R * 0.86, R * 0.13);
    vec2 arm = mix(pivot, head, s) + (vec2(h1, h2) - 0.5) * 0.0028;
    float headGlow = smoothstep(0.90, 1.0, s);
    pos = vec3(arm.x, arm.y, 0.05);
    col = mix(vec3(0.94, 0.96, 1.0), gStage.lampCore.rgb, 0.40);
    alpha = (0.34 + 0.34 * headGlow + gStage.treble * 0.22 * gStage.reactivity * headGlow) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.7 + headGlow * 1.4;
    return;
  }

  float theta = seed.x * 2.0 * PI + spin;
  float radius;
  float sheen = pow(abs(cos(theta - 0.95)), 4.0);
  float pulseR = fract(gStage.t * 0.42) * 0.46;
  if (seed.y < 0.27) {
    // Label: area-uniform disc around the spindle, printed rings make the spin readable
    float u = (seed.y - 0.045) / 0.225;
    radius = sqrt(mix(0.0004, 0.0156, u)) * k;
    float print = 0.5 + 0.5 * sin(radius * 620.0 + sin(theta * 3.0) * 1.6);
    col = mix(gStage.lampPrimary, gStage.lampCore, 0.25 + 0.55 * print);
    alpha = (0.38 + 0.46 * print) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.7 + print * 0.6;
  } else if (seed.y < 0.975) {
    // Grooves: 46 rings split into three tracks by two silent bands
    float g = floor((seed.y - 0.27) / 0.705 * 46.0);
    radius = (mix(0.142, 0.405, (g + 0.5) / 46.0) + (h1 - 0.5) * 0.0016) * k;
    float gr = radius / k;
    float gap = step(0.214, gr) * step(gr, 0.226) + step(0.306, gr) * step(gr, 0.318);
    float pulse = exp(-pow((gr - pulseR) / 0.016, 2.0)) * gStage.bass * gStage.reactivity;
    float dust = 0.80 + 0.20 * sin(theta * 7.0 + g * 1.7 + rnd * 0.6);
    col = mix(vec3(0.60, 0.66, 0.78), gStage.lampCore.rgb, 0.30 + 0.50 * sheen);
    col = mix(col, vec3(1.0), pulse * 0.55);
    alpha = (0.22 + 0.70 * sheen + pulse * 0.50) * dust * (1.0 - gap)
          * (0.55 + 0.45 * gStage.intensity);
    sizePx = 1.6 + sheen * 0.9 + pulse * 0.7;
  } else {
    // Outer rim
    radius = (0.409 + h2 * 0.004) * k;
    col = mix(vec3(0.74, 0.80, 0.90), vec3(1.0), 0.35 * sheen);
    alpha = (0.34 + 0.50 * sheen) * (0.55 + 0.45 * gStage.intensity);
    sizePx = 1.8 + sheen * 0.6;
  }

  vec2 disc = vec2(cos(theta), sin(theta)) * radius;
  vec2 squashed = vec2(disc.x, disc.y * squash);
  vec2 placed = rot2(squashed, tilt) + center;
  pos = vec3(placed.x, placed.y, 0.10 + (squashed.y + 0.2) * 0.30);
}

// Drum / tunnel: discrete rings fly past the listener; each ring carries one bright arc
// that turns with the drum, so the depth reads as rotation rather than as haze.
void shapeTunnelDrum(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float ringIdx = floor(seed.y * 20.0);
  float ringN = (ringIdx + 0.5) / 20.0;
  float rnd = seed.w;
  float h1 = hash11(rnd * 4.13 + 0.9);
  float speed = 0.050 + 0.030 * gStage.bass * gStage.reactivity;
  float travel = fract(ringN + gStage.t * speed); // 0 far -> 1 passing the frame
  float s = mix(0.055, 1.28, travel);            // on-screen scale of the ring
  float z = (1.0 / s - 1.0) / 0.55;              // depth that projects to that scale
  float theta = seed.x * 2.0 * PI + ringIdx * 0.24 + z * 0.16 + gStage.t * 0.05;
  float radius = 1.0 + (h1 - 0.5) * 0.05;
  pos = vec3(cos(theta) * radius, sin(theta) * radius * 0.94, z);

  float arc = pow(0.5 + 0.5 * cos(theta - ringIdx * 0.9 - gStage.t * 0.42), 2.0);
  float fade = smoothstep(0.0, 0.14, travel) * (1.0 - smoothstep(0.84, 1.0, travel));
  float flash = gStage.beat * exp(-pow((travel - fract(gStage.t * 0.75)) / 0.09, 2.0)) * gStage.reactivity;
  float tw = twinkle(gStage.t, rnd, 0.6 + h1);
  vec3 cool = vec3(0.46, 0.70, 1.0);
  col = mix(mix(cool, gStage.lampPrimary, 0.55), mix(gStage.lampCore, vec3(1.0), 0.6), travel);
  col = mix(col, vec3(1.0), flash * 0.5);
  alpha = fade * (0.34 + 0.66 * arc + 0.10 * tw + flash * 0.5) * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.8 + 1.6 * travel + flash * 0.8;
}

// Planet: a lamp-lit gas giant with latitude bands and a gapped ring; the far side and the
// planet's own shadow on the ring stay dark, so the form reads as a sculpture.
void shapePlanet(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float rnd = seed.w;
  float h1 = hash11(rnd * 6.17 + 1.3);
  float R = 0.168 * (1.0 + gStage.bass * 0.05 * gStage.reactivity);
  vec3 center = vec3(
    max(cardLeftEdge() - R - 0.03, -0.5 * gStage.aspect + R + 0.07),
    cardCenterY() + 0.05,
    0.10
  );
  vec3 lightDir = normalize(vec3(-0.74, 0.44, 0.50));
  float tilt = 0.36;
  float inc = 0.40;
  float ci = cos(inc);
  float si = sin(inc);

  if (seed.y < 0.60) {
    float v = (seed.y / 0.60) * 2.0 - 1.0;
    float lat = asin(clamp(v, -0.999, 0.999));
    float lon = seed.x * 2.0 * PI + gStage.t * 0.14;
    vec3 n = vec3(cos(lat) * cos(lon), sin(lat), cos(lat) * sin(lon));
    n.xy = rot2(n.xy, tilt);
    vec3 p = n * R;
    float lambert = dot(n, lightDir);
    float lit = smoothstep(-0.10, 0.62, lambert);
    float facing = smoothstep(-0.30, 0.12, n.z);
    float band = 0.5 + 0.5 * sin(lat * 13.0 + sin(lon * 2.0 + gStage.t * 0.17) * 0.45);
    vec3 slate = vec3(0.40, 0.52, 0.72);
    vec3 sand = vec3(0.93, 0.80, 0.60);
    col = mix(slate, sand, band);
    col = mix(col, gStage.lampPrimary, 0.22);
    col = mix(col, vec3(1.0), 0.30 * pow(lit, 3.0));
    float tw = twinkle(gStage.t, rnd, 0.5 + h1);
    alpha = (0.05 + 0.80 * lit) * facing * (0.55 + 0.45 * band) * (0.90 + 0.10 * tw)
          * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.6 + lit * 0.9 + band * 0.3;
    pos = center + vec3(p.xy, p.z * 0.35);
    return;
  }

  // Ring plane (y = 0), inclined toward the viewer, then tilted with the planet's axis
  // Five ringlets with dark gaps (a Cassini-style division) so the ring reads as structure
  float u = (seed.y - 0.60) / 0.40;
  float ringlet = floor(u * 5.0);
  float ringletLocal = fract(u * 5.0);
  float ringletSeed = hash11(ringlet * 17.3 + 1.1);
  float theta = seed.x * 2.0 * PI + gStage.t * (0.09 - 0.035 * u);
  float rho = mix(1.32, 2.10, (ringlet + 0.10 + 0.74 * ringletLocal) / 5.0) * R + (h1 - 0.5) * 0.0012;
  vec3 q = vec3(cos(theta) * rho, 0.0, sin(theta) * rho);
  vec3 p = vec3(q.x, -q.z * si, q.z * ci);
  p.xy = rot2(p.xy, tilt);

  float division = step(0.76, ringletLocal);
  float inner = (0.55 + 0.45 * ringletSeed) * (1.0 - 0.45 * (1.0 - smoothstep(1.32 * R, 1.50 * R, rho)));
  float along = dot(p, lightDir);
  float shadow = along < 0.0 ? smoothstep(R * 0.82, R * 1.04, length(p - lightDir * along)) : 1.0;
  // Ring points behind the globe are hidden by it
  float behind = p.z < 0.0 ? smoothstep(R * 0.92, R * 1.04, length(p.xy)) : 1.0;
  float scatter = 0.30 + 0.70 * pow(abs(cos(theta - 0.55)), 2.0);
  float tw = twinkle(gStage.t, rnd, 0.7 + h1);
  vec3 ice = vec3(0.80, 0.90, 1.0);
  col = mix(ice, gStage.lampCore.rgb, 0.35);
  alpha = (0.20 + 0.62 * scatter + 0.10 * tw) * inner * (1.0 - division)
        * mix(0.22, 1.0, shadow) * behind * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + scatter * 0.7 + gStage.treble * 0.5 * gStage.reactivity;
  pos = center + vec3(p.xy, p.z * 0.35);
}

void evaluate(int preset, vec4 seed, vec2 gridUv, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  pos = vec3(0.0);
  col = vec3(1.0);
  alpha = 0.0;
  sizePx = 1.0;
#ifdef DUST_ONLY
  shapeStarDust(seed, pos, col, alpha, sizePx);
#else
  if (preset == 1) {
    shapeCoverMosaic(seed, gridUv, pos, col, alpha, sizePx);
  } else if (preset == 2) {
    shapeStarRiver(seed, pos, col, alpha, sizePx);
  } else if (preset == 3) {
    shapeEclipseHalo(seed, pos, col, alpha, sizePx);
  } else if (preset == 4) {
    shapeNeonDrizzle(seed, pos, col, alpha, sizePx);
  } else if (preset == 5) {
    shapePrismFlock(seed, pos, col, alpha, sizePx);
  } else if (preset == 6) {
    shapeAbyssalBloom(seed, pos, col, alpha, sizePx);
  } else if (preset == 7) {
    shapeSonicTopography(seed, pos, col, alpha, sizePx);
  } else if (preset == 8) {
    shapeVinylOrbit(seed, pos, col, alpha, sizePx);
  } else if (preset == 9) {
    shapeTunnelDrum(seed, pos, col, alpha, sizePx);
  } else if (preset == 10) {
    shapePlanet(seed, pos, col, alpha, sizePx);
  } else {
    shapeStarDust(seed, pos, col, alpha, sizePx);
  }
#endif
}

void main() {
  int inst = gl_InstanceID * max(uStride, 1);
  int texW = max(uSeedTexWidth, 1);
  ivec2 texCoord = ivec2(inst % texW, inst / texW);
  vec4 seed = texelFetch(uParticleSeedTex, texCoord, 0);
  vec2 gridUv = (vec2(texCoord) + 0.5) / vec2(float(texW), float(textureSize(uParticleSeedTex, 0).y));

  vec2 corner;
  int vid = gl_VertexID % 6;
  if (vid == 0) corner = vec2(-1.0, -1.0);
  else if (vid == 1) corner = vec2(1.0, -1.0);
  else if (vid == 2) corner = vec2(1.0, 1.0);
  else if (vid == 3) corner = vec2(-1.0, -1.0);
  else if (vid == 4) corner = vec2(1.0, 1.0);
  else corner = vec2(-1.0, 1.0);
  vQuadUv = corner;

  // Effect-forward doctrine: when a real picture / video is the backdrop, the stage dims (see
  // the composite) so the cloud reads as the hero. Only the mosaic preset rebuilds the
  // artwork from points, and it is exempt from the thinning below.
  float media = mediaStage();
  bool mosaicMorph = (uPreset == 1) || (uMorph > 0.001 && uPrevPreset == 1);
  if (media > 0.5 && !mosaicMorph) {
    float keep = fract(seed.w * 57.31 + seed.x * 19.73);
    if (keep > 0.72) {
      gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
      vColor = vec4(0.0);
      return;
    }
  }

  float aspect = max(uViewport.z, 0.5);
  gStage.aspect = aspect;
  gStage.t = uTiming.x;
  gStage.intensity = clamp(uParamsA.x, 0.0, 1.0);
  gStage.mist = clamp(uParamsA.y, 0.0, 1.0);
  gStage.refraction = clamp(uParamsA.z, 0.0, 1.0);
  gStage.reactivity = clamp(uParamsA.w, 0.0, 1.0);
  gStage.bass = uAudioA.y;
  gStage.mid = uAudioA.z;
  gStage.treble = uAudioA.w;
  gStage.beat = uAudioB.x;
  gStage.breath = clamp(uBreathDim.x, 0.0, 1.0);
  gStage.pointer = (uPointer.xy - 0.5) * vec2(aspect, 1.0);
  gStage.lampPrimary = uLampPrimary.rgb;
  gStage.lampCore = uLampCore.rgb;

  vec3 pos;
  vec3 col;
  float alpha;
  float sizePx;
  evaluate(uPreset, seed, gridUv, pos, col, alpha, sizePx);

  if (uMorph > 0.001) {
    vec3 posB;
    vec3 colB;
    float alphaB;
    float sizeB;
    evaluate(uPrevPreset, seed, gridUv, posB, colB, alphaB, sizeB);
    float m = smoothstep(0.0, 1.0, uMorph);
    // Burst through a loose radial cloud on the way, like a particle swarm re-forming
    vec2 burstDir = normalize(pos.xy + vec2(1e-4));
    float burst = sin(m * PI);
    pos = mix(posB, pos, m) + vec3(burstDir * burst * 0.045 * (0.4 + seed.w), 0.0);
    col = mix(colB, col, m);
    alpha = mix(alphaB, alpha, m) * (1.0 + 0.25 * burst);
    sizePx = mix(sizeB, sizePx, m) * (1.0 + 0.35 * burst);
  }

  // Station-change scatter / gather
  float scatter = clamp(uParamsB.z, 0.0, 1.0);
  if (scatter > 0.001) {
    vec2 dir = normalize(pos.xy + vec2(1e-4));
    pos.xy += dir * scatter * 0.10 * (0.3 + seed.w);
    alpha *= 1.0 - scatter * 0.35;
  }

  // Pointer: depth parallax + soft repulsion ripple
  float depthK = 1.0 - clamp(pos.z, 0.0, 1.0);
  pos.xy += (gStage.pointer) * -0.020 * depthK * (1.0 - uTiming.w);
  vec2 toPoint = pos.xy - gStage.pointer;
  float pd = length(toPoint);
  float push = exp(-pd * pd * 42.0) * (0.35 + 0.65 * gStage.intensity);
  pos.xy += normalize(toPoint + vec2(1e-5)) * push * 0.022;
  alpha *= 1.0 + push * 0.55;

  // Perspective: farther points shrink toward the centre
  float persp = 1.0 / (1.0 + max(pos.z, 0.0) * 0.55);
  vec2 screen = pos.xy * persp;
  sizePx *= mix(0.72, 1.0, persp) * (uViewport.y / 900.0);
  // Mist widens and softens the points (kept tight on a real picture: wide soft points read
  // as dirt on the artwork)
  float mistK = gStage.mist * mix(0.9, 0.60, media);
  sizePx *= 1.0 + mistK;
  alpha /= (1.0 + mistK) * (1.0 + mistK) * 0.65 + 0.35;
  alpha *= mix(1.0, 0.92, media);

  vec2 center = vec2(screen.x / aspect, screen.y) * 2.0;
  // Never smaller than a 1.6px quad: the core must land on at least one full pixel
  vec2 halfPx = vec2(max(sizePx, 1.6)) * 0.5;
  vec2 halfClip = halfPx * 2.0 / uViewport.xy;
  gl_Position = vec4(center + corner * halfClip, 0.0, 1.0);

  vColor = vec4(col, clamp(alpha, 0.0, 1.0));
}
`;

// The default station has no morph on entry. Let the driver discard the ten
// unused shape functions until another preset actually needs them.
export const DUST_VERT_SHADER = POINT_CLOUD_VERT_SHADER.replace(GLSL_HEADER, `${GLSL_HEADER}\n#define DUST_ONLY\n`);

export const POINT_CLOUD_FRAG_SHADER = `${GLSL_HEADER}
precision highp float;

in vec2 vQuadUv;
in vec4 vColor;
out vec4 fragColor;

void main() {
  float d = length(vQuadUv);
  if (d > 1.0) discard;
  // Crisp core + faint halo: reads as a star point, never as a bokeh disc
  float core = smoothstep(0.55, 0.0, d);
  float halo = smoothstep(1.0, 0.0, d);
  float a = core * core * 0.92 + halo * halo * 0.20;
  fragColor = vec4(vColor.rgb * a * vColor.a, 0.0);
}
`;

/**
 * Composite: backdrop stage (dimmed when the mosaic rebuilds it from points) + additive points
 * with optional chromatic split + optical glass card + clean tone map.
 */
export const POINT_COMPOSITE_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uBackdropTex;
uniform sampler2D uPointTex;
uniform vec4 uPointParams; // x = stage dim, y = point gain, z = dispersion px, w = unused

in vec2 vUv;
out vec4 fragColor;

void main() {
  vec3 stage = textureLod(uBackdropTex, vUv, 0.0).rgb * uPointParams.x;
  // Effect-forward: a real picture yields to the cloud (the mosaic keeps its own dim).
  stage *= mix(1.0, 0.62, mediaStage() * step(0.5, uPointParams.x));

  // Chromatic split of the point layer (glass refraction slider)
  vec2 offs = vec2(uPointParams.z, 0.0) / max(uViewport.xy, vec2(1.0));
  vec3 pts;
  if (uPointParams.z < 0.01) {
    pts = texture(uPointTex, vUv).rgb;
  } else {
    pts.r = texture(uPointTex, vUv + offs).r;
    pts.g = texture(uPointTex, vUv).g;
    pts.b = texture(uPointTex, vUv - offs).b;
  }

  vec3 col = stage + pts * uPointParams.y;

  // Sub-pixel grain keeps the dark stage free of banding
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  col = applyOpticalGlassCard(col, uBackdropTex, vUv);
  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;
