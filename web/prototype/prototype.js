import { RainWindow } from './rain.js';

// Three Study layouts (A editorial / B immersive / C one-window-one-page) and
// one end-to-end reading loop. All state is intentionally memory-only.
const params = new URLSearchParams(location.search);
const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
const esc = (value = '') => String(value).replace(/[&<>'"]/g, (char) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', "'": '&#39;', '"': '&quot;' })[char]);

const iconPaths = {
  library: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H11v17H6.5A2.5 2.5 0 0 0 4 22Z"/><path d="M20 5.5A2.5 2.5 0 0 0 17.5 3H13v17h4.5A2.5 2.5 0 0 1 20 22Z"/>',
  book: '<path d="M4 19.5V5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0 0 4h13"/><path d="M8 7h7"/>',
  note: '<path d="M5 3h14v18H5z"/><path d="M9 8h6M9 12h6M9 16h4"/>',
  pen: '<path d="m14 5 5 5M4 20l4.5-1 11-11a2.1 2.1 0 0 0-3-3l-11 11Z"/><path d="m13 20 7-7"/>',
  footnote: '<path d="M5 4h14v16H5z"/><path d="M9 8h6M9 12h4"/><path d="M8 20v2m8-2v2"/>',
  echo: '<path d="M4 12a8 8 0 0 1 14-5M20 12a8 8 0 0 1-14 5"/><path d="m18 3 .2 4-4 .2M6 21l-.2-4 4-.2"/>',
  close: '<path d="m6 6 12 12M18 6 6 18"/>',
  arrow: '<path d="M5 12h14m-5-5 5 5-5 5"/>',
  back: '<path d="m15 5-7 7 7 7"/>',
  sliders: '<path d="M4 7h9m4 0h3M4 17h3m4 0h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
  upload: '<path d="M12 16V4m-4 4 4-4 4 4M5 15v5h14v-5"/>',
  focus: '<path d="M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5"/>',
  type: '<path d="M4 5h16M9 5v14m6-14v14M7 19h4m2 0h4"/>',
  moon: '<path d="M20 15.5A8.5 8.5 0 0 1 8.5 4 8.5 8.5 0 1 0 20 15.5Z"/>',
  guide: '<circle cx="12" cy="12" r="9"/><path d="M9.8 9a2.4 2.4 0 1 1 3.3 2.2c-.8.4-1.1.9-1.1 1.8M12 17h.01"/>',
  more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  download: '<path d="M12 3v12m-4-4 4 4 4-4M4 19h16"/>',
  lock: '<rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',
  check: '<path d="m5 12 4 4L19 6"/>',
  next: '<path d="m9 5 7 7-7 7"/>',
  play: '<path d="m8 5 11 7-11 7Z"/>',
  pause: '<path d="M8 5v14M16 5v14"/>',
  volume: '<path d="M5 10v4h4l5 4V6L9 10Z"/><path d="M17 9a4 4 0 0 1 0 6"/>',
  prev: '<path d="m15 5-7 7 7 7"/>',
};
const icon = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${iconPaths[name] || iconPaths.book}</svg>`;

const chapters = [
  { title: '一　把今天放在门外', paras: [
    '窗边有一盏小灯。它不问你今天完成了多少事，也不催你赶到明天。',
    '你把包放下，听见鞋底的雨水在地板上留下很轻的一声。世界还在外面向前走，但这张椅子愿意等一等你。',
    '今天有些疲惫。那些没有回复的消息、没有做完的事，像口袋里捡来的小石子，走了一整天，才觉出重量。',
    '你不必马上把石子变成花。先坐下来，把肩膀放松一点。',
    '书在手边。读一行也好，只看一眼窗外也好。这段时间没有要交给谁的成绩。',
  ] },
  { title: '二　森林没有催促', paras: [
    '清晨的森林从不一起醒来。一片叶子先接住光，另一片还在背阴处，慢慢晾干昨夜的雨。',
    '你也曾为自己的迟缓感到迷茫。别人好像总能准确地说出目的地，而你的地图上，还有大片空白。',
    '可是空白不一定是错误。有时它只是给新的道路留着位置。',
    '沿着小路走，脚边的草把露水留在裤脚上。你想，今天能走到这里，也已经是一次出发。',
    '不需要在每一个岔路口证明自己。听一听风，看看天色，再迈出下一步。',
  ] },
  { title: '三　一封没有寄出的信', paras: [
    '有时，孤独不是身边没有人，而是想说的话在心里绕了一圈，又回到原来的地方。',
    '你在纸上写：我有一点失落。写完以后，句子安静地待在那里，并没有因此变得更重。',
    '承认一种感受，不是向它认输。只是给它一张椅子，让它不用一直站在门口敲门。',
    '窗外有人经过。有人停下来系鞋带，有人抬头认一棵树。原来每个人都有自己的停顿。',
    '你没有把信寄出去，却把纸折好，放进书里。某一天，未来的你会翻到这里，知道此刻的自己曾认真生活。',
  ] },
  { title: '四　慢慢长大的事', paras: [
    '桌上的枝条在水里长出了细小的根。你每天都看它，却说不出变化发生在哪一秒。',
    '成长也许就是这样：并不总有值得宣告的时刻，但某次回头，你发现自己已经能温柔地说出“不”。',
    '曾经让你慌张的事，今天仍然不容易。只是你开始知道，可以求助，可以休息，可以明天再试。',
    '小屋里的灯亮起来。它照不到很远，但足够照清眼前的一页。',
  ] },
  { title: '五　明天的种子', paras: [
    '雨停了。屋檐最后一滴水，落进院子里的泥土。',
    '希望有时不是“所有事情都会变好”，而是“此刻，还有一件小事可以让我愿意留下来看看”。',
    '也许是一杯温水，也许是书里一个尚未读完的故事，也许是你给朋友发去的那句“今天有空吗”。',
    '不用替明天做保证。把这一粒种子放好，已经足够。',
  ] },
  { title: '六　合上书以后', paras: [
    '你终于合上书。书签留在这里，像一条小路上的记号。',
    '这一晚没有发生惊天动地的事。你只是读了几页，听见了自己的心，给它留了一点空间。',
    '小灯还亮着。下次想来的时候，故事会从这里继续。',
    '全书完。这是微光阅读为演示而创作的完整短篇，可自由用于本项目测试和展示。',
  ] },
];

const books = [
  { title: '在林间，慢慢来', author: '微光原创短篇', cover: '在林间', className: 'cover-forest', status: '在读 · 第二章' },
  { title: '赤壁夜游集', author: '苏轼 · 公版经典', cover: '赤壁', className: 'cover-red', status: '想读' },
  { title: '星灯与慢邮局', author: '微光原创故事', cover: '星灯', className: 'cover-blue', status: '想读' },
  { title: '雨夜煮茶手记', author: '微光生活随笔', cover: '煮茶', className: 'cover-straw', status: '想读' },
];

const memoryRecords = [
  { id: 'memory-1', text: '今天有些疲惫。那些没有回复的消息、没有做完的事，像口袋里捡来的小石子。', note: '不用马上好起来，也可以先休息。', date: '去年冬日', source: '本书 · 第一章' },
  { id: 'memory-2', text: '你不必马上把石子变成花。先坐下来，把肩膀放松一点。', note: '那时的我，允许自己先停一会儿。', date: '去年冬日', source: '本书 · 第一章' },
  { id: 'memory-3', text: '给未知的地图留一点空白，不必急着知道所有答案。', note: '原来我也曾为“不知道”留过位置。', date: '上月', source: '一则旧随笔' },
];
const motionQuery = matchMedia('(prefers-reduced-motion: reduce)');
const radioStations = [
  { id: 'lofi-rain', frequency: '88.6', name: '雨夜书房声景', line: '窗外落着细雨，慢一点也没关系，今晚的节拍只陪你放空。', source: '原创程序声景 · 檐下细雨', scene: 'asset:scene-night.png' },
  { id: 'midnight-jazz', frequency: '91.2', name: '午夜壁炉微光', line: '昏黄台灯下，听壁炉里柴火轻轻作响，慢慢把紧绷放下。', source: '原创程序声景 · 炉火轻响', scene: 'asset:scene-lantern.png' },
  { id: 'glow-night-talk', frequency: '94.2', name: '微光深夜夜话', line: '看书累了就闭上眼吧，今晚我在这里，陪你听听风声和几句轻柔的话。', source: '深夜夜话 · 语音流程预览', scene: 'asset:scene-spirited.png' },
  { id: 'book-echo-fm', frequency: '99.9', name: '书页回声私人台', line: '那些曾经打动过你的句子，今夜化成电波，轻轻回到耳边。', source: '书页回声 · 本地内容预览', scene: 'asset:scene-kiki.png' },
];

const state = {
  view: 'study',
  variant: ['A', 'B', 'C'].includes(params.get('variant')) ? params.get('variant') : 'C',
  studyTab: 'shelf',
  shelfFilter: 'all',
  moodPick: '疲惫',
  chapter: 1,
  fontSize: 20,
  leading: 1.9,
  measure: 680,
  focus: false,
  typography: false,
  drawer: null,
  selectedText: '',
  rain: { intensity: 0.58, mist: 0.32, refraction: 0.46 },
  rainScene: 'fluid',
  reducedMotion: motionQuery.matches,
  staticMode: false,
  ambientMotion: false,
  space: 'light',
  sound: false,
  radioStation: 0,
  radioVolume: 0.4,
  radioReturn: 'reader',
  radioMixer: false,
  stationDrawer: false,
  draft: '',
  filter: 'all',
  privateMode: false,
  modal: null,
  completion: false,
  ticketQuote: null,
  guideStep: 0,
  guideScene: '雨夜书房',
  guideMood: '有点疲惫',
  entries: [
    { id: 'sample-1', kind: 'highlight', date: '昨夜', title: '一句留下来的话', text: '不需要在每一个岔路口证明自己。听一听风，看看天色，再迈出下一步。', source: '《在林间，慢慢来》 · 第二章', chapter: 1 },
    { id: 'sample-2', kind: 'mood', date: '三天前', title: '此刻随笔', text: '今天没有读很多，但那一段让我慢了下来。这样也很好。', source: '写于自己的书房' },
    { id: 'sample-3', kind: 'highlight', date: '去年冬日', title: '来自过去的一页', text: '你不必马上把石子变成花。先坐下来，把肩膀放松一点。', source: '《在林间，慢慢来》 · 第一章', chapter: 0 },
  ],
};

let rain = null;
let savedRange = null;
let toastTimer = null;
let lastFocused = null;
let audio = null;
let entrySequence = 0;

function renderShell() {
  $('#sidebar').innerHTML = `
    <div class="brand">
      <div class="brand-mark">${icon('book')}</div>
      <div><div class="brand-name">微光</div><div class="brand-sub">读书，慢慢来</div></div>
    </div>
    <nav class="nav-list">
      ${[['study', 'library', '书房'], ['reader', 'book', '书页'], ['journal', 'note', '手账']].map(([view, ico, label]) => `
        <button class="nav-item" type="button" data-action="nav-${view}" ${state.view === view ? 'aria-current="page"' : ''}>
          <span data-icon="${ico}">${icon(ico)}</span><span>${label}</span>
        </button>`).join('')}
    </nav>
    <div class="sidebar-foot">
      <button class="utility-item" type="button" data-action="open-guide"><span>${icon('guide')}</span><span>首次入座</span></button>
      <button class="utility-item" type="button" data-action="open-more"><span>${icon('sliders')}</span><span>偏好与导出</span></button>
    </div>`;
  renderDock();
  document.body.dataset.focus = String(state.focus && state.view === 'reader');
  document.body.dataset.view = state.view;
  document.body.dataset.space = state.space;
  document.body.dataset.reducedMotion = String(state.reducedMotion);
}

function renderDock() {
  $('#ambient-dock').innerHTML = `
    <button class="sound-toggle" type="button" data-action="toggle-sound" aria-pressed="${state.sound}" aria-label="${state.sound ? '关闭雨声' : '播放轻声雨声'}">
      <span class="sound-bars" aria-hidden="true"><i></i><i></i><i></i></span>
      <span class="sound-copy"><strong>窗边雨声</strong><small>${state.sound ? '正在轻声播放' : '默认安静'}</small></span>
    </button>
    <button class="radio-entry" type="button" data-action="open-radio"><span>${icon('echo')}</span><span>深夜电台</span></button>`;
}

function renderVariantSwitcher() {
  const show = params.get('review') === '1' && state.view === 'study';
  const switcher = $('#variant-switcher');
  switcher.hidden = !show;
  if (!show) return;
  const names = { A: '纸上书房', B: '沉浸夜景', C: '一窗一页' };
  switcher.innerHTML = `
    <button type="button" data-action="variant-prev" aria-label="上一个方案">${icon('prev')}</button>
    <span class="variant-title">结构原型</span>
    ${['A', 'B', 'C'].map((key) => `<button type="button" data-action="set-variant" data-value="${key}" aria-pressed="${state.variant === key}">${key} ${names[key]}</button>`).join('')}
    <button type="button" data-action="variant-next" aria-label="下一个方案">${icon('next')}</button>`;
}

function syncRadioPlayback() {
  const button = $('[data-action="radio-play"]');
  if (!button) return;
  button.innerHTML = icon(state.sound ? 'pause' : 'play');
  button.setAttribute('aria-pressed', String(state.sound));
  button.setAttribute('aria-label', state.sound ? '暂停电台' : '播放电台');
}

function studyTabs() {
  return `<div class="tabs study-tabs" role="tablist" aria-label="书房内容">
    ${[['shelf', '我的书架'], ['discover', '今晚读得完'], ['inbox', '慢读箱']].map(([key, label]) => `
      <button class="tab" type="button" role="tab" data-action="study-tab" data-value="${key}" aria-selected="${state.studyTab === key}">${label}</button>`).join('')}
  </div>`;
}

function rainWindow(immersive = false) {
  return `
    <canvas id="rain-canvas" class="rain-canvas" aria-label="可擦拭雾气的雨窗，动态不会进入正文"></canvas>
    ${immersive ? '<div class="immersive-shade"></div>' : '<div class="window-frame" aria-hidden="true"></div>'}
    <div class="rain-caption"><strong>窗外，细雨</strong></div>
    <button class="rain-fab" type="button" data-action="toggle-rain-panel" aria-expanded="false" aria-controls="rain-panel" aria-label="调整雨窗">${icon('sliders')}</button>
    <section id="rain-panel" class="rain-panel" aria-label="雨窗控制" hidden>
      <div class="rain-panel-head"><strong>只调这扇窗</strong><div><button class="text-button" type="button" data-action="reset-rain">复位</button><button class="icon-button" type="button" data-action="toggle-rain-panel" aria-label="收起雨窗控制">${icon('close')}</button></div></div>
      ${[['intensity', '雨势'], ['mist', '雾气'], ['refraction', '折射']].map(([key, label]) => `
        <div class="rain-control"><label for="rain-${key}">${label}</label><output id="rain-${key}-value">${Math.round(state.rain[key] * 100)}%</output>
          <input id="rain-${key}" data-rain="${key}" type="range" min="0" max="1" step="0.01" value="${state.rain[key]}" aria-label="${label}">
        </div>`).join('')}
      <div class="rain-scene-row segmented" aria-label="窗景类型">
        <button type="button" data-action="rain-scene" data-value="fluid" aria-pressed="${state.rainScene === 'fluid'}">暮光</button>
        <button type="button" data-action="rain-scene" data-value="night" aria-pressed="${state.rainScene === 'night'}">月夜</button>
      </div>
      <label class="rain-upload">${icon('upload')}选择本地图片或视频<input id="rain-upload" type="file" accept="image/png,image/jpeg,image/webp,image/gif,video/mp4,video/webm"></label>
      <label class="static-toggle" for="ambient-motion">窗景微动<input id="ambient-motion" type="checkbox" ${state.ambientMotion ? 'checked' : ''}></label>
    </section>`;
}

function bookRows() {
  let indexed = books.map((book, index) => ({ book, index }));
  if (state.shelfFilter === 'reading') indexed = indexed.filter(({ index }) => index === 0);
  if (state.shelfFilter === 'want') indexed = indexed.filter(({ index }) => index !== 0);
  if (state.studyTab === 'discover') {
    const orders = { '疲惫': [0, 3, 2, 1], '睡前': [2, 0, 3, 1], '独处': [1, 0, 2, 3] };
    indexed.sort((a, b) => orders[state.moodPick].indexOf(a.index) - orders[state.moodPick].indexOf(b.index));
  }
  if (!indexed.length) return '<div class="journal-empty">这一格还空着，不需要特意填满。</div>';
  return `<div class="book-list">${indexed.map(({ book, index }) => {
    const content = `<span class="mini-cover ${book.className}">${book.cover}</span>
      <span class="book-row-copy"><strong>${book.title}</strong><span>${book.author}</span></span>
      <span class="book-row-state">${index === 0 ? `在读 · 第 ${state.chapter + 1} 章` : book.status}</span>`;
    return index === 0
      ? `<button class="book-row" type="button" data-action="start-reading" aria-label="继续阅读《${book.title}》">${content}</button>`
      : `<div class="book-row">${content}</div>`;
  }).join('')}</div>`;
}

function studyC() {
  const chapter = chapters[state.chapter];
  return `<div class="study-shell">
    <header class="study-heading"><div><h1>接着读，不必赶。</h1></div><span class="study-date">${new Intl.DateTimeFormat('zh-CN', { month: 'long', day: 'numeric' }).format(new Date())}</span><button class="icon-button mobile-more" type="button" data-action="open-more" aria-label="更多偏好与导出">${icon('more')}</button></header>
    ${studyTabs()}
    <div class="study-primary">
      <section class="continue-page" aria-labelledby="continue-title">
        <div class="current-label">正在读</div>
        <div class="book-heading-line"><div><h2 id="continue-title">在林间，慢慢来</h2><p class="chapter-name">${chapter.title}</p></div><span data-icon="book">${icon('book')}</span></div>
        <p class="continue-excerpt">${chapter.paras[1]}</p>
        <div class="continue-actions">
          <button class="primary-button" type="button" data-action="start-reading">从上次那一页继续${icon('arrow')}</button>
          <div class="reading-position"><div class="reading-position-label"><span>全书六章</span><span>第 ${state.chapter + 1} 章</span></div><div class="progress-track" style="--progress:${(state.chapter + 1) / chapters.length * 100}%"><span></span></div></div>
        </div>
      </section>
      <section class="rain-window" aria-label="书房窗景">${rainWindow()}</section>
    </div>
    <div class="library-lower">
      <section aria-labelledby="shelf-title"><div class="library-toolbar"><h2 id="shelf-title">书架上的几本</h2><div class="segmented" aria-label="书架筛选"><button type="button" data-action="shelf-filter" data-value="all" aria-pressed="${state.shelfFilter === 'all'}">全部</button><button type="button" data-action="shelf-filter" data-value="reading" aria-pressed="${state.shelfFilter === 'reading'}">在读</button><button type="button" data-action="shelf-filter" data-value="want" aria-pressed="${state.shelfFilter === 'want'}">想读</button></div></div>${bookRows()}</section>
      <aside class="rediscovery" aria-labelledby="rediscovery-title"><h2 id="rediscovery-title">过去夹进书里的一张纸</h2><div class="old-note"><blockquote>你不必马上把石子变成花。先坐下来，把肩膀放松一点。</blockquote><p>去年冬日</p><button class="text-button" type="button" data-action="open-rediscovery">回到这一页${icon('arrow')}</button></div></aside>
    </div>
  </div>`;
}

function studyA() {
  const chapter = chapters[state.chapter];
  return `<div class="paper-study">${studyTabs()}
    <section class="paper-intro"><span class="date-vertical">今夜的书桌<br>只放一本书</span><div><h1>在林间，<br>慢慢来</h1><p class="intro-chapter">${chapter.title}</p><blockquote>${chapter.paras[1]}</blockquote><button class="primary-button" type="button" data-action="start-reading">读一小段${icon('arrow')}</button></div></section>
    <section class="paper-library"><h2>藏书与旧纸条</h2><div>${bookRows()}<p class="paper-note">“你不必马上把石子变成花。”<br>这句话仍夹在去年的那一页。</p></div></section>
  </div>`;
}

function studyB() {
  const chapter = chapters[state.chapter];
  return `<section class="immersive-stage" aria-label="雨夜中的书房">
    ${rainWindow(true)}
    <div class="immersive-top">${studyTabs()}</div>
    <div class="immersive-content"><section class="immersive-book"><h1>在林间，<br>慢慢来</h1><p class="chapter-name">${chapter.title}</p><blockquote>${chapter.paras[1]}</blockquote><button class="primary-button" type="button" data-action="start-reading">回到那盏灯下${icon('arrow')}</button></section>
    <aside class="immersive-side"><h2>手边的书</h2>${bookRows()}</aside></div>
  </section>`;
}

function discoverView() {
  return `<div class="study-shell"><header class="study-heading"><div><h1>今晚，读得完。</h1><p>心绪只改变顺序，不让同一本书反复出现。</p></div></header>${studyTabs()}
    <div class="library-lower"><section class="continue-page"><div class="current-label">为此刻挑一篇</div><h2>在林间，慢慢来</h2><p class="chapter-name">原创散文 · 六章短篇</p><p class="continue-excerpt">书在手边。读一行也好，只看一眼窗外也好。这段时间没有要交给谁的成绩。</p><div class="continue-actions"><button class="primary-button" type="button" data-action="start-reading">读这一段${icon('arrow')}</button></div></section>
    <section><div class="section-title"><h2>同一座小书馆</h2><p>只改变排序</p></div><div class="segmented" aria-label="心绪排序">${['疲惫', '睡前', '独处'].map((mood) => `<button type="button" data-action="mood-pick" data-value="${mood}" aria-pressed="${state.moodPick === mood}">${mood}</button>`).join('')}</div>${bookRows()}</section></div></div>`;
}

function inboxView() {
  return `<div class="study-shell"><header class="study-heading"><div><h1>把好文章，慢慢读。</h1><p>网页与订阅只在这里等待，不催你清空。</p></div></header>${studyTabs()}
    <div class="journal-layout"><section class="journal-composer"><h2>收进一篇网页长文</h2><p class="composer-sub">提纯后在本地阅读，不带广告与弹窗。</p><label for="prototype-url">文章链接</label><input id="prototype-url" type="url" placeholder="https://…" style="width:100%;min-height:42px;padding:0 10px;border:1px solid var(--line);border-radius:8px;background:transparent;color:var(--ink)"><div class="composer-foot"><span class="privacy-note">只有点击后才访问链接</span><button class="primary-button" type="button" data-action="prototype-notice" data-message="原型不访问真实链接；正式版将在本地提纯并保存。">收进慢读箱</button></div></section>
    <section><div class="section-title"><h2>留给周末的三篇</h2><p>没有未读红点</p></div><div class="timeline"><article class="timeline-entry"><div class="entry-meta"><span>长文剪藏</span><span>留待周末</span></div><blockquote>城市散步与注意力</blockquote><p>已经提纯为离线书页，随时可以从第一段开始。</p></article><article class="timeline-entry"><div class="entry-meta"><span>订阅更新</span><span>慢慢来</span></div><blockquote>冬日窗台植物记</blockquote><p>订阅只安静送到这里，不推送提醒。</p></article></div></section></div></div>`;
}

function renderStudy() {
  if (state.studyTab === 'discover') return discoverView();
  if (state.studyTab === 'inbox') return inboxView();
  if (state.variant === 'A') return studyA();
  if (state.variant === 'B') return studyB();
  return studyC();
}

function paragraphHtml(text) {
  let html = esc(text);
  for (const entry of state.entries.filter((item) => item.kind === 'highlight' && item.chapter === state.chapter)) {
    const selected = esc(entry.text);
    if (selected.length > 3 && html.includes(selected)) html = html.replace(selected, `<mark class="reader-mark" role="button" tabindex="0" data-action="open-highlight" data-entry-id="${entry.id}">${selected}</mark>`);
  }
  return html;
}

function findMemory(text) {
  const stop = new Set(['自己', '一个', '可以', '只是', '已经', '我们', '没有', '不是', '知道', '看到', '时候', '今天', '明天']);
  const grams = (value) => {
    const chars = value.match(/\p{Script=Han}/gu) || [];
    const result = new Set();
    for (let i = 0; i < chars.length - 1; i += 1) {
      const gram = chars.slice(i, i + 2).join('');
      if (!stop.has(gram)) result.add(gram);
    }
    return result;
  };
  const selected = grams(text);
  return memoryRecords.map((memory) => {
    const shared = [...grams(memory.text)].filter((gram) => selected.has(gram));
    return { ...memory, score: shared.length, shared, themes: ['地图', '空白', '疲惫', '石子', '休息', '森林', '答案'].filter((keyword) => text.includes(keyword) && memory.text.includes(keyword)) };
  }).filter((memory) => memory.score > 0).sort((a, b) => b.score - a.score)[0] || null;
}

function readerDrawer() {
  if (!state.drawer) return '';
  const original = esc(state.selectedText || chapters[state.chapter].paras[0]);
  const selectedRaw = state.selectedText || chapters[state.chapter].paras[0];
  const footnote = selectedRaw.includes('空白')
    ? '这里的“空白”不是缺失，而是还没有被答案填满。它与本章的森林、雨和叶影放在一起，指向一种不必立刻知道目的地的状态。'
    : selectedRaw.includes('石子')
      ? '“石子”承接前文的疲惫，把一天里微小却持续累积的重量变成了可触摸的意象。'
      : '这段文字没有需要解释的专名或典故。保留原句即可，不必强行生成一条释义。';
  if (state.drawer === 'footnote') {
    return `<aside class="reader-drawer" aria-labelledby="drawer-title"><div class="drawer-head"><h2 id="drawer-title">纸边注脚</h2><button class="icon-button" data-action="close-drawer" aria-label="收起注脚">${icon('close')}</button></div><blockquote class="selected-original">${original}</blockquote><p>${footnote}</p><p class="local-explain">这是原型内置的本章注释。正式版会先给本地释义；只有主动点击 AI 解惑时，才说明并发送最小上下文。</p></aside>`;
  }
  const memory = findMemory(state.selectedText || chapters[state.chapter].paras[0]);
  return `<aside class="reader-drawer" aria-labelledby="drawer-title"><div class="drawer-head"><h2 id="drawer-title">文字有了回响</h2><button class="icon-button" data-action="close-drawer" aria-label="收起回响">${icon('close')}</button></div><blockquote class="selected-original">${original}</blockquote>${memory ? `<div class="memory-note"><span class="memory-date">${memory.date} · ${memory.source}</span><p>${memory.text}</p><p>当时你写：${memory.note}</p></div><p class="local-explain">和你之前写下的这句有相通之处：${memory.themes.join('、') || '相似的感受'}。只展示最相关的一条，没有上传书库。</p>` : '<div class="memory-note"><span class="memory-date">第一次相遇</span><p>以往的书页里，还没有与这句话相近的记忆。</p><p>不需要制造共鸣。你可以只留下原句，也可以写下此刻真正想到的事。</p></div>'}<div class="drawer-actions"><button class="primary-button" type="button" data-action="save-echo">把原句带到手账</button><button class="text-button" type="button" data-action="open-footnote">只看本章注脚</button></div></aside>`;
}

function typographyPanel() {
  if (!state.typography) return '';
  return `<section class="typography-panel" aria-labelledby="type-title"><div class="drawer-head"><h2 id="type-title">把这一页调舒服</h2><button class="icon-button" data-action="toggle-typography" aria-label="收起排版">${icon('close')}</button></div>
    ${[['fontSize', '正文字号', 16, 30, 1, 'px', state.fontSize], ['leading', '行距', 1.5, 2.2, 0.05, '', state.leading], ['measure', '版心宽度', 520, 780, 20, 'px', state.measure]].map(([key, label, min, max, step, unit, value]) => `
      <div class="typography-control"><label for="type-${key}">${label}<output id="type-${key}-value">${value}${unit}</output></label><input id="type-${key}" type="range" data-type="${key}" min="${min}" max="${max}" step="${step}" value="${value}"></div>`).join('')}
    <button class="text-button type-reset" type="button" data-action="reset-type">恢复这一本书的默认排版</button></section>`;
}

function completionCeremony() {
  if (state.chapter !== chapters.length - 1) return '';
  if (!state.completion) return '<div class="completion-inline"><p>这一晚的故事，到这里刚刚好。</p></div>';
  const highlights = state.entries.filter((entry) => entry.kind === 'highlight');
  const chosen = highlights.find((entry) => entry.id === state.ticketQuote);
  const today = new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date());
  return `<section class="completion-inline expanded" aria-labelledby="completion-title"><h2 id="completion-title">这一本，读到这里。</h2><p>选一句想带走的文字，其余的留在这里。</p><div class="completion-choices" role="group" aria-label="选择票根上的句子">${highlights.map((entry) => `<button class="completion-choice" type="button" data-action="choose-ticket-quote" data-value="${entry.id}" aria-pressed="${state.ticketQuote === entry.id}">${esc(entry.text)}</button>`).join('')}</div><div class="completion-ticket"><strong>在林间，慢慢来</strong><span>${today} · 完读纸签</span><blockquote>${chosen ? esc(chosen.text) : '先在上面选一句，票根只放你真正想留下的话。'}</blockquote></div><div class="modal-actions"><button class="primary-button" type="button" data-action="save-ticket" ${chosen ? '' : 'disabled'}>收进手账</button><button class="quiet-button" type="button" data-action="download-ticket" ${chosen ? '' : 'disabled'}>${icon('download')}保存票根</button></div></section>`;
}

function renderReader() {
  const chapter = chapters[state.chapter];
  const percent = Math.round((state.chapter + 1) / chapters.length * 100);
  return `<section class="reader-main" aria-label="阅读器">
    <header class="reader-header"><div class="reader-book-meta"><button class="icon-button" type="button" data-action="back-study" aria-label="回到书房">${icon('back')}</button><strong>在林间，慢慢来</strong><span>${chapter.title}</span></div>
      <div class="reader-actions"><button class="quiet-button" type="button" data-action="toggle-typography" aria-expanded="${state.typography}">${icon('type')}<span>排版</span></button><button class="quiet-button" type="button" data-action="toggle-focus" aria-pressed="${state.focus}">${icon('focus')}<span>${state.focus ? '退出专注' : '专注'}</span></button><button class="icon-button mobile-more" type="button" data-action="open-more" aria-label="更多偏好与导出">${icon('more')}</button></div>${typographyPanel()}</header>
    <button class="page-turn-zone prev" type="button" data-action="prev-chapter" aria-label="点击左缘翻到上一章" ${state.chapter === 0 ? 'disabled' : ''}></button><button class="page-turn-zone next" type="button" data-action="next-chapter" aria-label="点击右缘翻到下一章" ${state.chapter === chapters.length - 1 ? 'disabled' : ''}></button>
    <div class="reader-scroll" id="reader-scroll"><div class="reader-layout ${state.drawer ? 'has-drawer' : ''}"><article class="book-page" aria-labelledby="chapter-title"><div class="chapter-mark">第 ${state.chapter + 1} 章 · 共 ${chapters.length} 章</div><div class="book-copy" id="book-copy"><h1 id="chapter-title">${chapter.title}</h1>${chapter.paras.map((p) => `<p>${paragraphHtml(p)}</p>`).join('')}${state.chapter === 0 ? '<p class="reading-invitation">可以选中任意一句，留下一道墨痕，或听听它的回响。</p>' : ''}${completionCeremony()}</div></article>${readerDrawer()}</div></div>
    <footer class="reader-footer"><button class="text-button" type="button" data-action="prev-chapter" ${state.chapter === 0 ? 'disabled' : ''}>${icon('prev')}上一章</button>
      ${state.chapter === chapters.length - 1 ? `<button class="${state.completion ? 'quiet-button' : 'primary-button'} finish-book" type="button" data-action="${state.completion ? 'close-completion' : 'complete-book'}">${state.completion ? '收起仪式' : '合上书'}${icon('book')}</button>` : `<div class="page-progress"><span class="progress-chapter">第 ${state.chapter + 1} 章 · </span><span>${percent}%</span></div>`}
      <button class="text-button next" type="button" data-action="next-chapter" ${state.chapter === chapters.length - 1 ? 'disabled' : ''}>下一章${icon('next')}</button></footer>
  </section>`;
}

function filteredEntries() {
  if (state.filter === 'all') return state.entries;
  const kind = { sentence: 'highlight', mood: 'mood', ticket: 'ticket' }[state.filter];
  return state.entries.filter((entry) => entry.kind === kind);
}

function renderJournal() {
  const entries = filteredEntries();
  return `<div class="journal-shell"><header class="journal-header"><div><h1>文字留下的余温</h1><p>不必归类成某种情绪，先写下来就好。</p></div><button class="quiet-button" type="button" data-action="open-more">${icon('more')}<span>更多</span></button></header>
    <div class="journal-layout"><section class="journal-composer" aria-labelledby="composer-title"><h2 id="composer-title">写下此刻</h2><label class="sr-only" for="journal-draft">此刻想留下什么？</label><textarea id="journal-draft" maxlength="1000" placeholder="一句话也可以。">${esc(state.draft)}</textarea><div class="composer-foot"><span class="privacy-note"><span id="draft-count">${state.draft.length}</span> / 1000</span><button id="save-journal" class="primary-button" type="button" data-action="save-journal" ${state.draft.trim() ? '' : 'disabled'}>收进手账${icon('pen')}</button></div></section>
    <section aria-labelledby="timeline-title"><div class="timeline-head"><h2 id="timeline-title">被文字接住的时刻</h2><div class="segmented timeline-filters" aria-label="手账筛选">${[['all', '全部'], ['sentence', '句子'], ['mood', '随笔'], ['ticket', '完读']].map(([key, label]) => `<button type="button" data-action="journal-filter" data-value="${key}" aria-pressed="${state.filter === key}">${label}</button>`).join('')}</div></div>
    <div class="timeline">${entries.length ? entries.map((entry) => `<article class="timeline-entry" data-kind="${entry.kind}"><div class="entry-meta"><span>${entry.title}</span><span>${entry.date}</span></div><blockquote>${state.privateMode ? '这一段已被你轻轻遮住。' : esc(entry.text)}</blockquote><p>${state.privateMode ? '关闭私密遮罩后再阅读。' : esc(entry.source)}</p>${entry.chapter !== undefined && !state.privateMode ? `<button class="text-button entry-source" type="button" data-action="return-highlight" data-chapter="${entry.chapter}">回到书中这一段${icon('arrow')}</button>` : ''}</article>`).join('') : '<div class="journal-empty">这一类还空着。不需要特意填满。</div>'}</div></section></div></div>`;
}

function renderModal(shouldFocus = false) {
  const root = $('#modal-root');
  if (!state.modal) { root.innerHTML = ''; return; }
  if (state.modal === 'guide') {
    const steps = [
      { title: '先选一扇窗', sub: '光影可以随时换，不必选得完美。', choices: [['雨夜书房', '细雨与暖灯'], ['晴空书房', '薄云与晨光'], ['素纸书房', '只留纸与墨']], key: 'guideScene' },
      { title: '今晚想读什么', sub: '不是测试，也没有正确答案。', choices: [['有点疲惫', '一篇不催促的散文'], ['睡前片刻', '一个能读完的故事'], ['想独处', '几页安静的古文']], key: 'guideMood' },
    ];
    if (state.guideStep < 2) {
      const step = steps[state.guideStep];
      root.innerHTML = `<div class="modal-backdrop"><section class="modal-sheet" role="dialog" aria-modal="true" aria-labelledby="modal-title"><div class="modal-head"><h2 id="modal-title">${step.title}</h2><button class="icon-button" data-action="close-modal" aria-label="关闭入座指南">${icon('close')}</button></div><p>${step.sub}</p><div class="guide-steps">${step.choices.map(([label, sub]) => `<button class="guide-choice" type="button" data-action="guide-choice" data-key="${step.key}" data-value="${label}" aria-pressed="${state[step.key] === label}"><strong>${label}</strong><span>${sub}</span></button>`).join('')}</div><div class="guide-actions"><button class="text-button" type="button" data-action="close-modal">先随便看看</button><button class="primary-button" type="button" data-action="guide-next">下一步${icon('arrow')}</button></div></section></div>`;
    } else {
      root.innerHTML = `<div class="modal-backdrop"><section class="modal-sheet" role="dialog" aria-modal="true" aria-labelledby="modal-title"><div class="modal-head"><h2 id="modal-title">台灯已经点亮</h2><button class="icon-button" data-action="close-modal" aria-label="关闭入座指南">${icon('close')}</button></div><p>为你铺开了《在林间，慢慢来》。${esc(state.guideScene)}会在一旁，声音默认关闭。</p><div class="ticket"><h3>在林间，慢慢来</h3><span class="ticket-date">原创短篇 · 六章</span><blockquote>书在手边。读一行也好，只看一眼窗外也好。</blockquote><p>你的书房不需要打卡，也不会催促。</p></div><div class="guide-actions"><button class="text-button" type="button" data-action="guide-back">上一步</button><button class="primary-button" type="button" data-action="guide-finish">读一小段${icon('arrow')}</button></div></section></div>`;
    }
  } else if (state.modal === 'more') {
    root.innerHTML = `<div class="modal-backdrop"><section class="modal-sheet" role="dialog" aria-modal="true" aria-labelledby="modal-title"><div class="modal-head"><h2 id="modal-title">偏好与导出</h2><button class="icon-button" data-action="close-modal" aria-label="关闭偏好与导出">${icon('close')}</button></div><p>这些动作不必占据阅读和书写的首屏。</p><div class="drawer-actions"><button class="quiet-button" type="button" data-action="open-radio">${icon('echo')}进入深夜电台</button><button class="quiet-button" type="button" data-action="open-guide">${icon('guide')}体验首次入座</button><button class="quiet-button" type="button" data-action="toggle-space">${icon('moon')}${state.space === 'light' ? '切换到月夜窗景' : '切换到苔光窗景'}</button><button class="quiet-button" type="button" data-action="export-journal">${icon('download')}导出本地 Markdown</button><button class="quiet-button" type="button" data-action="toggle-privacy">${icon('lock')}${state.privateMode ? '关闭私密遮罩' : '开启私密遮罩'}</button><button class="quiet-button" type="button" data-action="toggle-reduced">${icon('moon')}${state.staticMode ? '恢复窗景动效权限' : '开启静帧护眼'}</button><button class="quiet-button" type="button" data-action="toggle-sound">${icon('echo')}${state.sound ? '关闭窗边雨声' : '播放轻声雨声'}</button></div><p class="local-explain">原型只导出内存中的示例手账，不读取真实书库，也不包含清空数据的快捷动作。</p></section></div>`;
  }
  if (shouldFocus) requestAnimationFrame(() => $('.modal-sheet button')?.focus());
}

function renderRadio() {
  const station = radioStations[state.radioStation];
  return `<section class="radio-main" aria-label="微光深夜电台">
    <canvas id="rain-canvas" class="radio-canvas" aria-label="电台雨窗舞台"></canvas>
    <div class="radio-scrim" aria-hidden="true"></div>
    <header class="radio-top"><button class="radio-glass-button" type="button" data-action="close-radio">${icon('back')}${state.radioReturn === 'reader' ? '返回阅读' : '回到书房'}</button><span class="radio-wordmark">微光深夜电台</span><button class="radio-glass-button" type="button" data-action="toggle-radio-reduced" aria-pressed="${state.staticMode || state.reducedMotion}">${icon('moon')}${state.reducedMotion ? '静帧中' : '静帧护眼'}</button></header>
    <main class="radio-copy"><span class="radio-frequency">${station.frequency} MHz</span><h1>${station.name}</h1><blockquote>${station.line}</blockquote><p>${station.source}</p></main>
    <nav class="radio-station-tools" aria-label="电台播放与频道">
      <button class="radio-play" type="button" data-action="radio-play" aria-pressed="${state.sound}" aria-label="${state.sound ? '暂停电台' : '播放电台'}">${icon(state.sound ? 'pause' : 'play')}</button>
      <button class="radio-tool" type="button" data-action="radio-prev" aria-label="上一个电台">${icon('prev')}</button>
      <button class="radio-tool" type="button" data-action="radio-next" aria-label="下一个电台">${icon('next')}</button>
      <button class="radio-tool" type="button" data-action="toggle-stations" aria-expanded="${state.stationDrawer}" aria-label="电台频段目录">${icon('library')}</button>
    </nav>
    <footer class="radio-footer"><button class="radio-glass-button" type="button" data-action="toggle-radio-mixer" aria-expanded="${state.radioMixer}">${icon('sliders')}雨窗调光</button><label class="radio-volume" for="radio-volume">${icon('volume')}<span>音量</span><input id="radio-volume" type="range" min="0" max="1" step="0.05" value="${state.radioVolume}"><output id="radio-volume-value">${Math.round(state.radioVolume * 100)}%</output></label><span class="radio-honesty">原型播放本地合成雨声，不冒充频道音乐或主播</span></footer>
    <section id="radio-mixer" class="radio-mixer" aria-label="电台雨窗调光" ${state.radioMixer ? '' : 'hidden'}><div class="rain-panel-head"><strong>雨窗调光</strong><button class="icon-button" data-action="toggle-radio-mixer" aria-label="收起调光">${icon('close')}</button></div>${[['intensity', '雨势'], ['mist', '雾气'], ['refraction', '折射']].map(([key, label]) => `<div class="rain-control"><label for="radio-${key}">${label}</label><output id="radio-${key}-value">${Math.round(state.rain[key] * 100)}%</output><input id="radio-${key}" data-rain="${key}" data-output="radio-${key}-value" type="range" min="0" max="1" step="0.01" value="${state.rain[key]}"></div>`).join('')}</section>
    <aside id="station-drawer" class="station-drawer" aria-label="选择电台频段" ${state.stationDrawer ? '' : 'hidden'}><div class="rain-panel-head"><strong>今晚的频段</strong><button class="icon-button" data-action="toggle-stations" aria-label="收起频段目录">${icon('close')}</button></div>${radioStations.map((item, index) => `<button class="station-choice" type="button" data-action="radio-station" data-value="${index}" aria-pressed="${index === state.radioStation}"><span>${item.frequency} MHz</span><strong>${item.name}</strong><small>${item.source}</small></button>`).join('')}</aside>
  </section>`;
}

function render(options = {}) {
  const previousReaderScroll = options.keepScroll === false ? 0 : $('#reader-scroll')?.scrollTop || 0;
  const active = document.activeElement;
  const focusSelector = active?.id
    ? `#${CSS.escape(active.id)}`
    : active?.dataset?.action
      ? `[data-action="${active.dataset.action}"]${active.dataset.value ? `[data-value="${active.dataset.value}"]` : ''}`
      : null;
  rain?.destroy();
  rain = null;
  hideSelection();
  renderShell();
  const main = $('#main');
  main.className = `main variant-${state.variant.toLowerCase()}`;
  main.innerHTML = state.view === 'study' ? renderStudy() : state.view === 'reader' ? renderReader() : state.view === 'radio' ? renderRadio() : renderJournal();
  document.documentElement.style.setProperty('--font-size', `${state.fontSize}px`);
  document.documentElement.style.setProperty('--leading', state.leading);
  document.documentElement.style.setProperty('--measure', `${state.measure}px`);
  renderVariantSwitcher();
  renderModal();
  if ($('#reader-scroll')) $('#reader-scroll').scrollTo({ top: previousReaderScroll, behavior: 'instant' });
  if (focusSelector) requestAnimationFrame(() => $(focusSelector)?.focus({ preventScroll: true }));
  const canvas = $('#rain-canvas');
  if (canvas) {
    rain = new RainWindow(canvas, {
      params: state.rain,
      scene: state.view === 'radio' ? radioStations[state.radioStation].scene : state.rainScene,
      reducedMotion: state.reducedMotion,
      animate: state.ambientMotion || state.sound,
      dark: state.view === 'radio' || state.space === 'dark',
    });
  }
}

