import { test, expect, Page } from '@playwright/test';

// 阅读面行为 lane（web-ts）：跨章划线、听书条幂等、滚动收口、墨条几何、当前墨色、
// 正文元素规格包、内容文档 lang / DPUB role、摘录上下文句。
// 只读真实渲染：所有断言都来自 iframe 里的真实 DOM / getComputedStyle / getBoundingClientRect。

const theme = {
  paper: '#FAF6EA',
  text: '#353E35',
  accent: '#536A49',
  font: 'serif',
  font_size: 20,
  line_height: 1.9,
  width: 720,
  reduced_motion: true,
};

let requestSeq = 1;
async function command(page: Page, value: Record<string, unknown>) {
  const request_id = ++requestSeq;
  await page.evaluate(
    ([payload, id]) => (window as any).glowReceive({ version: 1, session: 'test', request_id: id, ...(payload as object) }),
    [value, request_id] as const,
  );
}

async function open(page: Page, settings: Record<string, unknown> = theme, mode: 'scrolled' | 'paginated' = 'scrolled') {
  await page.goto('/index.html?session=test');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')))
    .toBeTruthy();
  await command(page, { kind: 'open', url: '/book.epub', theme: settings, mode });
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened')), { timeout: 30000 })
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

test('跨章选区拆成每章一条划线，写入幂等，不再只留第一章那一段', async ({ page }) => {
  await open(page);
  // 滚到章节交界：第一章最后一段与第二章同时在视口内。连续模式的 manager 只渲染够得着的视图，
  // 而且容器底部留有滚动余量，所以先滚到底把第二章的视图带出来，等两个视图都在，再把两章的
  // 交界滚到视口中间（直接滚到 scrollHeight 底会把第一章整章推出视口，实测如此）。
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
  // 交界真的在视口内：第一章与第二章的视图都与阅读容器相交。
  await expect
    .poll(() =>
      page.evaluate(() => {
        const frames = Array.from(document.querySelectorAll('#reader iframe')) as HTMLIFrameElement[];
        const reader = document.querySelector('#reader')!.getBoundingClientRect();
        const first = frames[0].getBoundingClientRect();
        const last = frames[frames.length - 1].getBoundingClientRect();
        return first.top < reader.bottom - 1 && first.bottom > reader.top + 1 && last.top < reader.bottom - 1 && last.bottom > reader.top + 1;
      }),
    )
    .toBe(true);
  await page.waitForTimeout(400);

  const selectBothChapters = () =>
    page.evaluate(() => {
      const frames = Array.from(document.querySelectorAll('#reader iframe')) as HTMLIFrameElement[];
      const first = frames[0].contentDocument!;
      const last = frames[frames.length - 1].contentDocument!;
      const tail = first.getElementById('p110')!;
      const head = last.querySelector('p')!;
      for (const [doc, el] of [
        [first, tail],
        [last, head],
      ] as const) {
        const range = doc.createRange();
        range.selectNodeContents(el);
        const selection = doc.getSelection()!;
        selection.removeAllRanges();
        selection.addRange(range);
      }
      head.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
    });

  await selectBothChapters();
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('.hl-dot[data-color="sage"]').click();

  const first = await events(page, 'highlight');
  expect(first.length).toBe(2);
  expect(first.some((e: any) => e.text.includes('第 109 段'))).toBe(true);
  expect(first.some((e: any) => e.text.includes('希望像一粒种子'))).toBe(true);
  expect(new Set(first.map((e: any) => e.cfi)).size).toBe(2);
  expect(new Set(first.map((e: any) => e.cfi.split('!')[0])).size).toBe(2);
  for (const e of first) {
    expect(e.cfi).toMatch(/^epubcfi\(/);
    expect(e.color).toBe('sage');
    expect(e.open_note).toBe(false);
  }
  await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(2);
  await expect(page.locator('#margin-markers .margin-mark[data-color="sage"]')).toHaveCount(2);
  await expect(page.locator('#live-feedback')).toHaveText('已跨 2 章留下划线');

  // 幂等：同一对选区再划一次，墨痕与边标不增加。
  await selectBothChapters();
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('.hl-dot[data-color="sage"]').click();
  const second = await events(page, 'highlight');
  expect(second.length).toBe(4);
  expect(new Set(second.map((e: any) => e.cfi)).size).toBe(2);
  await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(2);
  await expect(page.locator('#margin-markers .margin-mark[data-color="sage"]')).toHaveCount(2);
  expect((await events(page, 'error')).length).toBe(0);
});

test('睡眠定时重发同一句时不再申请帧', async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__rafCount = 0;
    const original = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback: FrameRequestCallback) => {
      (window as any).__rafCount += 1;
      return original(callback);
    };
  });
  await open(page);
  const sentence = '今天有些疲惫。';
  await command(page, { kind: 'tts_highlight', text: sentence, chapter: '第一章 窗边', state: 'playing', rate: 1, sleep_remaining_secs: 90 });
  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar')).toHaveClass(/is-visible/);
  await page.waitForTimeout(600);
  const before = await page.evaluate(() => (window as any).__rafCount);

  // 宿主在睡眠定时期间每秒重发同一条（只有 sleep_remaining_secs 在变）。
  for (let i = 1; i <= 5; i++) {
    await command(page, { kind: 'tts_highlight', text: sentence, chapter: '第一章 窗边', state: 'playing', rate: 1, sleep_remaining_secs: 90 - i });
  }
  await page.waitForTimeout(400);
  const after = await page.evaluate(() => (window as any).__rafCount);
  expect(after).toBe(before);
  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar-sleep')).toHaveText('01:25');
  // 换一句仍然要申请一帧（进入帧）并重新高亮。
  await command(page, { kind: 'tts_highlight', text: '让文字陪你坐一会儿。', chapter: '第一章 窗边', state: 'playing', rate: 1, sleep_remaining_secs: 84 });
  await expect(page.locator('#tts-bar-text')).toHaveText('让文字陪你坐一会儿。');
  await expect.poll(() => page.evaluate(() => (window as any).__rafCount)).toBeGreaterThan(before);
});

