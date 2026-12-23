import { expect, test, type Page } from '@playwright/test';

/**
 * web-css lane: the reading surface's own CSS / DOM contract.
 *
 * Everything here is asserted against the real rendered page (a real book is opened and a real
 * selection raises the micro-ink bar); the ink-dot geometry is measured from pixels of a 4x
 * screenshot, not from the declarations.
 */

const theme = {
  id: 'forest',
  paper: '#F8FCFF',
  text: '#1A324C',
  accent: '#1F66A6',
  font: '"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif',
  font_size: 19,
  line_height: 1.85,
  width: 680,
  reduced_motion: false,
  warm_filter: false,
  locale: 'zh-CN',
  focus_mode: false,
  book_title: '微光阅读',
  book_style: false,
};

async function command(page: Page, value: object) {
  await page.evaluate((payload) => (window as any).glowReceive(payload), value);
}

async function open(page: Page, mode: 'scrolled' | 'paginated' = 'scrolled', url = '/book.epub', settings = theme) {
  await page.goto('/index.html?session=lane-css');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')), { timeout: 30000 })
    .toBeTruthy();
  await command(page, { version: 1, session: 'lane-css', request_id: 1, kind: 'open', url, theme: settings, mode });
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened')), { timeout: 60000 })
    .toBeTruthy();
}

/** Raise the micro-ink bar with a real selection inside a chapter iframe. */
async function selectFirstParagraph(page: Page) {
  const frame = page.frames().find((f) => f.parentFrame() !== null)!;
  await frame.evaluate(() => {
    const p = document.querySelector('p')!;
    const range = document.createRange();
    range.selectNodeContents(p);
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    p.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
}

type DotMeasurement = {
  color: string;
  fillBox: { left: number; top: number; right: number; bottom: number } | null;
  frameBox: { left: number; top: number; right: number; bottom: number } | null;
  visual: { width: number; height: number };
  framePixels: number;
};

/**
 * Measure the four ink dots from a 4x screenshot: the ink fill box, the box of everything that is
 * neither the pill background nor the ink (i.e. the frame), and the union of the two.
 */
async function measureDots(page: Page): Promise<DotMeasurement[]> {
  const info = await page.evaluate(() => {
    const root = getComputedStyle(document.documentElement);
    const fills: Record<string, string> = {};
    for (const color of ['amber', 'sage', 'rose', 'prism']) {
      fills[color] = root.getPropertyValue(`--hl-${color}`).trim();
    }
    const dots = Array.from(document.querySelectorAll<HTMLElement>('#selection-pill .hl-dot')).map((dot) => {
      const r = dot.getBoundingClientRect();
      return { color: dot.dataset.color!, x: r.x, y: r.y, w: r.width, h: r.height };
    });
    return { fills, dots };
  });
  const scale = 4;
  const cdp = await page.context().newCDPSession(page);
  // The palette is re-rasterised at 4x through the clip scale, so the measurement resolves a
  // quarter of a CSS pixel (page.screenshot() always captures at the context's 1x).
  const shot = await cdp.send('Page.captureScreenshot', {
    format: 'png',
    clip: {
      x: Math.min(...info.dots.map((d) => d.x)) - 2,
      y: Math.min(...info.dots.map((d) => d.y)) - 2,
      width: Math.max(...info.dots.map((d) => d.x + d.w)) - Math.min(...info.dots.map((d) => d.x)) + 4,
      height: Math.max(...info.dots.map((d) => d.y + d.h)) - Math.min(...info.dots.map((d) => d.y)) + 4,
      scale,
    },
  });
  await cdp.detach();
  const origin = { x: Math.min(...info.dots.map((d) => d.x)) - 2, y: Math.min(...info.dots.map((d) => d.y)) - 2 };
  const helper = await page.context().newPage();
  await helper.goto('about:blank');
  const out = await helper.evaluate(
    async ({ b64, dots, fills, scale, origin }) => {
      const img = new Image();
      img.src = 'data:image/png;base64,' + b64;
      await img.decode();
      const canvas = document.createElement('canvas');
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext('2d')!;
      ctx.drawImage(img, 0, 0);
      const hex = (value: string) => {
        const v = value.replace('#', '');
        return [parseInt(v.slice(0, 2), 16), parseInt(v.slice(2, 4), 16), parseInt(v.slice(4, 6), 16)];
      };
      const measured = dots.map((dot) => {
        const data = ctx.getImageData(
          Math.round((dot.x - origin.x) * scale),
          Math.round((dot.y - origin.y) * scale),
          Math.round(dot.w * scale),
          Math.round(dot.h * scale),
        );
        const W = data.width;
        const H = data.height;
        const px = data.data;
        const at = (x: number, y: number) => {
          const i = (y * W + x) * 4;
          return [px[i], px[i + 1], px[i + 2]];
        };
        // The pill background is the corner pixel of the (transparent) button box.
        const bg = at(0, 0);
        const fill = hex(fills[dot.color]);
        const dist = (a: number[], b: number[]) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]);
        let fL = W;
        let fT = H;
        let fR = -1;
        let fB = -1;
        let rL = W;
        let rT = H;
        let rR = -1;
        let rB = -1;
        let framePixels = 0;
        for (let y = 0; y < H; y++) {
          for (let x = 0; x < W; x++) {
            const c = at(x, y);
            if (dist(c, fill) <= 40) {
              if (x < fL) fL = x;
              if (x > fR) fR = x;
              if (y < fT) fT = y;
              if (y > fB) fB = y;
            } else if (dist(c, bg) > 18) {
              framePixels++;
              if (x < rL) rL = x;
              if (x > rR) rR = x;
              if (y < rT) rT = y;
              if (y > rB) rB = y;
            }
          }
        }
        const toBox = (l: number, t: number, r: number, b: number) =>
          r < 0 ? null : { left: l / scale, top: t / scale, right: (r + 1) / scale, bottom: (b + 1) / scale };
        const fillBox = toBox(fL, fT, fR, fB);
        const frameBox = toBox(rL, rT, rR, rB);
        const union = {
          width: (Math.max(fR, rR) - Math.min(fL, rL) + 1) / scale,
          height: (Math.max(fB, rB) - Math.min(fT, rT) + 1) / scale,
        };
        return { color: dot.color, fillBox, frameBox, visual: union, framePixels };
      });
      return { image: { width: img.width, height: img.height }, measured };
    },
    { b64: shot.data, dots: info.dots, fills: info.fills, scale, origin },
  );
  await helper.close();
  expect(out.image.width).toBeGreaterThan(100);
  return out.measured as DotMeasurement[];
}

