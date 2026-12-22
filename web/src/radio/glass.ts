/**
 * Glass texture for the Radio chrome (Mineradio-inspired design language, independent implementation).
 *
 * Each glass surface gets its own SVG filter that bends the backdrop at its bevel with a
 * three-channel displacement (R / G / B at slightly different scales) so the rim shows a
 * real chromatic dispersion instead of a flat frosted blur. A neutral 50% grey interior
 * keeps the centre of the panel untouched.
 *
 * Fallbacks: when `backdrop-filter: url(#id)` is unavailable, or the user picks
 * "轻量毛玻璃", or the render governor reports a struggling GPU, the surfaces fall back to
 * the plain blur / saturate / brightness filter defined in radio.css.
 */

const SVG_NS = 'http://www.w3.org/2000/svg';
const STYLE_PROP = '--glass-filter';

export interface GlassSurface {
  key: string;
  selector: string;
  /** Bevel thickness in px (0 = derive from the shorter side). */
  bevel?: number;
}

export const GLASS_SURFACES: readonly GlassSurface[] = [
  { key: 'card', selector: '#lyric-card' },
  { key: 'dock', selector: '#right-toolbar', bevel: 10 },
  { key: 'ribbon', selector: '#fm-ribbon', bevel: 12 },
  { key: 'pill', selector: '.top-btn', bevel: 8 },
  { key: 'clock', selector: '.top-clock', bevel: 8 },
  { key: 'popover', selector: '.glass-popover', bevel: 14 },
  { key: 'hint', selector: '#entry-ritual-hint', bevel: 8 },
  { key: 'glowpill', selector: '#pure-glow-pill', bevel: 8 },
];

export interface GlassController {
  readonly supported: boolean;
  setMode(mode: 'dispersion' | 'soft'): void;
  getMode(): 'dispersion' | 'soft';
  refresh(): void;
  destroy(): void;
}

export function supportsBackdropUrlFilter(): boolean {
  try {
    return (
      typeof CSS !== 'undefined' &&
      (CSS.supports('backdrop-filter', 'url(#glow-glass-probe)') ||
        CSS.supports('-webkit-backdrop-filter', 'url(#glow-glass-probe)'))
    );
  } catch {
    return false;
  }
}

function displacementMapDataUrl(width: number, height: number, radius: number, bevel: number): string {
  const w = Math.max(16, Math.round(width));
  const h = Math.max(16, Math.round(height));
  const shortSide = Math.min(w, h);
  const r = Math.max(4, Math.min(Math.round(radius), Math.round(shortSide / 2)));
  const b = Math.max(3, Math.min(Math.round(bevel), Math.round(shortSide * 0.4)));
  const fx = (b / w).toFixed(4);
  const fy = (b / h).toFixed(4);
  // R drives the horizontal displacement (1 at the left rim, 0.5 inside, 0 at the right rim),
  // G drives the vertical one. Screen-blending the two gradients keeps the channels independent.
  const svg =
    `<svg xmlns="${SVG_NS}" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">` +
    '<defs>' +
    '<linearGradient id="gx" x1="0" y1="0" x2="1" y2="0">' +
    '<stop offset="0" stop-color="rgb(255,0,0)"/>' +
    `<stop offset="${fx}" stop-color="rgb(128,0,0)"/>` +
    `<stop offset="${(1 - Number(fx)).toFixed(4)}" stop-color="rgb(128,0,0)"/>` +
    '<stop offset="1" stop-color="rgb(0,0,0)"/>' +
    '</linearGradient>' +
    '<linearGradient id="gy" x1="0" y1="0" x2="0" y2="1">' +
    '<stop offset="0" stop-color="rgb(0,255,0)"/>' +
    `<stop offset="${fy}" stop-color="rgb(0,128,0)"/>` +
    `<stop offset="${(1 - Number(fy)).toFixed(4)}" stop-color="rgb(0,128,0)"/>` +
    '<stop offset="1" stop-color="rgb(0,0,0)"/>' +
    '</linearGradient>' +
    `<clipPath id="c"><rect width="${w}" height="${h}" rx="${r}"/></clipPath>` +
    '</defs>' +
    '<g clip-path="url(#c)">' +
    `<rect width="${w}" height="${h}" fill="url(#gx)"/>` +
    `<rect width="${w}" height="${h}" fill="url(#gy)" style="mix-blend-mode:screen"/>` +
    '</g>' +
    '</svg>';
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

function el<K extends keyof SVGElementTagNameMap>(
  doc: Document,
  tag: K,
  attrs: Record<string, string>
): SVGElementTagNameMap[K] {
  const node = doc.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    node.setAttribute(k, v);
  }
  return node;
}

interface SurfaceBinding {
  element: HTMLElement;
  id: string;
  filter: SVGFilterElement;
  image: SVGFEImageElement;
  bevel: number;
  lastW: number;
  lastH: number;
}

