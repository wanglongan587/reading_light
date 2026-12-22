import type { RadioSceneKind } from './fallback2d';
import {
  AURORA_VEIL_FRAG_SHADER,
  FIREFLY_GLADE_FRAG_SHADER,
  INK_WASH_HILLS_FRAG_SHADER,
  JELLYFISH_DRIFT_FRAG_SHADER,
  MIST_SHAFTS_FRAG_SHADER,
  SAKURA_DRIFT_FRAG_SHADER,
  SNOWFALL_HUSH_FRAG_SHADER,
  TIDE_LULL_FRAG_SHADER,
} from './shaders/healing';
import {
  CANDLE_SCREEN_FRAG_SHADER,
  LEAF_SHADOWS_FRAG_SHADER,
  TEA_STEAM_FRAG_SHADER,
} from './shaders/indoorLight';

/**
 * Registry of the single-pass "healing" scenes.
 *
 * A registered scene is one full-screen fragment program drawn over the mipmapped backdrop
 * texture: no extra texture, no extra framebuffer, no vertex program. `usesMask` re-uses the
 * rain pane's persistent RG8 wipe mask (the mask pass runs before the scene pass).
 */
export interface FullscreenSceneDef {
  readonly frag: string;
  readonly uniforms: readonly string[];
  readonly usesMask?: boolean;
}

export const FULLSCREEN_SCENES: Partial<Record<RadioSceneKind, FullscreenSceneDef>> = {
  aurora_veil: { frag: AURORA_VEIL_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  firefly_glade: { frag: FIREFLY_GLADE_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  mist_shafts: { frag: MIST_SHAFTS_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  snowfall_hush: { frag: SNOWFALL_HUSH_FRAG_SHADER, uniforms: ['uBackdropTex', 'uMaskTex'], usesMask: true },
  ink_wash_hills: { frag: INK_WASH_HILLS_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  tide_lull: { frag: TIDE_LULL_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  jellyfish_drift: { frag: JELLYFISH_DRIFT_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  sakura_drift: { frag: SAKURA_DRIFT_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  leaf_shadows: { frag: LEAF_SHADOWS_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  tea_steam: { frag: TEA_STEAM_FRAG_SHADER, uniforms: ['uBackdropTex'] },
  candle_screen: { frag: CANDLE_SCREEN_FRAG_SHADER, uniforms: ['uBackdropTex'] },
};

export const FULLSCREEN_SCENE_KINDS = Object.keys(FULLSCREEN_SCENES) as RadioSceneKind[];

export function fullscreenScene(scene: string): FullscreenSceneDef | null {
  return (FULLSCREEN_SCENES as Record<string, FullscreenSceneDef | undefined>)[scene] ?? null;
}