function showToast(message) {
  clearTimeout(toastTimer);
  const toast = $('#toast');
  toast.textContent = message;
  toast.hidden = false;
  $('#live-region').textContent = message;
  toastTimer = setTimeout(() => { toast.hidden = true; }, 3200);
}

function hideSelection() {
  const tools = $('#selection-tools');
  tools.hidden = true;
  savedRange = null;
}

function showSelectionTools() {
  if (state.view !== 'reader' || state.modal) return;
  const selection = window.getSelection();
  const text = selection?.toString().trim();
  if (!text || !selection.rangeCount) { hideSelection(); return; }
  const range = selection.getRangeAt(0);
  if (!$('#book-copy')?.contains(range.commonAncestorContainer)) { hideSelection(); return; }
  state.selectedText = text;
  savedRange = range.cloneRange();
  const rect = range.getBoundingClientRect();
  const tools = $('#selection-tools');
  tools.hidden = false;
  const width = tools.offsetWidth;
  const left = Math.max(9, Math.min(window.innerWidth - width - 9, rect.left + rect.width / 2 - width / 2));
  const top = Math.max(9, Math.min(window.innerHeight - 60, rect.bottom + 10));
  tools.style.left = `${left}px`;
  tools.style.top = `${top}px`;
}

function saveHighlight() {
  const text = state.selectedText.trim();
  if (!text) return;
  const duplicate = state.entries.some((entry) => entry.kind === 'highlight' && entry.text === text && entry.chapter === state.chapter);
  if (!duplicate) {
    const entry = { id: `highlight-${++entrySequence}`, kind: 'highlight', date: '刚刚', title: '留下的墨痕', text, source: `《在林间，慢慢来》 · 第 ${state.chapter + 1} 章`, chapter: state.chapter };
    state.entries.unshift(entry);
    if (savedRange) {
      try {
        const mark = document.createElement('mark');
        mark.className = 'reader-mark';
        mark.setAttribute('role', 'button');
        mark.tabIndex = 0;
        mark.dataset.action = 'open-highlight';
        mark.dataset.entryId = entry.id;
        savedRange.surroundContents(mark);
      } catch { /* Cross-node selection is persisted and restored on next render. */ }
    }
  }
  window.getSelection()?.removeAllRanges();
  hideSelection();
  $('#live-region').textContent = duplicate ? '这句话已经有划线。' : '已留下划线。';
}

