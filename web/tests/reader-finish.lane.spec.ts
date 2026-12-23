import { test, expect, Page } from '@playwright/test';

// 阅读面收尾 lane（reader-finish）：纸纹层接线、墨条在原生操作时收条、跨章「跨 N 章」标签。
// 只读真实渲染：纸纹的断言来自 iframe 的真实 getComputedStyle 与截图像素（不是读声明），
// 收条与标签的断言来自真实事件（视口 resize / 焦点离开 / visibilitychange）。

const theme = {
  paper: '#FAF6EA',
  text: '#353E35',
  accent: '#536A49',
  font: 'serif',
  font_size: 20,
  line_height: 1.9,
  width: 720,
  reduced_motion: false,
};

let requestSeq = 1;
async function command(page: Page, value: Record<string, unknown>) {
  const request_id = ++requestSeq;
  await page.evaluate(
    ([payload, id]) => (window as any).glowReceive({ version: 1, session: 'test', request_id: id, ...(payload as object) }),
    [value, request_id] as const,
  );
}

async function open(page: Page, settings: Record<string, unknown> = theme, query = '') {
  await page.goto(`/index.html?session=test${query}`);
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')))
    .toBeTruthy();
  await command(page, { kind: 'open', url: '/book.epub', theme: settings, mode: 'scrolled' });
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened')), { timeout: 60000 })
    .toBeTruthy();
}

async function events(page: Page, kind: string) {
  return page.evaluate((target) => ((window as any).__events ?? []).filter((e: any) => e.kind === target), kind);
}

async function chapterFrame(page: Page) {
  const frame = page.frames().find((f) => f.parentFrame() !== null);
  if (!frame) throw new Error('chapter iframe missing');
  return frame;
}