test('the four ink dots share one frame and one visual size', async ({ page }) => {
  await open(page);
  await selectFirstParagraph(page);
  const dots = await measureDots(page);
  expect(dots.map((d) => d.color)).toEqual(['amber', 'sage', 'rose', 'prism']);

  for (const dot of dots) {
    // Every dot has an outer frame: pixels that are neither the pill background nor the ink, and
    // that box encloses the ink box on all four sides (the triangle and the diamond used to be
    // clipped to nothing but a 1px blur).
    expect(dot.framePixels, `${dot.color} frame pixels`).toBeGreaterThan(200);
    expect(dot.frameBox, `${dot.color} frame box`).not.toBeNull();
    expect(dot.fillBox, `${dot.color} fill box`).not.toBeNull();
    expect(dot.frameBox!.left, `${dot.color} frame left`).toBeLessThanOrEqual(dot.fillBox!.left - 1.5);
    expect(dot.frameBox!.right, `${dot.color} frame right`).toBeGreaterThanOrEqual(dot.fillBox!.right + 1.5);
    expect(dot.frameBox!.top, `${dot.color} frame top`).toBeLessThanOrEqual(dot.fillBox!.top - 1.5);
    expect(dot.frameBox!.bottom, `${dot.color} frame bottom`).toBeGreaterThanOrEqual(dot.fillBox!.bottom + 1.5);
  }

  // Framed outlines stay within 10% of each other (they used to differ by 20% linearly).
  const widths = dots.map((d) => d.visual.width);
  const heights = dots.map((d) => d.visual.height);
  expect(Math.max(...widths) / Math.min(...widths), `widths ${widths.join(', ')}`).toBeLessThanOrEqual(1.1);
  expect(Math.max(...heights) / Math.min(...heights), `heights ${heights.join(', ')}`).toBeLessThanOrEqual(1.1);

  // The frame is drawn by real layers, not by a filter: the button carries no filter any more.
  const filters = await page.evaluate(() =>
    Array.from(document.querySelectorAll<HTMLElement>('#selection-pill .hl-dot')).map((dot) => getComputedStyle(dot).filter),
  );
  expect(filters).toEqual(['none', 'none', 'none', 'none']);
  expect(await page.evaluate(() => document.querySelectorAll('#selection-pill .hl-dot .hl-ink').length)).toBe(2);
});