async function toggleSound() {
  if (state.sound) {
    if (audio) {
      try { await audio.context.close(); } catch { /* Already closed. */ }
      audio = null;
    }
    state.sound = false;
    rain?.setMotionEnabled(state.ambientMotion);
    renderDock();
    syncRadioPlayback();
    if (state.modal === 'more') renderModal();
    showToast('雨声已收起，书房恢复安静。');
    return;
  }
  try {
    const AudioContext = window.AudioContext || window.webkitAudioContext;
    const context = new AudioContext();
    const buffer = context.createBuffer(1, context.sampleRate * 2, context.sampleRate);
    const data = buffer.getChannelData(0);
    let last = 0;
    for (let i = 0; i < data.length; i += 1) {
      const white = Math.random() * 2 - 1;
      last = last * 0.985 + white * 0.015;
      data[i] = last * 3.2;
    }
    const source = context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    const filter = context.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = 1250;
    const gain = context.createGain();
    gain.gain.value = 0.16 * state.radioVolume;
    source.connect(filter).connect(gain).connect(context.destination);
    source.start();
    await context.resume();
    audio = { context, source, gain };
    state.sound = true;
    rain?.setMotionEnabled(true);
    renderDock();
    syncRadioPlayback();
    if (state.modal === 'more') renderModal();
    showToast('雨声很轻，只留在窗的一边。');
  } catch {
    showToast('当前浏览器无法播放声音，阅读不受影响。');
  }
}