test('滚动事件里不读布局，单帧布局读取不随事件数增长', async ({ page }) => {
  await page.addInitScript(() => {
    const counter = { reads: 0 };
    (window as any).__layoutReads = counter;
    const patch = (win: Window) => {
      const targets: [any, string[]][] = [
        [win.Element.prototype, ['getBoundingClientRect', 'getClientRects']],
        [win.Range.prototype, ['getBoundingClientRect', 'getClientRects']],
      ];
      for (const [proto, names] of targets) {
        for (const name of names) {
          const original = proto[name];
          if (original.__glowCounted) continue;
          const wrapped = function (this: unknown, ...args: unknown[]) {
            counter.reads += 1;
            return original.apply(this, args);
          };
          wrapped.__glowCounted = true;
          proto[name] = wrapped;
        }
      }
    };
    patch(window);
    (window as any).__glowPatchFrames = () => {
      for (const frame of Array.from(document.querySelectorAll('iframe'))) {
        try {
          if (frame.contentWindow) patch(frame.contentWindow as Window);
        } catch {
          // detached frame
        }
      }
    };
  });
  await open(page);
  await page.evaluate(() => (window as any).__glowPatchFrames());
  await page.waitForTimeout(600);

  const burst = (count: number) =>
    page.evaluate(async (n) => {
      const container = document.querySelector('.epub-container')!;
      const start = (window as any).__layoutReads.reads;
      for (let i = 0; i < n; i++) container.dispatchEvent(new Event('scroll'));
      const during = (window as any).__layoutReads.reads - start;
      await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      await new Promise<void>((resolve) => setTimeout(resolve, 150));
      return { during, total: (window as any).__layoutReads.reads - start };
    }, count);

  const small = await burst(4);
  await page.waitForTimeout(400);
  const large = await burst(40);
  console.log(`scroll layout reads: 4 events -> during=${small.during} total=${small.total}; 40 events -> during=${large.during} total=${large.total}`);
  expect(small.during).toBe(0);
  expect(large.during).toBe(0);
  // 收口帧必须真的做了布局读取，否则「不随事件数增长」会被一个什么都不做的实现骗过。
  // 实测一次收口帧里：reader 自己的锚点捕获（容器 / 阅读面 / 视图 / 首个可见元素 / 文本节点 /
  // 二分定位）约 7 次 getBoundingClientRect，epub.js 的 manager.update + reportLocation 另加
  // 约 7 次，合计 14；原来写的 20 是按估算写的，从未跑过（见 docs/lanes/web-fix.md）。
  expect(small.total).toBeGreaterThanOrEqual(6);
  expect(large.total).toBeLessThanOrEqual(Math.ceil(small.total * 1.5));
  expect((await events(page, 'error')).length).toBe(0);
});