async function selectFirstParagraph(page: Page) {
  const frame = await chapterFrame(page);
  await frame.evaluate(() => {
    const p = document.querySelector('p')!;
    const range = document.createRange();
    range.selectNodeContents(p);
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    p.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
}

/** 截图像素探针：在空白页里把 PNG 画回 canvas 再读像素，不引入任何图像依赖。 */
async function readPixels(page: Page, png: Buffer, points: { x: number; y: number }[]) {
  const helper = await page.context().newPage();
  try {
    await helper.goto('about:blank');
    return await helper.evaluate(
      async ({ b64, pts }) => {
        const img = new Image();
        img.src = `data:image/png;base64,${b64}`;
        await img.decode();
        const canvas = document.createElement('canvas');
        canvas.width = img.width;
        canvas.height = img.height;
        const ctx = canvas.getContext('2d')!;
        ctx.drawImage(img, 0, 0);
        return (pts as { x: number; y: number }[]).map((p) => Array.from(ctx.getImageData(Math.round(p.x), Math.round(p.y), 1, 1).data));
      },
      { b64: png.toString('base64'), pts: points },
    );
  } finally {
    await helper.close();
  }
}

/** 一块矩形里最暗的像素（用来找字形笔画），以及其中「偏红」的像素数。 */
async function scanRect(page: Page, png: Buffer, rect: { x: number; y: number; width: number; height: number }) {
  const helper = await page.context().newPage();
  try {
    await helper.goto('about:blank');
    return await helper.evaluate(
      async ({ b64, r }) => {
        const img = new Image();
        img.src = `data:image/png;base64,${b64}`;
        await img.decode();
        const canvas = document.createElement('canvas');
        canvas.width = img.width;
        canvas.height = img.height;
        const ctx = canvas.getContext('2d')!;
        ctx.drawImage(img, 0, 0);
        const x = Math.max(0, Math.round(r.x));
        const y = Math.max(0, Math.round(r.y));
        const width = Math.max(1, Math.round(r.width));
        const height = Math.max(1, Math.round(r.height));
        const data = ctx.getImageData(x, y, width, height).data;
        let darkest = [255, 255, 255, 255];
        let darkestLuma = Infinity;
        let reddish = 0;
        for (let i = 0; i < data.length; i += 4) {
          const [pr, pg, pb] = [data[i], data[i + 1], data[i + 2]];
          if (pr > 200 && pg < 90 && pb < 90) reddish += 1;
          const luma = pr * 0.2126 + pg * 0.7152 + pb * 0.0722;
          if (luma < darkestLuma) {
            darkestLuma = luma;
            darkest = [pr, pg, pb, data[i + 3]];
          }
        }
        return { darkest, reddish, total: data.length / 4 };
      },
      { b64: png.toString('base64'), r: rect },
    );
  } finally {
    await helper.close();
  }
}

test('纸纹层默认开启：宿主与章节 iframe 都有静态层，纹理在文字之下，无任何动画', async ({ page }) => {
  await open(page);
  const frame = await chapterFrame(page);

  // 宿主层：开关写上了，层在画，强度 ≤ 3.5% 墨色，静止态没有任何动画。
  const host = await page.evaluate(() => {
    const layer = document.querySelector<HTMLElement>('#paper-grain')!;
    const cs = getComputedStyle(layer);
    const animations = document.getAnimations();
    return {
      grain: document.documentElement.dataset.grain,
      eink: document.documentElement.dataset.eink,
      display: cs.display,
      opacity: Number(cs.opacity),
      maskImage: cs.maskImage || (cs as any).webkitMaskImage,
      animationName: cs.animationName,
      grainAnimations: animations.filter((animation) => (animation.effect as any)?.target === layer).length,
      totalAnimations: animations.length,
    };
  });
  expect(host.grain).toBe('yes');
  expect(host.eink).toBe('no');
  expect(host.display).toBe('block');
  expect(host.opacity).toBeGreaterThan(0);
  expect(host.opacity).toBeLessThanOrEqual(0.035);
  expect(host.maskImage).toContain('data:image/svg+xml');
  expect(host.animationName).toBe('none');
  expect(host.grainAnimations).toBe(0);

  // 章节 iframe：同一块 tile 注入进去了，画在 body::before、z-index:-1，body 自己仍是不透明纸色。
  const inner = await frame.evaluate(() => {
    const root = document.documentElement;
    const before = getComputedStyle(document.body, '::before');
    const body = getComputedStyle(document.body);
    return {
      grain: root.dataset.grain,
      grainBody: root.dataset.grainBody,
      content: before.content,
      position: before.position,
      zIndex: before.zIndex,
      opacity: Number(before.opacity),
      backgroundColor: before.backgroundColor,
      maskImage: before.maskImage || (before as any).webkitMaskImage,
      bodyBackground: body.backgroundColor,
      bodyIsolation: body.isolation,
      // 章节文档里不允许存在任何动画 / 过渡对象（纸纹层是静态层）。
      animations: document.getAnimations().map((animation) => ({
        pseudo: (animation.effect as any)?.pseudoElement ?? null,
        tag: (animation.effect as any)?.target?.tagName ?? null,
      })),
    };
  });
  expect(inner.grain).toBe('yes');
  expect(inner.grainBody).toBe('free');
  expect(inner.content).toBe('""');
  expect(inner.position).toBe('fixed');
  expect(inner.zIndex).toBe('-1');
  expect(inner.opacity).toBeGreaterThan(0);
  expect(inner.opacity).toBeLessThanOrEqual(0.035);
  expect(inner.maskImage).toContain('data:image/svg+xml');
  // 纸色仍由 body 画（章节版式与既有断言不变），纹理只在这层纸色之上、文字之下。
  expect(inner.bodyBackground).toBe('rgb(250, 246, 234)');
  expect(inner.bodyIsolation).toBe('isolate');
  expect(inner.animations).toEqual([]);

  // 真实渲染：开 / 关两层在同一个空白点上必须给出不同像素（层真的被画出来了）。
  // 打开书时正文会落在恢复位置（实测 iframe 顶部在视口上方约 70px），先回到页首再量坐标。
  await page.evaluate(() => {
    const container = document.querySelector('.epub-container') as HTMLElement;
    container.scrollTop = 0;
  });
  await page.waitForTimeout(300);
  const geometry = await page.evaluate(() => {
    const frameEl = document.querySelector<HTMLElement>('#reader iframe')!;
    const rect = frameEl.getBoundingClientRect();
    return { left: rect.left, top: rect.top, right: rect.right };
  });
  // 正文栏居中且限宽，iframe 右侧是没有任何文字的纸面（不取滚动条那一条）。
  const blankPoint = { x: geometry.right - 60, y: Math.max(geometry.top, 0) + 40 };
  const withGrain = await page.screenshot();
  await page.evaluate(() => {
    document.documentElement.dataset.grain = 'no';
  });
  const frameEl = page.frames().find((f) => f.parentFrame() !== null)!;
  await frameEl.evaluate(() => {
    document.documentElement.dataset.grain = 'no';
  });
  const withoutGrain = await page.screenshot();
  const [on] = await readPixels(page, withGrain, [blankPoint]);
  const [off] = await readPixels(page, withoutGrain, [blankPoint]);
  expect(on).not.toEqual(off);

  // 纹理永远在文字之下：把同一层换成实心红、去掉 mask 后重拍——纸面变红，字形笔画仍是墨色。
  await page.evaluate(() => {
    document.documentElement.dataset.grain = 'yes';
  });
  await frameEl.evaluate(() => {
    document.documentElement.dataset.grain = 'yes';
    const style = document.createElement('style');
    style.id = 'probe-grain-order';
    style.textContent =
      'html[data-grain="yes"][data-grain-body="free"] body::before{background-color:rgb(255,0,0);opacity:1;-webkit-mask-image:none;mask-image:none}';
    document.head.append(style);
  });
  const textRect = await frameEl.evaluate(() => {
    const p = document.querySelector('p')!;
    const r = p.getBoundingClientRect();
    return { left: r.left, top: r.top, width: r.width, height: r.height };
  });
  const probeShot = await page.screenshot();
  const [blankProbe] = await readPixels(page, probeShot, [blankPoint]);
  expect(blankProbe[0]).toBeGreaterThan(200);
  expect(blankProbe[1]).toBeLessThan(90);
  const scan = await scanRect(page, probeShot, {
    x: geometry.left + textRect.left,
    y: geometry.top + textRect.top,
    width: textRect.width,
    height: textRect.height,
  });
  // 段落里存在未被红色盖住的墨色笔画：红色层在文字下面。
  expect(scan.darkest[0]).toBeLessThan(120);
  expect(scan.reddish).toBeGreaterThan(0);
  expect((await events(page, 'error')).length).toBe(0);
});

test('纸纹层在主题减动 / 系统减动 / 强制颜色 / GLOW_EINK 下整层消失', async ({ page }) => {
  // ① 主题「减少动效」
  await open(page, { ...theme, reduced_motion: true });
  let host = await page.evaluate(() => ({
    grain: document.documentElement.dataset.grain,
    display: getComputedStyle(document.querySelector<HTMLElement>('#paper-grain')!).display,
  }));
  expect(host.grain).toBe('no');
  expect(host.display).toBe('none');
  let frame = await chapterFrame(page);
  let inner = await frame.evaluate(() => ({
    grain: document.documentElement.dataset.grain,
    content: getComputedStyle(document.body, '::before').content,
  }));
  expect(inner.grain).toBe('no');
  expect(inner.content).toBe('none');

  // ② 系统减动（主题未开减动）：媒体查询变化后同步一次，不需要重开书。
  await open(page, { ...theme, reduced_motion: false });
  expect(await page.evaluate(() => document.documentElement.dataset.grain)).toBe('yes');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.grain)).toBe('no');
  frame = await chapterFrame(page);
  await expect.poll(() => frame.evaluate(() => document.documentElement.dataset.grain)).toBe('no');
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.grain)).toBe('yes');

  // ③ 强制颜色
  await page.emulateMedia({ forcedColors: 'active' });
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.grain)).toBe('no');
  host = await page.evaluate(() => ({
    grain: document.documentElement.dataset.grain,
    display: getComputedStyle(document.querySelector<HTMLElement>('#paper-grain')!).display,
  }));
  expect(host.display).toBe('none');
  frame = await chapterFrame(page);
  await expect.poll(() => frame.evaluate(() => getComputedStyle(document.body, '::before').content)).toBe('none');
  await page.emulateMedia({ forcedColors: 'none' });

  // ④ GLOW_EINK（宿主环境变量随 WebView 地址带过来）
  await open(page, { ...theme, reduced_motion: false }, '&eink=1');
  host = await page.evaluate(() => ({
    grain: document.documentElement.dataset.grain,
    eink: document.documentElement.dataset.eink,
    display: getComputedStyle(document.querySelector<HTMLElement>('#paper-grain')!).display,
  }));
  expect(host.eink).toBe('yes');
  expect(host.grain).toBe('no');
  expect(host.display).toBe('none');
  expect((await events(page, 'error')).length).toBe(0);
});