function openModal(name) {
  lastFocused = document.activeElement;
  state.modal = name;
  renderModal(true);
}

function closeModal() {
  state.modal = null;
  $('#modal-root').innerHTML = '';
  if (lastFocused?.isConnected) lastFocused.focus();
}

function exportJournal() {
  const markdown = ['# 微光手账', '', ...state.entries.flatMap((entry) => [`## ${entry.title}`, '', `> ${entry.text}`, '', `${entry.date} · ${entry.source}`, ''])].join('\n');
  downloadBlob(new Blob([markdown], { type: 'text/markdown;charset=utf-8' }), '微光手账.md');
  showToast('手账已整理成 Markdown。');
}

function downloadBlob(blob, filename) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function downloadTicket() {
  const quoteEntry = state.entries.find((entry) => entry.id === state.ticketQuote && entry.kind === 'highlight');
  if (!quoteEntry) return;
  const today = new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date());
  const canvas = document.createElement('canvas');
  canvas.width = 1200;
  canvas.height = 1500;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#f8f5ec';
  ctx.fillRect(0, 0, 1200, 1500);
  ctx.strokeStyle = '#3e6653';
  ctx.lineWidth = 3;
  ctx.strokeRect(70, 70, 1060, 1360);
  ctx.fillStyle = '#626e65';
  ctx.font = '30px "Microsoft YaHei UI"';
  ctx.fillText('微光阅读 · 完读纸签', 120, 160);
  ctx.fillStyle = '#26332d';
  ctx.font = '64px "LXGW WenKai", "STZhongsong", "FangSong", serif';
  ctx.fillText('在林间，慢慢来', 120, 310);
  ctx.font = '30px "Microsoft YaHei UI"';
  ctx.fillStyle = '#626e65';
  ctx.fillText(today, 120, 375);
  const quote = quoteEntry.text;
  ctx.font = '43px "LXGW WenKai", "STZhongsong", "FangSong", serif';
  ctx.fillStyle = '#26332d';
  let line = '';
  let y = 560;
  for (const char of quote) {
    if (ctx.measureText(line + char).width > 900) {
      ctx.fillText(line, 120, y);
      y += 82;
      line = char;
    } else line += char;
  }
  ctx.fillText(line, 120, y);
  ctx.strokeStyle = 'rgba(38,51,45,.25)';
  ctx.beginPath(); ctx.moveTo(120, 1120); ctx.lineTo(1080, 1120); ctx.stroke();
  ctx.font = '32px "Microsoft YaHei UI"';
  ctx.fillStyle = '#3e6653';
  ctx.fillText('不必急着翻开下一本。', 120, 1230);
  canvas.toBlob((blob) => { if (blob) downloadBlob(blob, '微光完读纸签.png'); }, 'image/png');
}