test('the current ink dot gets an accent ring without moving anything', async ({ page }) => {
  await open(page);
  await selectFirstParagraph(page);
  // Measure only once the bar's enter transition (140ms) has settled, otherwise `before` is a
  // mid-transition frame (scale .98 -> 1) and the comparison below measures the animation.
  await expect
    .poll(() =>
      page.evaluate(() => {
        const pill = document.querySelector<HTMLElement>('#selection-pill');
        if (!pill) return false;
        const transform = getComputedStyle(pill).transform;
        return transform === 'none' || transform === 'matrix(1, 0, 0, 1, 0, 0)';
      }),
    )
    .toBe(true);
  const before = await page.evaluate(() => {
    const pill = document.querySelector<HTMLElement>('#selection-pill')!;
    const dot = document.querySelector<HTMLElement>('.hl-dot[data-color="rose"]')!;
    const r = dot.getBoundingClientRect();
    return { pill: pill.getBoundingClientRect().width, dot: [r.x, r.y, r.width, r.height] };
  });

  // aria-pressed is written by reader.ts (web-ts lane); the styling is asserted here.
  await page.evaluate(() => {
    for (const dot of Array.from(document.querySelectorAll<HTMLElement>('.hl-dot'))) {
      dot.setAttribute('aria-pressed', 'true');
    }
  });
  const styled = await page.evaluate(() =>
    Array.from(document.querySelectorAll<HTMLElement>('.hl-dot')).map((dot) => ({
      color: dot.dataset.color,
      before: getComputedStyle(dot, '::before').boxShadow,
      after: getComputedStyle(dot, '::after').backgroundColor,
    })),
  );
  for (const dot of styled) {
    // The circle and the square ring themselves with a box-shadow, the two clipped shapes with
    // their outline layer; both end up as the accent colour outside the paper-toned stroke.
    const ring = dot.color === 'amber' || dot.color === 'sage' ? dot.before : dot.after;
    expect(ring, `${dot.color} accent ring`).toContain('rgb(31, 102, 166)');
  }

  const after = await page.evaluate(() => {
    const pill = document.querySelector<HTMLElement>('#selection-pill')!;
    const dot = document.querySelector<HTMLElement>('.hl-dot[data-color="rose"]')!;
    const r = dot.getBoundingClientRect();
    return { pill: pill.getBoundingClientRect().width, dot: [r.x, r.y, r.width, r.height] };
  });
  expect(after).toEqual(before);

  // The ring is really painted: accent pixels appear outside the ink of the pressed dot.
  const dots = await measureDots(page);
  const rose = dots.find((d) => d.color === 'rose')!;
  expect(rose.framePixels).toBeGreaterThan(200);
  expect(rose.frameBox!.right - rose.frameBox!.left).toBeGreaterThan(rose.fillBox!.right - rose.fillBox!.left);
});

test('a disabled pill action is quieter ink with no dashed frame', async ({ page }) => {
  await open(page);
  await selectFirstParagraph(page);
  const dashed = await page.evaluate(() => {
    const out: string[] = [];
    for (const sheet of Array.from(document.styleSheets)) {
      for (const rule of Array.from(sheet.cssRules)) {
        if (/dashed/.test(rule.cssText)) out.push(rule.cssText);
      }
    }
    return out;
  });
  expect(dashed).toEqual([]);

  // The offline footnote action is disabled for a word outside the 112-entry table; if this
  // selection happens to hit it, the attribute is set explicitly so the rule is still exercised.
  const state = await page.evaluate(() => {
    const btn = document.querySelector<HTMLElement>('#footnote-btn')!;
    if (btn.getAttribute('aria-disabled') !== 'true') btn.setAttribute('aria-disabled', 'true');
    const cs = getComputedStyle(btn);
    return { style: cs.borderTopStyle, width: cs.borderTopWidth, color: cs.color, svg: getComputedStyle(btn.querySelector('svg')!).color };
  });
  expect(state.style).not.toBe('dashed');
  expect(state.width).toBe('0px');
  expect(state.color).toBe('rgb(66, 95, 125)');
  expect(state.svg).toBe('rgb(66, 95, 125)');
});

test('hover, press and the margin mark only transition compositable properties on the v2.5 tokens', async ({ page }) => {
  await open(page);
  await selectFirstParagraph(page);
  await page.locator('.hl-dot[data-color="rose"]').click();
  await expect(page.locator('#margin-markers .margin-mark[data-color="rose"]')).toHaveCount(1);

  const read = await page.evaluate(() => {
    const transitions = (selector: string, pseudo?: string) => {
      const el = document.querySelector(selector)!;
      const cs = getComputedStyle(el, pseudo);
      return { property: cs.transitionProperty, duration: cs.transitionDuration, easing: cs.transitionTimingFunction };
    };
    return {
      marginBefore: transitions('.margin-mark', '::before'),
      margin: transitions('.margin-mark'),
      dot: transitions('.hl-dot'),
      dotBefore: transitions('.hl-dot', '::before'),
      zenBtn: transitions('.zen-btn'),
      pillAction: transitions('#excerpt-btn'),
    };
  });
  expect(read.marginBefore.property).not.toContain('inline-size');
  expect(read.marginBefore.property).toBe('transform, opacity');
  expect(read.marginBefore.duration).toBe('0.14s, 0.14s');
  expect(read.marginBefore.easing).toBe('cubic-bezier(0.22, 1, 0.36, 1), cubic-bezier(0.22, 1, 0.36, 1)');
  expect(read.margin.property).toBe('transform, opacity');
  for (const [name, value] of Object.entries(read)) {
    expect(value.property, name).not.toContain('background-color');
    expect(value.property, name).not.toContain('border-color');
    expect(value.property, name).not.toContain('box-shadow');
    expect(value.property, name).not.toContain('color');
    // An element without a transition reports the initial `ease`; anything that does transition
    // must sit on one of the three v2.5 curves.
    if (value.duration !== '0s') {
      expect(value.easing, name).toContain('cubic-bezier');
      expect(value.easing, name).not.toContain('linear');
    }
  }
  // The ink dot itself no longer carries a transition: its colour and frame change at once and the
  // press / hover scale lives on the button.
  expect(read.dotBefore.property).toBe('all');
  expect(read.dotBefore.duration).toBe('0s');
  expect(read.dot.property).toBe('transform');
  expect(read.dot.duration).toBe('0.14s');
});