test('墨条不与下一行文字包围盒相交（行首、行尾、跨行、章末）', async ({ page }) => {
  await open(page);
  const frame = await chapterFrame(page);
  const cases = ['line-start', 'line-end', 'multi-line-reversed', 'chapter-end'] as const;
  for (const which of cases) {
    await frame.evaluate((kind) => {
      const selection = getSelection()!;
      selection.removeAllRanges();
      if (kind === 'chapter-end') {
        const el = document.getElementById('p110')!;
        el.scrollIntoView({ block: 'end' });
        const text = el.firstChild!;
        const range = document.createRange();
        range.setStart(text, (text.textContent || '').length - 10);
        range.setEnd(text, (text.textContent || '').length);
        selection.addRange(range);
        el.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
        return;
      }
      const p1 = document.getElementById('p1')!;
      const p2 = document.getElementById('p2')!;
      const t1 = p1.firstChild!;
      const t2 = p2.firstChild!;
      if (kind === 'line-start') {
        const range = document.createRange();
        range.setStart(t1, 0);
        range.setEnd(t1, 12);
        selection.addRange(range);
      } else if (kind === 'line-end') {
        const range = document.createRange();
        range.setStart(t1, (t1.textContent || '').length - 10);
        range.setEnd(t1, (t1.textContent || '').length);
        selection.addRange(range);
      } else {
        selection.setBaseAndExtent(t2, (t2.textContent || '').length, t1, 0);
      }
      p1.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
    }, which);
    await expect(page.locator('#selection-pill')).toBeVisible();
    await page.waitForTimeout(160);
    const probe = await page.evaluate(() => (window as any).__glowLayoutProbe());
    console.log(
      `pill[${which}] rect=${JSON.stringify(probe.pillRect)} lineAbove=${JSON.stringify(probe.lineAbove)} lineBelow=${JSON.stringify(probe.lineBelow)} coveredText=${probe.coveredTextByPill}`,
    );
    expect(probe.pillOpen, which).toBe(true);
    expect(probe.overlapPillVsLines, which).toBeLessThanOrEqual(0.01);
    expect(probe.overlapPillVsLineAbove, which).toBeLessThanOrEqual(0.01);
    expect(probe.overlapPillVsLineBelow, which).toBeLessThanOrEqual(0.01);
    expect(probe.pillRect.left, which).toBeGreaterThanOrEqual(0);
    expect(probe.pillRect.top, which).toBeGreaterThanOrEqual(0);
    expect(probe.pillRect.right, which).toBeLessThanOrEqual(probe.viewport.width);
    expect(probe.pillRect.bottom, which).toBeLessThanOrEqual(probe.viewport.height);
    if (which !== 'chapter-end') {
      expect(probe.lineAbove, which).not.toBeNull();
      expect(probe.lineBelow, which).not.toBeNull();
    }
    await page.keyboard.press('Escape');
    await expect(page.locator('#selection-pill')).toBeHidden();
  }
  expect((await events(page, 'error')).length).toBe(0);
});