function closeRainPanel() {
  const panel = $('#rain-panel');
  if (!panel) return;
  panel.hidden = true;
  $('.rain-fab')?.setAttribute('aria-expanded', 'false');
}

function setVariant(variant) {
  state.variant = variant;
  state.studyTab = 'shelf';
  state.view = 'study';
  params.set('variant', variant);
  history.replaceState(null, '', `${location.pathname}?${params.toString()}`);
  render();
}

const actions = {
  'nav-study': () => { state.view = 'study'; state.focus = false; state.drawer = null; render(); },
  'nav-reader': () => { state.view = 'reader'; state.drawer = null; render(); },
  'nav-journal': () => { state.view = 'journal'; state.focus = false; state.drawer = null; render(); },
  'start-reading': () => { state.view = 'reader'; state.focus = false; state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'back-study': () => { state.view = 'study'; state.focus = false; state.typography = false; render(); },
  'study-tab': (el) => { state.studyTab = el.dataset.value; render(); },
  'shelf-filter': (el) => { state.shelfFilter = el.dataset.value; render(); },
  'mood-pick': (el) => { state.moodPick = el.dataset.value; render(); },
  'set-variant': (el) => setVariant(el.dataset.value),
  'variant-prev': () => setVariant(['A', 'B', 'C'][(['A', 'B', 'C'].indexOf(state.variant) + 2) % 3]),
  'variant-next': () => setVariant(['A', 'B', 'C'][(['A', 'B', 'C'].indexOf(state.variant) + 1) % 3]),
  'prev-chapter': () => { state.chapter = Math.max(0, state.chapter - 1); state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'next-chapter': () => { state.chapter = Math.min(chapters.length - 1, state.chapter + 1); state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'toggle-typography': () => { state.typography = !state.typography; state.drawer = null; render(); },
  'reset-type': () => { state.fontSize = 20; state.leading = 1.9; state.measure = 680; render(); showToast('已恢复这本书的默认排版。'); },
  'toggle-focus': () => { state.focus = !state.focus; state.typography = false; state.drawer = null; render(); },
  'close-drawer': () => { state.drawer = null; render(); },
  'open-footnote': () => { state.drawer = 'footnote'; render(); },
  'open-highlight': (el) => {
    const entry = state.entries.find((item) => item.id === el.dataset.entryId);
    if (!entry) return;
    state.selectedText = entry.text; state.chapter = entry.chapter; state.drawer = 'echo'; render();
  },
  'save-echo': () => {
    const text = state.selectedText || chapters[state.chapter].paras[0];
    state.draft = state.draft.trim() ? `${state.draft.trimEnd()}\n\n「${text}」\n` : `「${text}」\n`;
    state.view = 'journal'; state.drawer = null; render();
    $('#journal-draft')?.focus();
    showToast('原句已放在纸上，感受由你来写。');
  },
  'open-rediscovery': () => { state.view = 'reader'; state.chapter = 0; state.selectedText = '你不必马上把石子变成花。先坐下来，把肩膀放松一点。'; state.drawer = 'echo'; render(); },
  'return-highlight': (el) => { state.chapter = Number(el.dataset.chapter); state.view = 'reader'; state.drawer = null; render(); },
  'save-journal': () => {
    const text = state.draft.trim();
    if (!text) return;
    state.entries.unshift({ id: `mood-${++entrySequence}`, kind: 'mood', date: '刚刚', title: '此刻随笔', text, source: '写于自己的书房' });
    state.draft = ''; render(); showToast('这段话已收好，只属于你。');
  },
  'journal-filter': (el) => { state.filter = el.dataset.value; render(); },
  'toggle-rain-panel': () => {
    const panel = $('#rain-panel');
    if (!panel) return;
    panel.hidden = !panel.hidden;
    $$('[data-action="toggle-rain-panel"]').forEach((button) => { if (button.classList.contains('rain-fab')) button.setAttribute('aria-expanded', String(!panel.hidden)); });
  },
  'rain-scene': (el) => {
    state.rainScene = el.dataset.value;
    rain?.setScene(state.rainScene);
    $$('[data-action="rain-scene"]').forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.value === state.rainScene)));
  },
  'reset-rain': () => {
    state.rain = { intensity: 0.58, mist: 0.32, refraction: 0.46 };
    state.rainScene = 'fluid';
    rain?.setParams(state.rain); rain?.setScene('fluid');
    for (const key of Object.keys(state.rain)) {
      const input = $(`[data-rain="${key}"]`);
      if (input) input.value = state.rain[key];
      const output = $(`#rain-${key}-value`);
      if (output) output.value = `${Math.round(state.rain[key] * 100)}%`;
    }
    $$('[data-action="rain-scene"]').forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.value === 'fluid')));
    showToast('雨窗已恢复为默认暮光。');
  },
  'open-guide': () => { state.guideStep = 0; openModal('guide'); },
  'guide-choice': (el) => {
    state[el.dataset.key] = el.dataset.value;
    renderModal();
    requestAnimationFrame(() => $(`[data-action="guide-choice"][data-key="${el.dataset.key}"][data-value="${el.dataset.value}"]`)?.focus());
  },
  'guide-next': () => { state.guideStep = Math.min(2, state.guideStep + 1); renderModal(true); },
  'guide-back': () => { state.guideStep = Math.max(0, state.guideStep - 1); renderModal(true); },
  'guide-finish': () => { closeModal(); state.view = 'reader'; state.chapter = 0; render(); },
  'open-more': () => openModal('more'),
  'close-modal': () => closeModal(),
  'complete-book': () => { state.completion = true; render(); $('.completion-inline.expanded')?.scrollIntoView({ block: 'end', behavior: state.reducedMotion ? 'auto' : 'smooth' }); },
  'close-completion': () => { state.completion = false; render(); },
  'choose-ticket-quote': (el) => { state.ticketQuote = el.dataset.value; render(); },
  'save-ticket': () => {
    const chosen = state.entries.find((entry) => entry.id === state.ticketQuote && entry.kind === 'highlight');
    if (!chosen) return;
    const today = new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date());
    state.entries.unshift({ id: `ticket-${++entrySequence}`, kind: 'ticket', date: today, title: '一张完读纸签', text: chosen.text, source: '在林间，慢慢来 · 全书完' });
    state.completion = false; state.view = 'journal'; state.filter = 'all'; render(); showToast('你选的这句话已夹进手账。');
  },
  'download-ticket': () => downloadTicket(),
  'export-journal': () => exportJournal(),
  'toggle-privacy': () => { state.privateMode = !state.privateMode; closeModal(); state.view = 'journal'; render(); showToast(state.privateMode ? '私密内容已遮住。' : '私密遮罩已关闭。'); },
  'toggle-reduced': () => { state.staticMode = !state.staticMode; state.reducedMotion = state.staticMode || motionQuery.matches; closeModal(); render(); },
  'toggle-space': () => { state.space = state.space === 'light' ? 'dark' : 'light'; closeModal(); render(); },
  'toggle-sound': () => toggleSound(),
  'open-radio': () => {
    const returnTo = state.view === 'radio' ? state.radioReturn : state.view;
    if (state.modal) closeModal();
    state.radioReturn = returnTo; state.view = 'radio'; state.focus = false; render();
  },
  'close-radio': () => { state.view = state.radioReturn || 'reader'; state.radioMixer = false; state.stationDrawer = false; render(); },
  'radio-play': () => toggleSound(),
  'radio-prev': () => { state.radioStation = (state.radioStation + radioStations.length - 1) % radioStations.length; render(); },
  'radio-next': () => { state.radioStation = (state.radioStation + 1) % radioStations.length; render(); },
  'radio-station': (el) => { state.radioStation = Number(el.dataset.value); render(); },
  'toggle-stations': () => {
    state.stationDrawer = !state.stationDrawer;
    if (state.stationDrawer) { state.radioMixer = false; $('#radio-mixer').hidden = true; }
    $('#station-drawer').hidden = !state.stationDrawer;
    $('[data-action="toggle-stations"]')?.setAttribute('aria-expanded', String(state.stationDrawer));
  },
  'toggle-radio-mixer': () => {
    state.radioMixer = !state.radioMixer;
    if (state.radioMixer) { state.stationDrawer = false; $('#station-drawer').hidden = true; }
    $('#radio-mixer').hidden = !state.radioMixer;
    $('[data-action="toggle-radio-mixer"]')?.setAttribute('aria-expanded', String(state.radioMixer));
  },
  'toggle-radio-reduced': () => { state.staticMode = !state.staticMode; state.reducedMotion = state.staticMode || motionQuery.matches; render(); },
  'prototype-notice': (el) => showToast(el.dataset.message),
};

