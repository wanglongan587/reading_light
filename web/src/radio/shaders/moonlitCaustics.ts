// 来源声明：本文件的月光焦散着色器为本项目自研（written for this project），未拷贝任何第三方着色器代码。
import {
  GLSL_COMMON_HELPERS,
  GLSL_HEADER,
  GLSL_RADIO_UBO,
} from './common';

/**
 * Pass 3: Moonlit Caustics & Fluted Reeded Glass (moonlit_caustics).
 * - 8-slot ring-buffer ripple pool (uniform vec4 uRipples[8] = cx, cy, birthTime, strength)
 *   triggered by uPianoPulse / uOnset spikes and pointer presses/drags
 * - Dual-octave flowing water caustics light network warped by active interference ripples
 * - Adjustable vertical fluted/reeded glass (长虹玻璃) refraction controlled by uMist & uRefraction
 * - Calm concentric tidal breathing ring when uBreathe478 > 0.5 (lamp_mode === 'breathe_478')
 * - "Same Window, Same Lamp" cool moonlit + warm interior lamp rim balance + applyOpticalGlassCard
 */
export const MOONLIT_CAUSTICS_FRAG_SHADER = `${GLSL_HEADER}
${GLSL_RADIO_UBO}
${GLSL_COMMON_HELPERS}

uniform sampler2D uBackdropTex;
uniform vec4 uRipples[8]; // (cx, cy, birthTime, strength)
uniform float uBreathe478; // 1.0 when lamp_mode === 'breathe_478', else 0.0

in vec2 vUv;
out vec4 fragColor;

float causticNetwork(vec2 p, float t) {
  vec2 uv = p;
  float total = 0.0;
  mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);

  for (int i = 0; i < 2; i++) {
    float fi = float(i + 1);
    vec2 q = uv * (2.5 * fi) + vec2(t * 0.11 * fi, -t * 0.08 * fi);
    vec2 w1 = vec2(sin(q.y * 1.65 + t * 0.34), cos(q.x * 1.55 - t * 0.28));
    vec2 w2 = vec2(cos((q.x + q.y) * 1.32 - t * 0.23), sin((q.x - q.y) * 1.42 + t * 0.31));
    float ridge = abs(sin(q.x + w1.x * 1.12) + cos(q.y + w2.y * 1.12));
    float filament = pow(clamp(1.0 - ridge * 0.56, 0.0, 1.0), 3.3);
    total += filament * (i == 0 ? 0.66 : 0.40);
    uv = rot * uv + vec2(3.7, 1.9);
  }
  return clamp(total, 0.0, 1.3);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2(vUv.x * aspect, vUv.y);

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);

  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float onset = uAudioB.x;
  float piano = uAudioB.z;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);

  // 1. Evaluate 8-slot ring-buffer concentric water interference ripples
  vec2 rippleNormal = vec2(0.0);
  float rippleCrest = 0.0;
  float rippleSuppression = mix(1.0, 0.35, clamp(uBreathe478, 0.0, 1.0));

  for (int i = 0; i < 8; i++) {
    vec4 rp = uRipples[i];
    if (rp.w > 0.001) {
      float age = t - rp.z;
      if (age >= 0.0 && age < 6.5) {
        vec2 origin = vec2(rp.x * aspect, rp.y);
        vec2 dVec = p - origin;
        float dist = length(dVec);
        vec2 dir = (dist > 1e-4) ? (dVec / dist) : vec2(0.0);

        float ringRadius = 0.02 + age * (0.24 + 0.08 * intensity);
        float bandEnv = exp(-abs(dist - ringRadius) * 11.0);
        float decayEnv = exp(-age * 0.55) * exp(-dist * 1.05);
        float env = bandEnv * decayEnv * rp.w * rippleSuppression;

        float wavePhase = (dist - ringRadius) * 36.0;
        rippleNormal += dir * cos(wavePhase) * env;
        rippleCrest += (0.5 + 0.5 * sin(wavePhase)) * env;
      }
    }
  }

  // Calm tidal ring in 4-7-8 breathing mode
  float tidalGlow = 0.0;
  if (uBreathe478 > 0.5) {
    vec2 tidalCenter = vec2(0.5 * aspect, 0.5);
    vec2 tdVec = p - tidalCenter;
    float tDist = length(tdVec);
    vec2 tDir = (tDist > 1e-4) ? (tdVec / tDist) : vec2(0.0);
    float tidalR = mix(0.15, 0.34, breath);
    float tidalRing = exp(-pow((tDist - tidalR) * 11.5, 2.0));
    float innerWash = exp(-pow((tDist - tidalR * 0.72) * 7.5, 2.0)) * 0.35;
    rippleNormal += tDir * sin((tDist - tidalR) * 18.0) * tidalRing * 0.45;
    tidalGlow = (tidalRing + innerWash) * (0.65 + 0.35 * breath);
  }

  // 2. Adjustable vertical fluted / reeded glass (长虹玻璃) refraction via uMist & uRefraction.
  // Only when a real image / video sits behind the pane: on the pure glass stage there is
  // nothing to refract, and fluting the lamp glow alone reads as dirty vertical bands.
  // On a real picture the flutes stay whisper-thin: a full-strength flute displaces the
  // artwork by tens of pixels through a low mip, which turns into blocky vertical bands.
  float media = mediaStage();
  float hasMedia = step(0.5, uBreathDim.z);
  float fluteCount = mix(24.0, 44.0, mist);
  float flutePhase = fract(vUv.x * fluteCount) - 0.5;
  // Effect-forward: the fluted glass is the hero, so a real picture yields (dims) instead of
  // the flutes thinning to a whisper.
  float fluteWeight = smoothstep(0.03, 0.95, mist) * (0.40 + 0.60 * refraction) * hasMedia * mix(1.0, 0.55, media);
  float fluteNormalX = -sin(flutePhase * 3.14159265) * fluteWeight;
  float fluteEdge = pow(clamp(abs(flutePhase) * 2.0, 0.0, 1.0), 2.8) * fluteWeight;

  // Combine vertical fluted glass refraction + concentric water ripple refraction
  vec2 totalRefr = vec2(fluteNormalX * (0.014 + 0.022 * refraction), 0.0)
                 + rippleNormal * (0.018 + 0.036 * refraction);
  vec2 sampleUv = clamp(vUv + totalRefr, vec2(0.002), vec2(0.998));

  // Exterior moonlit backdrop sampled via native WebGL2 Mipmap LOD (softened vertically by flutes)
  float bgLod = mix(1.4, 3.2, mist * 0.85);
  bgLod = mix(bgLod, mix(0.4, 1.5, mist * 0.6), media);
  vec3 exterior = textureLod(uBackdropTex, sampleUv, bgLod).rgb;
  exterior *= mix(1.0, 0.70, media);

  // Backdrop shown as authored; only a whisper of cool tint from the moonlit lamp
  vec3 moonTint = mix(vec3(0.42, 0.58, 0.76), uLampCore.rgb, 0.26);
  vec3 bg = exterior * mix(vec3(1.0), 0.90 + 0.14 * moonTint, 0.35);

  // 3. Dual-octave flowing water caustics light network warped by ripples
  vec2 causticPos = p + rippleNormal * 0.14 + vec2(fluteNormalX * 0.06, 0.0);
  float caustics = causticNetwork(causticPos, t * (0.75 + 0.45 * intensity));
  float audioCaustic = 1.0 + (bass * 0.18 + mid * 0.14) * reactivity;
  vec3 causticCol = mix(vec3(0.46, 0.65, 0.84), uLampCore.rgb, 0.28);
  bg += causticCol * pow(caustics, 2.4) * (0.10 + 0.12 * intensity) * audioCaustic * mix(1.0, 0.85, media);

  // Thin highlight along ripple crests & a whisper on the fluted glass ridges
  bg += mix(causticCol, uLampCore.rgb, 0.35) * pow(rippleCrest, 1.5) * (0.14 + 0.12 * reactivity) * mix(1.0, 0.85, media);
  bg += mix(moonTint, uLampPrimary.rgb, 0.38) * fluteEdge * 0.016;

  // Calm 4-7-8 tidal ring illumination
  if (tidalGlow > 0.001) {
    vec3 tidalColor = mix(causticCol, uLampCore.rgb, 0.42);
    bg += tidalColor * tidalGlow * 0.24;
  }

  // 4. "Same Window, Same Lamp" — interior warm desk lamp rim balance & WCAG local pulse
  vec2 lampSpot = vec2(0.22 * aspect, 0.68);
  float localLampMask = exp(-dot(p - lampSpot, p - lampSpot) * 9.5);
  float pianoOrOnset = max(piano, onset * 0.85) * reactivity;
  float localBoost = wcagLocalOnsetBoost(pianoOrOnset, localLampMask);

  // A single soft lamp glint (no diagonal haze band, no frame bars)
  vec2 lampPos = vec2(0.22 * aspect, 0.68);
  float lampGlint = exp(-dot(p - lampPos, p - lampPos) * 7.0);
  bg += (uLampPrimary.rgb * 0.10 + uLampCore.rgb * 0.05) * lampGlint * (0.88 + 0.12 * breath) * localBoost * mix(1.0, 0.80, media);
  bg *= dimFactor;
  bg += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  // Central optical frosted glass lyric card (uTextRect)
  vec3 col = applyOpticalGlassCard(bg, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;