export function createGlass(root: HTMLElement = document.documentElement): GlassController {
  const doc = root.ownerDocument ?? document;
  const supported = supportsBackdropUrlFilter();
  let mode: 'dispersion' | 'soft' = 'soft';
  let svg: SVGSVGElement | null = null;
  let defs: SVGDefsElement | null = null;
  const bindings: SurfaceBinding[] = [];
  let observer: ResizeObserver | null = null;
  let refreshTimer: number | null = null;

  const updateMap = (b: SurfaceBinding): void => {
    const rect = b.element.getBoundingClientRect();
    const w = Math.round(rect.width);
    const h = Math.round(rect.height);
    if (w < 12 || h < 12) {
      // Hidden (display:none) or collapsed: no map to build yet
      return;
    }
    if (w === b.lastW && h === b.lastH) return;
    b.lastW = w;
    b.lastH = h;
    const cs = doc.defaultView?.getComputedStyle(b.element);
    const radius = cs ? parseFloat(cs.borderTopLeftRadius) || 0 : 0;
    const bevel = b.bevel > 0 ? b.bevel : Math.max(6, Math.min(w, h) * 0.09);
    b.image.setAttribute('href', displacementMapDataUrl(w, h, radius, bevel));
    b.image.setAttribute('width', String(w));
    b.image.setAttribute('height', String(h));
    const scale = Math.max(6, bevel * 1.6);
    const maps = b.filter.querySelectorAll('feDisplacementMap');
    // R / G / B at slightly different scales -> chromatic dispersion at the bevel
    maps.forEach((node, idx) => {
      node.setAttribute('scale', (scale * (1 - idx * 0.07)).toFixed(2));
    });
  };

  const applyMode = (): void => {
    root.classList.toggle('glass-dispersion', mode === 'dispersion' && supported);
    for (const b of bindings) {
      if (mode === 'dispersion' && supported) {
        updateMap(b);
        // The displacement only bends the bevel; the interior still needs the frosted blur, or the
        // panel shows a sharp picture and its text has to fight it with the mask alone.
        b.element.style.setProperty(STYLE_PROP, `url(#${b.id}) blur(10px) saturate(1.2)`);
      } else {
        b.element.style.removeProperty(STYLE_PROP);
      }
    }
  };

  const scheduleRefresh = (): void => {
    if (refreshTimer !== null) window.clearTimeout(refreshTimer);
    refreshTimer = window.setTimeout(() => {
      refreshTimer = null;
      if (mode !== 'dispersion' || !supported) return;
      for (const b of bindings) {
        b.lastW = 0;
        b.lastH = 0;
        updateMap(b);
      }
    }, 120);
  };

  if (supported) {
    svg = el(doc, 'svg', {
      width: '0',
      height: '0',
      'aria-hidden': 'true',
      focusable: 'false',
    });
    svg.style.position = 'absolute';
    defs = el(doc, 'defs', {});
    svg.appendChild(defs);
    doc.body.appendChild(svg);

    let counter = 0;
    for (const surface of GLASS_SURFACES) {
      const elements = Array.from(doc.querySelectorAll<HTMLElement>(surface.selector));
      for (const element of elements) {
        const id = `glow-glass-${surface.key}-${counter++}`;
        const filter = el(doc, 'filter', {
          id,
          x: '0',
          y: '0',
          width: '100%',
          height: '100%',
          filterUnits: 'objectBoundingBox',
          primitiveUnits: 'userSpaceOnUse',
          'color-interpolation-filters': 'sRGB',
        });
        const image = el(doc, 'feImage', {
          x: '0',
          y: '0',
          width: '16',
          height: '16',
          preserveAspectRatio: 'none',
          result: 'map',
        });
        filter.appendChild(image);
        const displaced: string[] = [];
        ['R', 'G', 'B'].forEach((ch, idx) => {
          const d = el(doc, 'feDisplacementMap', {
            in: 'SourceGraphic',
            in2: 'map',
            scale: String(18 - idx * 1.3),
            xChannelSelector: 'R',
            yChannelSelector: 'G',
            result: `d${ch}`,
          });
          filter.appendChild(d);
          displaced.push(`d${ch}`);
        });
        // Keep only one colour channel per displaced copy, then recombine with screen
        const matrixValues: Record<string, string> = {
          R: '1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0',
          G: '0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0',
          B: '0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0',
        };
        for (const ch of ['R', 'G', 'B']) {
          filter.appendChild(
            el(doc, 'feColorMatrix', {
              in: `d${ch}`,
              type: 'matrix',
              values: matrixValues[ch],
              result: `c${ch}`,
            })
          );
        }
        filter.appendChild(el(doc, 'feBlend', { in: 'cR', in2: 'cG', mode: 'screen', result: 'cRG' }));
        filter.appendChild(el(doc, 'feBlend', { in: 'cRG', in2: 'cB', mode: 'screen' }));
        defs.appendChild(filter);
        bindings.push({
          element,
          id,
          filter,
          image,
          bevel: surface.bevel ?? 0,
          lastW: 0,
          lastH: 0,
        });
      }
    }

    if (typeof ResizeObserver === 'function') {
      observer = new ResizeObserver(() => scheduleRefresh());
      for (const b of bindings) observer.observe(b.element);
    }
    window.addEventListener('resize', scheduleRefresh);
  }

  return {
    supported,
    setMode(next: 'dispersion' | 'soft'): void {
      if (!supported) {
        mode = 'soft';
        applyMode();
        return;
      }
      mode = next;
      applyMode();
    },
    getMode(): 'dispersion' | 'soft' {
      return mode;
    },
    refresh(): void {
      scheduleRefresh();
    },
    destroy(): void {
      if (refreshTimer !== null) window.clearTimeout(refreshTimer);
      observer?.disconnect();
      window.removeEventListener('resize', scheduleRefresh);
      svg?.remove();
      for (const b of bindings) b.element.style.removeProperty(STYLE_PROP);
      bindings.length = 0;
    },
  };
}