document.addEventListener('click', (event) => {
  const selectionButton = event.target.closest('[data-selection]');
  if (selectionButton) {
    const action = selectionButton.dataset.selection;
    if (action === 'highlight') saveHighlight();
    if (action === 'footnote' || action === 'echo') {
      state.drawer = action;
      window.getSelection()?.removeAllRanges();
      hideSelection();
      render();
    }
    if (action === 'close') { window.getSelection()?.removeAllRanges(); hideSelection(); }
    return;
  }
  const button = event.target.closest('[data-action]');
  if (button && !button.disabled) actions[button.dataset.action]?.(button);
  if (event.target.classList.contains('modal-backdrop')) closeModal();
  if (!event.target.closest('#rain-panel') && !event.target.closest('.rain-fab')) closeRainPanel();
  if (!event.target.closest('#selection-tools') && !event.target.closest('#book-copy')) hideSelection();
});

document.addEventListener('mousedown', (event) => {
  if (event.target.closest('#selection-tools')) event.preventDefault();
});

document.addEventListener('mouseup', (event) => {
  if (event.target.closest('#book-copy')) setTimeout(showSelectionTools, 0);
});
document.addEventListener('keyup', (event) => {
  if (['Shift', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key) && window.getSelection()?.toString()) showSelectionTools();
});
let selectionChangeTimer = null;
document.addEventListener('selectionchange', () => {
  clearTimeout(selectionChangeTimer);
  selectionChangeTimer = setTimeout(() => {
    if (window.getSelection()?.toString().trim()) showSelectionTools();
  }, 160);
});
document.addEventListener('touchend', (event) => {
  if (event.target.closest('#book-copy')) setTimeout(showSelectionTools, 80);
}, { passive: true });