test('容器尺寸变化 / 窗口失焦 / 页面隐藏都会收掉微墨条，且不产生持续帧', async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__rafCount = 0;
    const original = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback: FrameRequestCallback) => {
      (window as any).__rafCount += 1;
      return original(callback);
    };
  });
  await open(page);

  // ① 容器尺寸变化（侧栏展开 / 抽屉开合让 WebView 矩形变化）
  await selectFirstParagraph(page);
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.setViewportSize({ width: 1024, height: 720 });
  await expect(page.locator('#selection-pill')).toBeHidden();
  // 选区本身留在章节里（与 WebView 内滚动收条一致），只是墨条不再悬在一个已经失效的坐标上。
  const frame = await chapterFrame(page);
  expect(await frame.evaluate(() => Boolean(getSelection() && !getSelection()!.isCollapsed))).toBe(true);

  // ② 窗口失焦。headless Chromium 不会因为另一个页面被带到前台而让本页失焦（实测 bringToFront
  //    之后两页 document.hasFocus() 仍为 true、且不触发 blur），所以这里派发窗口 blur 事件；
  //    「焦点进入章节 iframe 不算失焦」这半边用真实的焦点切换验证。
  await page.setViewportSize({ width: 1280, height: 800 });
  await selectFirstParagraph(page);
  await expect(page.locator('#selection-pill')).toBeVisible();
  const focusFrame = await chapterFrame(page);
  await focusFrame.evaluate(() => window.focus());
  await page.waitForTimeout(200);
  // 焦点真的进了章节 iframe：墨条必须留着（读者正在这一章里选字）。
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.evaluate(() => {
    (document.activeElement as HTMLElement | null)?.blur?.();
    window.dispatchEvent(new Event('blur'));
  });
  await expect(page.locator('#selection-pill')).toBeHidden();

  // ③ 页面隐藏
  await selectFirstParagraph(page);
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.evaluate(() => {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => true });
    Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => 'hidden' });
    document.dispatchEvent(new Event('visibilitychange'));
  });
  await expect(page.locator('#selection-pill')).toBeHidden();

  // 收条之后静止：不再申请任何帧（收条本身是事件驱动的）。
  await page.evaluate(() => {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => false });
    Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => 'visible' });
  });
  await page.waitForTimeout(600);
  const before = await page.evaluate(() => (window as any).__rafCount);
  await page.waitForTimeout(1000);
  const after = await page.evaluate(() => (window as any).__rafCount);
  expect(after - before).toBe(0);
  expect((await events(page, 'error')).length).toBe(0);
});