test('当前墨色写在 aria-pressed 上，并跨刷新记住', async ({ page }) => {
  await open(page);
  const pressed = () =>
    page.evaluate(() =>
      Array.from(document.querySelectorAll<HTMLButtonElement>('.hl-dot'))
        .filter((dot) => dot.getAttribute('aria-pressed') === 'true')
        .map((dot) => dot.dataset.color),
    );
  expect(await pressed()).toEqual(['amber']);

  const frame = await chapterFrame(page);
  const select = (id: string) =>
    frame.evaluate((pid) => {
      const el = document.getElementById(pid)!;
      const range = document.createRange();
      range.selectNodeContents(el);
      const selection = getSelection()!;
      selection.removeAllRanges();
      selection.addRange(range);
      el.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
    }, id);

  await select('p1');
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('.hl-dot[data-color="rose"]').click();
  expect(await pressed()).toEqual(['rose']);
  // 收条后仍可读：按下的墨点不依赖墨条是否打开。
  await expect(page.locator('#selection-pill')).toBeHidden();
  expect(await pressed()).toEqual(['rose']);

  await select('p2');
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('.hl-dot[data-color="sage"]').click();
  expect(await pressed()).toEqual(['sage']);

  await open(page);
  expect(await pressed()).toEqual(['sage']);
});

test('内容文档补 lang，epub:type 映射 DPUB role，出版方已有值不被覆盖', async ({ page }) => {
  await open(page);
  const frame = await chapterFrame(page);
  expect(await frame.evaluate(() => document.documentElement.getAttribute('lang'))).toBe('zh-CN');
  expect(await frame.evaluate(() => document.documentElement.getAttribute('xml:lang'))).toBeNull();

  const injected = await frame.evaluate(() => {
    const body = document.body;
    const before = body.childElementCount;
    const add = (id: string, epubType: string, text: string, extra: Record<string, string> = {}) => {
      const el = document.createElement('span');
      el.id = id;
      el.setAttribute('epub:type', epubType);
      for (const [name, value] of Object.entries(extra)) el.setAttribute(name, value);
      el.textContent = text;
      body.appendChild(el);
      return el;
    };
    add('pb-text', 'pagebreak', '12');
    add('pb-title', 'pagebreak', '', { title: '34' });
    add('pb-empty', 'pagebreak', '');
    add('ch', 'chapter', '章节');
    add('fn', 'footnote', '注脚');
    add('en', 'endnote', '尾注');
    add('lm', 'bodymatter', '正文');
    add('cv', 'cover', '封面');
    add('author-role', 'chapter', '作者已给 role', { role: 'note' });
    add('multi', 'pagebreak chapter', '7');
    document.documentElement.setAttribute('lang', 'en');
    return { before, after: body.childElementCount };
  });
  expect(injected.after).toBe(injected.before + 10);

  await command(page, { kind: 'restore' });
  await expect.poll(() => frame.evaluate(() => document.getElementById('ch')?.getAttribute('role') ?? '')).toBe('doc-chapter');

  const roles = await frame.evaluate(() => {
    const read = (id: string) => {
      const el = document.getElementById(id)!;
      return { role: el.getAttribute('role'), label: el.getAttribute('aria-label'), tag: el.tagName };
    };
    return {
      pbText: read('pb-text'),
      pbTitle: read('pb-title'),
      pbEmpty: read('pb-empty'),
      ch: read('ch'),
      fn: read('fn'),
      en: read('en'),
      lm: read('lm'),
      cv: read('cv'),
      authorRole: read('author-role'),
      multi: read('multi'),
      lang: document.documentElement.getAttribute('lang'),
      childCount: document.body.childElementCount,
    };
  });
  expect(roles.pbText).toEqual({ role: 'doc-pagebreak', label: '12', tag: 'SPAN' });
  expect(roles.pbTitle).toEqual({ role: 'doc-pagebreak', label: '34', tag: 'SPAN' });
  expect(roles.pbEmpty.role).toBe('doc-pagebreak');
  expect(roles.pbEmpty.label).toBeNull();
  expect(roles.ch.role).toBe('doc-chapter');
  expect(roles.fn.role).toBe('doc-footnote');
  expect(roles.en.role).toBeNull();
  expect(roles.lm.role).toBeNull();
  expect(roles.cv.role).toBeNull();
  expect(roles.authorRole.role).toBe('note');
  expect(roles.multi.role).toBe('doc-pagebreak');
  expect(roles.multi.label).toBe('7');
  // 出版方的 lang 不被覆盖；不新增任何包裹元素（CFI 子节点索引不变）。
  expect(roles.lang).toBe('en');
  expect(roles.childCount).toBe(injected.after);
  expect((await events(page, 'error')).length).toBe(0);
});