document.addEventListener('input', (event) => {
  const target = event.target;
  if (target.dataset.rain) {
    const key = target.dataset.rain;
    state.rain[key] = Number(target.value);
    rain?.setParams({ [key]: state.rain[key] });
    const output = target.dataset.output ? $(`#${target.dataset.output}`) : $(`#rain-${key}-value`);
    if (output) output.value = `${Math.round(state.rain[key] * 100)}%`;
  }
  if (target.dataset.type) {
    const key = target.dataset.type;
    state[key] = Number(target.value);
    const property = { fontSize: '--font-size', leading: '--leading', measure: '--measure' }[key];
    const value = key === 'leading' ? state[key] : `${state[key]}px`;
    document.documentElement.style.setProperty(property, value);
    const unit = key === 'leading' ? '' : 'px';
    $(`#type-${key}-value`).value = `${state[key]}${unit}`;
  }
  if (target.id === 'radio-volume') {
    state.radioVolume = Number(target.value);
    $('#radio-volume-value').value = `${Math.round(state.radioVolume * 100)}%`;
    if (audio) audio.gain.gain.setTargetAtTime(0.16 * state.radioVolume, audio.context.currentTime, 0.04);
  }
  if (target.id === 'journal-draft') {
    state.draft = target.value;
    $('#draft-count').textContent = state.draft.length;
    $('#save-journal').disabled = !state.draft.trim();
  }
  if (target.id === 'ambient-motion') {
    state.ambientMotion = target.checked;
    rain?.setMotionEnabled(state.ambientMotion || state.sound);
  }
});