test('跨章选区在墨条上显示「跨 N 章」，N 是这一笔实际写出的条数', async ({ page }) => {
  await open(page);
  // 与 reader-ts.lane.spec.ts 相同的确定性前置：先滚到底带出第二章视图，再把两章交界滚到视口中间。
  await page.evaluate(() => {
    const container = document.querySelector('.epub-container') as HTMLElement;
    container.scrollTop = container.scrollHeight - container.clientHeight;
  });
  await expect
    .poll(() => page.evaluate(() => document.querySelectorAll('#reader iframe').length), { timeout: 15000 })
    .toBeGreaterThanOrEqual(2);
  await page.evaluate(() => {
    const container = document.querySelector('.epub-container') as HTMLElement;
    const frames = document.querySelectorAll('#reader iframe');
    const boundary = frames[0].getBoundingClientRect().bottom - container.getBoundingClientRect().top + container.scrollTop;
    container.scrollTop = Math.round(boundary - container.clientHeight / 2);
  });
  await page.waitForTimeout(400);

  // 单章选区：不显示标签。
  const first = page.frames().find((f) => f.parentFrame() !== null)!;
  await first.evaluate(() => {
    const el = document.getElementById('p1')!;
    const range = document.createRange();
    range.selectNodeContents(el);
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    el.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
  await expect(page.locator('#pill-scope')).toBeHidden();

  // 跨两章：标签写着这一笔会写出的条数。
  await page.evaluate(() => {
    const frames = Array.from(document.querySelectorAll('#reader iframe')) as HTMLIFrameElement[];
    const head = frames[0].contentDocument!;
    const tail = frames[frames.length - 1].contentDocument!;
    const tailEl = head.getElementById('p110')!;
    const headEl = tail.querySelector('p')!;
    for (const [doc, el] of [
      [head, tailEl],
      [tail, headEl],
    ] as const) {
      const range = doc.createRange();
      range.selectNodeContents(el);
      const selection = doc.getSelection()!;
      selection.removeAllRanges();
      selection.addRange(range);
    }
    headEl.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
  await expect(page.locator('#pill-scope')).toBeVisible();
  await expect(page.locator('#pill-scope')).toHaveText('跨 2 章');

  // 写入之后标签保持「本次实际写出的条数」，与发出的 highlight 事件数一致。
  await page.locator('.hl-dot[data-color="sage"]').click();
  const written = await events(page, 'highlight');
  expect(written.length).toBe(2);
  await expect(page.locator('#pill-scope')).toHaveText('跨 2 章');
  await expect(page.locator('#live-feedback')).toHaveText('已跨 2 章留下划线');
  expect((await events(page, 'error')).length).toBe(0);
});