test('the warm filter declares exit in its base state and enter when switched on', async ({ page }) => {
  await open(page);
  const read = () =>
    page.evaluate(() => {
      const cs = getComputedStyle(document.querySelector('#warm-filter')!);
      return { state: document.documentElement.dataset.warmFilter, duration: cs.transitionDuration, easing: cs.transitionTimingFunction };
    });
  const base = await read();
  expect(base.state).toBe('no');
  expect(base.duration).toBe('0.1s');
  expect(base.easing).toBe('cubic-bezier(0.2, 0, 1, 0.9)');

  await command(page, { version: 1, session: 'lane-css', request_id: 2, kind: 'configure', theme: { ...theme, warm_filter: true }, mode: 'scrolled' });
  await expect.poll(async () => (await read()).state).toBe('yes');
  const on = await read();
  expect(on.duration).toBe('0.14s');
  expect(on.easing).toBe('cubic-bezier(0.22, 1, 0.36, 1)');
});

test('the paper grain is a static layer that stays out of the text column', async ({ page }) => {
  await open(page);
  const read = () =>
    page.evaluate(() => {
      const grain = document.querySelector<HTMLElement>('#paper-grain')!;
      const cs = getComputedStyle(grain);
      return {
        display: cs.display,
        opacity: Number(cs.opacity),
        animationName: cs.animationName,
        transitionDuration: cs.transitionDuration,
        mask: cs.maskImage,
        own: document.getAnimations().filter((a) => (a.effect as any)?.target === grain).length,
        timeDriven: document.getAnimations().filter((a) => a.timeline === document.timeline).length,
      };
    });

  // 纸纹层本轮已接线（reader.ts 写 html[data-grain]），默认开启；这里先确认显式关掉时整层不画，
  // 再打开量它的静态契约。
  await page.evaluate(() => {
    document.documentElement.dataset.grain = 'no';
  });
  const off = await read();
  expect(off.display).toBe('none');

  await page.evaluate(() => {
    document.documentElement.dataset.grain = 'yes';
  });
  await page.waitForTimeout(400);
  const on = await read();
  expect(on.display).toBe('block');
  expect(on.opacity).toBeLessThanOrEqual(0.035);
  expect(on.animationName).toBe('none');
  expect(on.transitionDuration).toBe('0s');
  expect(on.own).toBe(0);
  // Static: a resting reader with the grain on schedules no time-driven animation at all.
  expect(on.timeDriven).toBe(0);
  // The tile is a self-authored feTurbulence mask and the column band is masked out.
  expect(on.mask).toContain('data:image/svg+xml');
  expect(on.mask).toContain('feTurbulence');
  expect(on.mask).toContain('linear-gradient');

  await page.evaluate(() => {
    document.documentElement.dataset.reducedMotion = 'yes';
  });
  expect((await read()).display).toBe('none');
  await page.evaluate(() => {
    delete document.documentElement.dataset.reducedMotion;
    document.documentElement.dataset.grain = 'no';
  });
  expect((await read()).display).toBe('none');

  await page.emulateMedia({ forcedColors: 'active' });
  await page.evaluate(() => {
    document.documentElement.dataset.grain = 'yes';
  });
  expect((await read()).display).toBe('none');
  await page.emulateMedia({ forcedColors: 'none' });
});

test('the ambient light is masked out of the reading column', async ({ page }) => {
  await open(page);
  const mask = await page.evaluate(() => getComputedStyle(document.querySelector('#ambient-light')!).maskImage);
  expect(mask).toContain('linear-gradient');
  expect(mask).toContain('rgba(0, 0, 0, 0)');
  const width = await page.evaluate(() => document.documentElement.style.getPropertyValue('--glow-width'));
  expect(width).toBe('680px');
});