document.addEventListener('change', (event) => {
  if (event.target.id === 'rain-upload' && event.target.files?.[0]) {
    try {
      rain?.setFile(event.target.files[0]);
      state.rainScene = 'custom';
      showToast('窗景已在这台设备本地展开。');
    } catch (error) { showToast(error.message); }
  }
});

document.addEventListener('keydown', (event) => {
  const editable = event.target.matches('input, textarea, select, [contenteditable="true"]');
  if (event.key === 'Escape') {
    if (state.modal) closeModal();
    else if (!$('#selection-tools').hidden) hideSelection();
    else if ($('#rain-panel') && !$('#rain-panel').hidden) closeRainPanel();
    else if (state.stationDrawer) actions['toggle-stations']();
    else if (state.radioMixer) actions['toggle-radio-mixer']();
    else if (state.view === 'radio') actions['close-radio']();
    else if (state.drawer || state.typography) { state.drawer = null; state.typography = false; render(); }
    else if (state.focus) { state.focus = false; render(); }
    return;
  }
  if (state.modal && event.key === 'Tab') {
    const focusable = $$('.modal-sheet button:not(:disabled), .modal-sheet input, .modal-sheet textarea, .modal-sheet a[href]');
    if (!focusable.length) return;
    const first = focusable[0];
    const last = focusable.at(-1);
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
    if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    return;
  }
  if (editable || event.ctrlKey || event.metaKey || event.altKey) return;
  if (['Enter', ' '].includes(event.key) && event.target.dataset.action === 'open-highlight') {
    event.preventDefault(); event.target.click(); return;
  }
  if (state.view === 'study' && params.get('review') === '1' && ['ArrowLeft', 'ArrowRight'].includes(event.key)) {
    event.preventDefault();
    actions[event.key === 'ArrowLeft' ? 'variant-prev' : 'variant-next']();
  } else if (state.view === 'reader' && !state.modal && ['ArrowLeft', 'ArrowRight'].includes(event.key) && !window.getSelection()?.toString()) {
    event.preventDefault();
    actions[event.key === 'ArrowLeft' ? 'prev-chapter' : 'next-chapter']();
  }
});

$$('#selection-tools [data-icon]').forEach((slot) => { slot.innerHTML = icon(slot.dataset.icon); });
motionQuery.addEventListener('change', (event) => {
  state.reducedMotion = state.staticMode || event.matches;
  document.body.dataset.reducedMotion = String(state.reducedMotion);
  rain?.setReducedMotion(state.reducedMotion);
});
render();

window.__glowPrototype = {
  getState: () => JSON.parse(JSON.stringify({
    view: state.view, variant: state.variant, chapter: state.chapter, fontSize: state.fontSize,
    leading: state.leading, measure: state.measure, focus: state.focus, reducedMotion: state.reducedMotion,
    rain: state.rain, rainScene: state.rainScene, entries: state.entries, filter: state.filter,
    privateMode: state.privateMode, sound: state.sound, modal: state.modal, ambientMotion: state.ambientMotion,
    staticMode: state.staticMode, space: state.space, completion: state.completion, ticketQuote: state.ticketQuote,
    radioStation: state.radioStation, radioVolume: state.radioVolume, radioReturn: state.radioReturn,
    studyTab: state.studyTab, shelfFilter: state.shelfFilter, moodPick: state.moodPick, draft: state.draft,
  })),
  getKnownActions: () => Object.keys(actions),
};
window.__glowRain = () => rain?.getDebug() || null;