test('摘录带前后各一句上下文，总长有上限，书名出处不变', async ({ page }) => {
  await open(page, { ...theme, book_title: '测试样书' });
  const frame = await chapterFrame(page);
  const latestCopy = () => page.evaluate(() => ((window as any).__events ?? []).filter((e: any) => e.kind === 'copy').at(-1) ?? null);

  // 1) 句中选区：补上前后各一句。
  await frame.evaluate(() => {
    const text = document.getElementById('p1')!.firstChild!;
    const value = text.textContent || '';
    const needle = 'The light falls gently across the page.';
    const start = value.indexOf(needle);
    const range = document.createRange();
    range.setStart(text, start);
    range.setEnd(text, start + needle.length);
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    document.getElementById('p1')!.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('#excerpt-btn').click();
  const withContext = await latestCopy();
  expect(withContext.text).toBe(
    '「第 0 段：一个人也可以慢慢读书。The light falls gently across the page. 字体、行距和窗口可以变化，故事里的位置应该被记住。」—— 《测试样书》',
  );
  expect(withContext.cfi).toMatch(/^epubcfi\(/);

  // 2) 整段选区：前后都没有句子可补，输出与原来逐字一致。
  await frame.evaluate(() => {
    const el = document.getElementById('p0')!;
    const range = document.createRange();
    range.selectNodeContents(el);
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
    el.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
  await page.locator('#excerpt-btn').click();
  expect((await latestCopy()).text).toBe('「今天有些疲惫。让文字陪你坐一会儿。」—— 《测试样书》');

  // 3) 超长选区：不补上下文，也不截断选区本身。
  await frame.evaluate(() => {
    const first = document.getElementById('p1')!.firstChild!;
    const last = document.getElementById('p6')!.firstChild!;
    const selection = getSelection()!;
    selection.removeAllRanges();
    selection.setBaseAndExtent(first, 6, last, 20);
    document.getElementById('p1')!.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
  const selected = await frame.evaluate(() => getSelection()!.toString().trim());
  expect(selected.length).toBeGreaterThan(300);
  await page.locator('#excerpt-btn').click();
  const long = await latestCopy();
  expect(long.text).toBe(`「${selected}」—— 《测试样书》`);
  expect((await events(page, 'error')).length).toBe(0);
});

test('正文元素规格包：引用块 2em、表格只留 1px 12% 横线且可横向滚动、链接非悬停不下划线、行内 code 4px', async ({ page }) => {
  await open(page);
  const frame = await chapterFrame(page);
  const computed = await frame.evaluate(() => {
    const body = document.body;
    body.insertAdjacentHTML(
      'beforeend',
      `<figure id="probe-figure"><figcaption id="probe-figcaption">图注一行</figcaption></figure>
       <table id="probe-table"><thead><tr><th id="probe-th">表头</th><th>表头二</th></tr></thead><tbody><tr><td id="probe-td">单元格</td><td>单元格二</td></tr></tbody></table>
       <table id="probe-wide"><tbody><tr>${'<td>宽表单元格</td>'.repeat(40)}</tr></tbody></table>
       <pre id="probe-pre"><code id="probe-pre-code">const x = 1;</code></pre>
       <p id="probe-inline">行内 <code id="probe-code">code</code> 与 <a id="probe-link" href="#x">链接</a><sup id="probe-sup">1</sup></p>
       <blockquote id="probe-quote">引用的一行</blockquote>
       <hr id="probe-hr">
       <ruby id="probe-ruby">汉<rt id="probe-rt">hàn</rt></ruby>`,
    );
    const cs = (id: string) => getComputedStyle(document.getElementById(id)!);
    const table = document.getElementById('probe-wide') as HTMLElement;
    return {
      quotePadding: cs('probe-quote').paddingInlineStart,
      quoteFont: cs('probe-quote').fontSize,
      quoteBorder: cs('probe-quote').borderInlineStartWidth,
      quoteBorderColor: cs('probe-quote').borderInlineStartColor,
      tdPadding: cs('probe-td').padding,
      tdBorders: [cs('probe-td').borderTopWidth, cs('probe-td').borderRightWidth, cs('probe-td').borderBottomWidth, cs('probe-td').borderLeftWidth],
      tdBorderColor: cs('probe-td').borderBottomColor,
      tdWrap: cs('probe-td').overflowWrap,
      tableDisplay: cs('probe-table').display,
      tableCollapse: cs('probe-table').borderCollapse,
      wideOverflowX: cs('probe-wide').overflowX,
      wideScrolls: table.scrollWidth > table.clientWidth,
      wideFits: table.clientWidth <= document.body.clientWidth,
      preRadius: cs('probe-pre').borderRadius,
      preOverflowX: cs('probe-pre').overflowX,
      preCodeRadius: cs('probe-pre-code').borderRadius,
      codeRadius: cs('probe-code').borderRadius,
      codeFont: cs('probe-code').fontSize,
      inlineFont: cs('probe-inline').fontSize,
      linkDecoration: cs('probe-link').textDecorationLine,
      supFont: cs('probe-sup').fontSize,
      supWeight: cs('probe-sup').fontWeight,
      hrBorders: [cs('probe-hr').borderTopWidth, cs('probe-hr').borderRightWidth, cs('probe-hr').borderBottomWidth, cs('probe-hr').borderLeftWidth],
      hrColor: cs('probe-hr').borderTopColor,
      rtFont: cs('probe-rt').fontSize,
      rubyPosition: cs('probe-ruby').rubyPosition,
      figcaptionFont: cs('probe-figcaption').fontSize,
      figcaptionAlign: cs('probe-figcaption').textAlign,
      figureMargin: cs('probe-figure').marginTop,
      bodyFont: getComputedStyle(body).fontSize,
    };
  });
  const em = (value: string) => parseFloat(value);
  expect(em(computed.quotePadding)).toBeCloseTo(em(computed.quoteFont) * 2, 1);
  expect(computed.quoteBorder).toBe('1px');
  expect(computed.quoteBorderColor).toMatch(/\/ 0\.12\)$/);
  expect(computed.tdPadding).toBe('6px 10px');
  expect(computed.tdBorders).toEqual(['0px', '0px', '1px', '0px']);
  expect(computed.tdBorderColor).toMatch(/\/ 0\.12\)$/);
  expect(computed.tdWrap).toBe('break-word');
  expect(computed.tableDisplay).toBe('block');
  expect(computed.tableCollapse).toBe('collapse');
  expect(computed.wideOverflowX).toBe('auto');
  expect(computed.wideScrolls).toBe(true);
  expect(computed.wideFits).toBe(true);
  expect(computed.preRadius).toBe('6px');
  expect(computed.preOverflowX).toBe('auto');
  expect(computed.preCodeRadius).toBe('0px');
  expect(computed.codeRadius).toBe('4px');
  expect(em(computed.codeFont)).toBeCloseTo(em(computed.inlineFont) * 0.9, 1);
  expect(computed.linkDecoration).toBe('none');
  expect(em(computed.supFont)).toBeCloseTo(em(computed.inlineFont) * 0.72, 1);
  expect(computed.supWeight).toBe('500');
  expect(computed.hrBorders).toEqual(['1px', '0px', '0px', '0px']);
  expect(computed.hrColor).toMatch(/\/ 0\.12\)$/);
  expect(em(computed.rtFont)).toBeCloseTo(em(computed.bodyFont) * 0.5, 1);
  expect(computed.rubyPosition).toBe('over');
  expect(em(computed.figcaptionFont)).toBeCloseTo(em(computed.bodyFont) * 0.82, 1);
  expect(computed.figcaptionAlign).toBe('center');
  expect(em(computed.figureMargin)).toBeCloseTo(em(computed.bodyFont) * 1.6, 1);
  expect((await events(page, 'error')).length).toBe(0);
});
