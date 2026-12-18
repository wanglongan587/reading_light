import { RainWindow } from './rain.js';
import {
  ONLINE_SOURCE, ONLINE_SOURCES, ONLINE_FILTERS, GUTENBERG_OPDS_URL, SNAPSHOT_PROVENANCE,
  findOnlineBook, searchOnlineBooks, buildOnlineEpub, onlineEpubFilename,
} from './online.js';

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
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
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
  activeBookId: 'local:forest',
  localChapter: 1,
  shelfBooks: books.map((book) => ({ ...book })),
  onlineQuery: '',
  onlineSubmittedQuery: '',
  onlineSourceId: 'glow-demo',
  onlineFilter: 'all',
  onlineSelectedId: null,
  onlineDownload: { id: null, status: 'idle', progress: 0, reason: '' },
  onlineFailUsed: false,
  onlineDownloaded: [],
  onlineDownloadDock: false,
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
let onlineDownloadTimer = null;
let onlinePendingEpub = null;
const onlineFailArmed = params.get('fail') === '1';

function activeBook() {
  if (state.activeBookId.startsWith('online:')) {
    const online = findOnlineBook(state.activeBookId.slice(7));
    if (online) {
      return {
        id: state.activeBookId, title: online.title, author: online.author, chapters: online.chapters,
        onlineId: online.id, category: online.category, era: online.era,
      };
    }
  }
  return { id: 'local:forest', title: '在林间，慢慢来', author: '微光原创短篇', chapters, onlineId: null };
}

function activeChapters() {
  return activeBook().chapters;
}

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
    ${[['shelf', '我的书架'], ['discover', '今晚读得完'], ['inbox', '慢读箱'], ['online', '书海（本地演示）']].map(([key, label]) => `
      <button class="tab" type="button" role="tab" data-action="study-tab" data-value="${key}" aria-selected="${state.studyTab === key}" tabindex="${state.studyTab === key ? 0 : -1}">${label}</button>`).join('')}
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
  let indexed = state.shelfBooks.map((book, index) => ({ book, index }));
  if (state.shelfFilter === 'reading') indexed = indexed.filter(({ index }) => index === 0);
  if (state.shelfFilter === 'want') indexed = indexed.filter(({ book, index }) => index !== 0 && !book.onlineId);
  if (state.studyTab === 'discover') {
    const orders = { '疲惫': [0, 3, 2, 1], '睡前': [2, 0, 3, 1], '独处': [1, 0, 2, 3] };
    const rank = (index) => orders[state.moodPick].includes(index) ? orders[state.moodPick].indexOf(index) : 10 + index;
    indexed.sort((a, b) => rank(a.index) - rank(b.index));
  }
  if (!indexed.length) return '<div class="journal-empty">这一格还空着，不需要特意填满。</div>';
  return `<div class="book-list">${indexed.map(({ book, index }) => {
    const content = `<span class="mini-cover ${book.className}">${book.cover}</span>
      <span class="book-row-copy"><strong>${book.title}</strong><span>${book.author}</span></span>
      <span class="book-row-state">${index === 0 ? `在读 · 第 ${state.localChapter + 1} 章` : book.status}</span>`;
    if (index === 0) return `<button class="book-row" type="button" data-action="start-reading" aria-label="继续阅读《${book.title}》">${content}</button>`;
    if (book.onlineId) return `<button class="book-row" type="button" data-action="open-shelf-online-book" data-value="${book.onlineId}" aria-label="打开已收入的《${esc(book.title)}》">${content}</button>`;
    return `<div class="book-row">${content}</div>`;
  }).join('')}</div>`;
}

function studyC() {
  const chapter = chapters[state.localChapter];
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
          <div class="reading-position"><div class="reading-position-label"><span>全书六章</span><span>第 ${state.localChapter + 1} 章</span></div><div class="progress-track" style="--progress:${(state.localChapter + 1) / chapters.length * 100}%"><span></span></div></div>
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
  const chapter = chapters[state.localChapter];
  return `<div class="paper-study">${studyTabs()}
    <section class="paper-intro"><span class="date-vertical">今夜的书桌<br>只放一本书</span><div><h1>在林间，<br>慢慢来</h1><p class="intro-chapter">${chapter.title}</p><blockquote>${chapter.paras[1]}</blockquote><button class="primary-button" type="button" data-action="start-reading">读一小段${icon('arrow')}</button></div></section>
    <section class="paper-library"><h2>藏书与旧纸条</h2><div>${bookRows()}<p class="paper-note">“你不必马上把石子变成花。”<br>这句话仍夹在去年的那一页。</p></div></section>
  </div>`;
}

function studyB() {
  const chapter = chapters[state.localChapter];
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

function bookSpine(book) {
  return `<span class="book-spine${book.coverLatin ? ' book-spine--latin' : ''}" aria-hidden="true"><span class="book-spine-title">${esc(book.coverMark)}</span></span>`;
}

function onlineArt() {
  return `<svg class="online-art-svg" viewBox="0 0 560 270" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false">
    <defs>
      <linearGradient id="sea-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#dce8de"/><stop offset=".55" stop-color="#f0e8d2"/><stop offset="1" stop-color="#f3d7b2"/></linearGradient>
      <radialGradient id="sea-glow" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#f8d58f" stop-opacity=".95"/><stop offset=".55" stop-color="#f1c478" stop-opacity=".35"/><stop offset="1" stop-color="#f1c478" stop-opacity="0"/></radialGradient>
      <linearGradient id="sea-water" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8eaa9a"/><stop offset="1" stop-color="#4d7465"/></linearGradient>
    </defs>
    <rect width="560" height="270" fill="url(#sea-sky)"/>
    <circle cx="412" cy="88" r="82" fill="url(#sea-glow)"/>
    <circle cx="412" cy="88" r="31" fill="#f6d58f" opacity=".92"/>
    <g fill="#f8f5ec" opacity=".62">
      <ellipse cx="105" cy="62" rx="58" ry="15"/><ellipse cx="146" cy="53" rx="38" ry="13"/><ellipse cx="75" cy="52" rx="28" ry="10"/>
      <ellipse cx="270" cy="42" rx="46" ry="11"/><ellipse cx="302" cy="35" rx="28" ry="9"/>
    </g>
    <path d="M0 176 C68 142 124 148 180 166 C230 182 276 152 326 160 C384 170 423 150 466 158 C508 166 540 156 560 150 L560 270 L0 270 Z" fill="#a9c0b0" opacity=".72"/>
    <path d="M0 203 C56 176 124 188 186 196 C252 204 300 176 362 184 C424 192 468 176 516 184 C538 188 552 186 560 182 L560 270 L0 270 Z" fill="#769985"/>
    <path d="M0 231 C74 208 142 220 216 221 C288 222 336 202 406 212 C458 219 512 210 560 204 L560 270 L0 270 Z" fill="#3e6653"/>
    <path d="M314 270 C334 242 360 234 392 227 C424 220 446 214 470 198 C450 218 422 224 396 233 C368 243 352 252 342 270 Z" fill="#d9c9a6" opacity=".74"/>
    <path d="M440 215 C450 212 468 212 478 216 L486 247 C470 251 448 251 432 247 Z" fill="#f4ead6"/>
    <path d="M428 217 L460 198 L494 217 Z" fill="#6c4f3e"/>
    <rect x="455" y="222" width="14" height="16" rx="1.5" fill="#f5c977"/>
    <circle cx="462" cy="230" r="22" fill="url(#sea-glow)" opacity=".7"/>
    <path d="M462 198 V185 M457 185 H467" stroke="#6c4f3e" stroke-width="2.5" stroke-linecap="round"/>
    <g fill="none" stroke="#415d50" stroke-width="2" stroke-linecap="round" opacity=".72">
      <path d="M138 104 q7 -7 14 0 q7 -7 14 0"/><path d="M186 84 q5 -5 10 0 q5 -5 10 0"/><path d="M82 130 q5 -5 10 0 q5 -5 10 0"/>
    </g>
    <g stroke="#2f5142" stroke-width="2.2" stroke-linecap="round" opacity=".75">
      <path d="M24 260 q4 -28 0 -48 M31 260 q7 -20 14 -35 M18 260 q-5 -22 -14 -32"/>
      <path d="M512 260 q4 -30 0 -52 M520 260 q7 -19 16 -33 M505 260 q-6 -25 -15 -36"/>
    </g>
    <g fill="#e2b265" opacity=".78"><ellipse cx="86" cy="178" rx="3" ry="1.4" transform="rotate(-28 86 178)"/><ellipse cx="112" cy="196" rx="2.4" ry="1.1" transform="rotate(22 112 196)"/><ellipse cx="380" cy="132" rx="2.6" ry="1.2" transform="rotate(-18 380 132)"/></g>
  </svg>`;
}

function onlineDownloadStatus(book) {
  const job = state.onlineDownload;
  const active = job.id === book.id;
  if (active && job.status === 'downloading') {
    return `<div class="online-progress-row"><span>正在收进书房…</span><strong data-download-percent-row>${job.progress}%</strong></div>
      <div class="online-progress-track" role="progressbar" aria-label="下载进度" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${job.progress}"><span style="width:${job.progress}%"></span></div>
      <p class="online-progress-note">演示进度 · 原型在本机整理章节并生成 EPUB，先不用守着这一页。</p>`;
  }
  if (active && job.status === 'error') {
    return `<div class="online-error-row" role="alert">${icon('close')}<span><strong>这次没收到</strong><small>${esc(job.reason || '书源暂时无法回应。')}</small></span></div>`;
  }
  if (state.onlineDownloaded.includes(book.id)) {
    return `<div class="online-done-row">${icon('check')}<span><strong>已收入书房</strong><small>本地 EPUB 已备好，断网也能读。</small></span></div>`;
  }
  return '';
}

function onlineSourceName(book) {
  return (ONLINE_SOURCES.find((s) => s.id === book.source) || ONLINE_SOURCE).name;
}

function onlineDetailHtml(book) {
  const job = state.onlineDownload;
  const active = job.id === book.id;
  const downloading = active && job.status === 'downloading';
  const errored = active && job.status === 'error';
  const done = state.onlineDownloaded.includes(book.id);
  const primary = downloading
    ? `<button class="primary-button online-primary" type="button" data-action="download-online-book" data-book-id="${book.id}" disabled>${icon('download')}<span>正在下载 <span data-download-percent>${job.progress}%</span></span></button>`
    : errored
      ? `<button class="primary-button online-primary" type="button" data-action="retry-online-download" data-book-id="${book.id}">${icon('download')}<span>重试</span></button>`
      : done
        ? `<button class="primary-button online-primary" type="button" data-action="open-online-book" data-book-id="${book.id}">${icon('book')}<span>立即阅读</span></button>`
        : `<button class="primary-button online-primary" type="button" data-action="download-online-book" data-book-id="${book.id}">${icon('download')}<span>下载到书架</span></button>`;
  return `<aside class="online-detail" id="online-detail" role="dialog" aria-modal="true" aria-labelledby="online-detail-title">
    <div class="online-detail-top"><span class="online-detail-source">${icon('book')} ${onlineSourceName(book)}</span><button class="icon-button online-detail-close" type="button" data-action="close-online-detail" aria-label="收起书目详情">${icon('close')}</button></div>
    <div class="online-detail-head">
      ${bookSpine(book)}
      <div class="online-detail-headcopy">
        <h2 id="online-detail-title" tabindex="-1">${esc(book.title)}</h2>
        <p class="online-detail-author">${esc(book.author)} · ${book.era}</p>
      </div>
    </div>
    <p class="online-detail-tagline">${esc(book.tagline)}</p>
    <blockquote class="online-detail-excerpt">${esc(book.excerpt)}</blockquote>
    <dl class="online-detail-facts">
      <div><dt>格式</dt><dd>${book.format} · ${book.size}</dd></div>
      <div><dt>阅读</dt><dd>约 ${book.minutes} 分钟</dd></div>
      <div><dt>版权</dt><dd>${esc(book.license)}</dd></div>
      <div><dt>来源</dt><dd>${onlineSourceName(book)}（离线演示）</dd></div>
    </dl>
    <div class="online-detail-status" data-online-status>${onlineDownloadStatus(book)}</div>
    <div class="online-detail-actions">
      <div class="online-detail-buttons">${primary}${downloading || errored ? `<button class="quiet-button" type="button" data-action="cancel-online-download">先不收了</button>` : ''}${done ? `<button class="quiet-button" type="button" data-action="redownload-online-book" data-book-id="${book.id}">${icon('download')}再次下载 EPUB</button>` : ''}</div>
      <button class="text-button online-source-link" type="button" data-action="open-source-sheet">来源与接入说明${icon('arrow')}</button>
    </div>
    <p class="online-detail-honesty">${done ? '已收入书房（本次演示会话）。打开后进入微光阅读器，保留排版、划线与手账。' : '原型会在本机生成一份可离线阅读的 EPUB（演示进度），不上传、不抓取第三方站点。'}</p>
  </aside>`;
}

function onlineRow(book) {
  const selected = state.onlineSelectedId === book.id;
  const job = state.onlineDownload;
  const downloading = job.id === book.id && job.status === 'downloading';
  const done = state.onlineDownloaded.includes(book.id);
  const stateText = downloading ? `收书中 ${job.progress}%` : done ? '已收入书房' : '';
  return `<button class="online-row${selected ? ' is-selected' : ''}${done ? ' is-done' : ''}" type="button" data-action="select-online-book" data-book-id="${book.id}" ${selected ? 'aria-current="true"' : ''} aria-label="打开《${esc(book.title)}》书笺，${esc(book.author)}，${book.format}，${esc(book.license)}">
    ${bookSpine(book)}
    <span class="online-row-copy">
      <strong>${esc(book.title)}</strong>
      <span class="online-row-author">${esc(book.author)} · ${book.era}</span>
      <span class="online-row-tagline">${esc(book.tagline)}</span>
      <span class="online-row-meta"><span>${onlineSourceName(book)}</span><span>${esc(book.license)}</span><span>${book.format} · ${book.size}</span><span>约 ${book.minutes} 分钟</span></span>
    </span>
    <span class="online-row-side">${stateText ? `<span class="online-row-state">${stateText}</span>` : ''}<span class="online-row-arrow">${icon('next')}</span></span>
  </button>`;
}

function onlineEmpty() {
  return `<div class="online-empty">
    <span class="online-empty-mark" aria-hidden="true">${icon('search')}</span>
    <h2>这一格里暂时没有匹配的书</h2>
    <p>换个更短的词，或看看当前书源的全部藏书。也可以连接你自己的 OPDS 书源，或把浏览器里找到的合法文件拖进书房。</p>
    <div class="online-empty-actions"><button class="primary-button" type="button" data-action="reset-online-search">看看全部</button><button class="quiet-button" type="button" data-action="open-source-sheet">连接书源 / 导入指引</button></div>
    <div class="source-copyrow"><code class="source-url">${GUTENBERG_OPDS_URL}</code><button class="quiet-button" type="button" data-action="copy-opds-url">${icon('download')}复制 OPDS 地址</button></div>
  </div>`;
}

function onlineView() {
  const results = searchOnlineBooks({ query: state.onlineSubmittedQuery, filter: state.onlineFilter, sourceId: state.onlineSourceId });
  const selected = state.onlineSelectedId ? findOnlineBook(state.onlineSelectedId) : null;
  const hasQuery = state.onlineSubmittedQuery.length > 0;
  const source = ONLINE_SOURCES.find((s) => s.id === state.onlineSourceId) || ONLINE_SOURCE;
  const resultTitle = hasQuery
    ? `为“${esc(state.onlineSubmittedQuery)}”找到 ${results.length} 本`
    : state.onlineFilter === 'all' ? `${source.name} · ${results.length} 本` : `这一类的 ${results.length} 本`;
  return `<div class="study-shell online-shell">
    <header class="study-heading online-heading"><div><h1>书海（本地演示）</h1><p>先读两行再决定要不要收进书房；收进后离线也能慢慢读。</p></div><span class="study-date">${new Intl.DateTimeFormat('zh-CN', { month: 'long', day: 'numeric' }).format(new Date())}</span><button class="icon-button mobile-more" type="button" data-action="open-more" aria-label="更多偏好与导出">${icon('more')}</button></header>
    ${studyTabs()}
    <div class="online-band" aria-hidden="true">${onlineArt()}</div>
    <div class="online-toolbar">
      <div class="online-search-dock" role="search" aria-label="在当前书源中找书">
        <div class="online-search-field">
          <span class="online-search-icon" aria-hidden="true">${icon('search')}</span>
          <input id="online-search-input" type="search" value="${esc(state.onlineQuery)}" placeholder="书名、作者，或此刻的心绪" aria-label="搜索书海" autocomplete="off" spellcheck="false" enterkeyhint="search">
          <button class="online-search-clear" type="button" data-action="clear-online-search" aria-label="清空搜索" ${state.onlineQuery ? '' : 'hidden'}>${icon('close')}</button>
          <button class="primary-button online-search-submit" type="button" data-action="submit-online-search" aria-label="寻找">${icon('search')}<span>寻找</span></button>
        </div>
      </div>
      <div class="online-toolbar-foot">
        <span class="online-honesty-badge">${icon('lock')}仅检索本地演示书源（8 本 + 古登堡离线快照）· 不联网</span>
        <button class="online-source-chip" type="button" data-action="open-source-sheet" aria-label="查看当前书源与接入说明">
          <span class="online-source-mark" aria-hidden="true">${icon('book')}</span>
          <span class="online-source-copy"><strong>${source.name}</strong><small>${source.caption}</small></span>
          <span class="online-source-arrow">${icon('arrow')}</span>
        </button>
      </div>
    </div>
    <div class="online-results-head">
      <div><h2 id="online-results-title" tabindex="-1">${resultTitle}</h2><p>${hasQuery ? '只检索当前书源的本地书目。' : '点开一本书，先读两行，再决定要不要收进书房。'}</p></div>
      <div class="online-filters segmented" role="group" aria-label="书目分类">${ONLINE_FILTERS.map((filter) => `<button type="button" data-action="online-filter" data-value="${filter.id}" aria-pressed="${state.onlineFilter === filter.id}">${filter.label}</button>`).join('')}</div>
    </div>
    <div class="online-layout${selected ? ' has-detail' : ''}">
      <div class="online-results">${results.length ? results.map(onlineRow).join('') : onlineEmpty()}</div>
      ${selected ? '<button class="online-detail-backdrop" type="button" data-action="close-online-detail" aria-label="收起书目详情"></button>' + onlineDetailHtml(selected) : ''}
    </div>
    <p class="online-footnote">演示书源只含公版与原创内容；EPUB 在本机生成，不上传任何书房数据。</p>
  </div>`;
}

function updateOnlineResults() {
  const results = searchOnlineBooks({ query: state.onlineSubmittedQuery, filter: state.onlineFilter, sourceId: state.onlineSourceId });
  const hasQuery = state.onlineSubmittedQuery.length > 0;
  const source = ONLINE_SOURCES.find((s) => s.id === state.onlineSourceId) || ONLINE_SOURCE;
  const title = hasQuery
    ? `为“${state.onlineSubmittedQuery}”找到 ${results.length} 本`
    : state.onlineFilter === 'all' ? `${source.name} · ${results.length} 本` : `这一类的 ${results.length} 本`;
  const heading = $('#online-results-title');
  if (heading) heading.textContent = title;
  const badge = $('.online-honesty-badge');
  if (badge) badge.innerHTML = `${icon('lock')}仅检索本地演示书源（8 本 + 古登堡离线快照）· 不联网`;
  const layout = $('.online-layout');
  if (layout) {
    layout.className = 'online-layout';
    layout.innerHTML = `<div class="online-results">${results.length ? results.map(onlineRow).join('') : onlineEmpty()}</div>`;
  }
  announce(`找到 ${results.length} 本书`);
}

function announce(message) {
  const region = $('#live-region');
  if (region) region.textContent = message;
}

function renderStudy() {
  if (state.studyTab === 'online') return onlineView();
  if (state.studyTab === 'discover') return discoverView();
  if (state.studyTab === 'inbox') return inboxView();
  if (state.variant === 'A') return studyA();
  if (state.variant === 'B') return studyB();
  return studyC();
}

function paragraphHtml(text) {
  let html = esc(text);
  if (activeBook().onlineId) return html;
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
  const bookChapters = activeChapters();
  const fallbackText = bookChapters[state.chapter]?.paras?.[0] || '';
  const original = esc(state.selectedText || fallbackText);
  const selectedRaw = state.selectedText || fallbackText;
  const footnote = selectedRaw.includes('空白')
    ? '这里的“空白”不是缺失，而是还没有被答案填满。它与本章的森林、雨和叶影放在一起，指向一种不必立刻知道目的地的状态。'
    : selectedRaw.includes('石子')
      ? '“石子”承接前文的疲惫，把一天里微小却持续累积的重量变成了可触摸的意象。'
      : '这段文字没有需要解释的专名或典故。保留原句即可，不必强行生成一条释义。';
  if (state.drawer === 'footnote') {
    return `<aside class="reader-drawer" aria-labelledby="drawer-title"><div class="drawer-head"><h2 id="drawer-title">纸边注脚</h2><button class="icon-button" data-action="close-drawer" aria-label="收起注脚">${icon('close')}</button></div><blockquote class="selected-original">${original}</blockquote><p>${footnote}</p><p class="local-explain">这是原型内置的本章注释。正式版会先给本地释义；只有主动点击 AI 解惑时，才说明并发送最小上下文。</p></aside>`;
  }
  const memory = findMemory(state.selectedText || fallbackText);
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
  const book = activeBook();
  const bookChapters = book.chapters;
  if (state.chapter !== bookChapters.length - 1) return '';
  if (!state.completion) return '<div class="completion-inline"><p>这一晚的故事，到这里刚刚好。</p></div>';
  const savedHighlights = state.entries.filter((entry) => entry.kind === 'highlight');
  const quickChoices = book.onlineId
    ? (bookChapters[state.chapter]?.paras || []).filter((line) => line.length >= 8 && line.length <= 72).slice(0, 3).map((text, index) => ({ id: `quick-${index}`, text }))
    : [];
  const highlights = savedHighlights.length ? savedHighlights : quickChoices;
  const chosen = highlights.find((entry) => entry.id === state.ticketQuote);
  const today = new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date());
  return `<section class="completion-inline expanded" aria-labelledby="completion-title"><h2 id="completion-title">这一本，读到这里。</h2><p>选一句想带走的文字，其余的留在这里。</p><div class="completion-choices" role="group" aria-label="选择票根上的句子">${highlights.map((entry) => `<button class="completion-choice" type="button" data-action="choose-ticket-quote" data-value="${entry.id}" aria-pressed="${state.ticketQuote === entry.id}">${esc(entry.text)}</button>`).join('')}</div><div class="completion-ticket"><strong>${esc(book.title)}</strong><span>${today} · 完读纸签</span><blockquote>${chosen ? esc(chosen.text) : '先在上面选一句，票根只放你真正想留下的话。'}</blockquote></div><div class="modal-actions"><button class="primary-button" type="button" data-action="save-ticket" ${chosen ? '' : 'disabled'}>收进手账</button><button class="quiet-button" type="button" data-action="download-ticket" ${chosen ? '' : 'disabled'}>${icon('download')}保存票根</button></div></section>`;
}

function renderReader() {
  const book = activeBook();
  const bookChapters = book.chapters;
  const chapter = bookChapters[Math.min(state.chapter, bookChapters.length - 1)];
  const lastChapter = bookChapters.length - 1;
  const percent = Math.round((state.chapter + 1) / bookChapters.length * 100);
  return `<section class="reader-main" aria-label="阅读器">
    <header class="reader-header"><div class="reader-book-meta"><button class="icon-button" type="button" data-action="back-study" aria-label="回到书房">${icon('back')}</button><strong>${esc(book.title)}</strong><span>${esc(chapter.title)}</span></div>
      <div class="reader-actions"><button class="quiet-button" type="button" data-action="toggle-typography" aria-expanded="${state.typography}">${icon('type')}<span>排版</span></button><button class="quiet-button" type="button" data-action="toggle-focus" aria-pressed="${state.focus}">${icon('focus')}<span>${state.focus ? '退出专注' : '专注'}</span></button><button class="icon-button mobile-more" type="button" data-action="open-more" aria-label="更多偏好与导出">${icon('more')}</button></div>${typographyPanel()}</header>
    <button class="page-turn-zone prev" type="button" data-action="prev-chapter" aria-label="点击左缘翻到上一章" ${state.chapter === 0 ? 'disabled' : ''}></button><button class="page-turn-zone next" type="button" data-action="next-chapter" aria-label="点击右缘翻到下一章" ${state.chapter === lastChapter ? 'disabled' : ''}></button>
    <div class="reader-scroll" id="reader-scroll"><div class="reader-layout ${state.drawer ? 'has-drawer' : ''}"><article class="book-page" aria-labelledby="chapter-title"><div class="chapter-mark">第 ${state.chapter + 1} 章 · 共 ${bookChapters.length} 章</div><div class="book-copy" id="book-copy"><h1 id="chapter-title">${esc(chapter.title)}</h1>${chapter.paras.map((p) => `<p>${paragraphHtml(p)}</p>`).join('')}${state.chapter === 0 ? '<p class="reading-invitation">可以选中任意一句，留下一道墨痕，或听听它的回响。</p>' : ''}${completionCeremony()}</div></article>${readerDrawer()}</div></div>
    <footer class="reader-footer"><button class="text-button" type="button" data-action="prev-chapter" ${state.chapter === 0 ? 'disabled' : ''}>${icon('prev')}上一章</button>
      ${state.chapter === lastChapter ? `<button class="${state.completion ? 'quiet-button' : 'primary-button'} finish-book" type="button" data-action="${state.completion ? 'close-completion' : 'complete-book'}">${state.completion ? '收起仪式' : '合上书'}${icon('book')}</button>` : `<div class="page-progress"><span class="progress-chapter">第 ${state.chapter + 1} 章 · </span><span>${percent}%</span></div>`}
      <button class="text-button next" type="button" data-action="next-chapter" ${state.chapter === lastChapter ? 'disabled' : ''}>下一章${icon('next')}</button></footer>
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
  } else if (state.modal === 'source') {
    root.innerHTML = `<div class="modal-backdrop"><section class="modal-sheet source-sheet" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-head"><h2 id="modal-title">书源与接入说明</h2><button class="icon-button" type="button" data-action="close-modal" aria-label="关闭书源说明">${icon('close')}</button></div>
      <p class="source-intro">微光默认只放公版与原创，或你主动添加的书源。每本书的来源与版权都写在书笺里。原型不联网，以下均为离线演示。</p>
      <div class="source-options" role="group" aria-label="切换演示书源">
        ${ONLINE_SOURCES.map((s) => `<button class="source-option" type="button" data-action="switch-online-source" data-value="${s.id}" aria-pressed="${state.onlineSourceId === s.id}">
          <span class="source-option-icon">${icon('book')}</span><span class="source-option-copy"><strong>${s.name}</strong><small>${s.caption}</small></span><span class="source-tag${state.onlineSourceId === s.id ? '' : ' source-tag--quiet'}">${state.onlineSourceId === s.id ? '当前' : '切换'}</span>
        </button>`).join('')}
      </div>
      <div class="source-note">
        <h3>想读更多合法的书？</h3>
        <ul class="source-facts">
          <li><strong>公版 OPDS</strong><span>古登堡计划提供开放公版目录。复制下面的地址，到「OPDS 书源」粘贴连接，即可浏览并下载公版书。离线快照登记：来源 ${SNAPSHOT_PROVENANCE.sourceUrl} · 抓取 ${SNAPSHOT_PROVENANCE.fetchedAt} · ${SNAPSHOT_PROVENANCE.license} · SHA-256 ${SNAPSHOT_PROVENANCE.sha256} · ${SNAPSHOT_PROVENANCE.trademark}</span></li>
          <li><strong>中文公版</strong><span>中文维基文库收录古籍与自由文本；可在浏览器阅读后导出，再拖入书房。</span></li>
          <li><strong>自己的书库</strong><span>Calibre-Web / Komga / Kavita 自建 OPDS，连接后即可浏览与下载。</span></li>
          <li><strong>Open Library</strong><span>提供书目与封面等元数据（不等于全文下载），适合做发现与核对。</span></li>
          <li><strong>本地导入</strong><span>把已合法持有的 EPUB / PDF / TXT 拖进微光，或经「导入书籍」选择文件。</span></li>
        </ul>
        <div class="source-copyrow"><code class="source-url">${GUTENBERG_OPDS_URL}</code><button class="quiet-button" type="button" data-action="copy-opds-url">${icon('download')}复制地址</button></div>
        <p class="source-plan">浏览器找书后导入：在浏览器打开合法来源 → 下载 EPUB / PDF 到本机 → 回到微光「导入书籍」或拖入窗口 → 校验后入库阅读。</p>
      </div>
      <div class="source-note source-note--quiet">
        <h3>关于 Z-Library</h3>
        <p class="source-plan">微光不提供 Z-Library 接入：它没有公开接口，版权与站点条款不允许自动抓取，镜像与钓鱼风险高。我们不会绕过验证、不代管账号、不内置下载通道。</p>
        <p class="source-tech">核查记录：2026-12-17 无登录请求返回 HTTP 503 浏览器校验页（真实浏览器依赖 Cloudflare 与滑块验证）；未发现官方公开 API 或 OPDS，内部接口非稳定契约；robots 全站禁止抓取，服务条款禁止自动化访问、抓取与绕过限制。</p>
      </div>
      <div class="modal-actions"><button class="primary-button" type="button" data-action="close-source-sheet">明白了，继续看书海</button></div>
    </section></div>`;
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
  renderOnlineDock();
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
    const entry = { id: `highlight-${++entrySequence}`, kind: 'highlight', date: '刚刚', title: '留下的墨痕', text, source: `《${activeBook().title}》 · 第 ${state.chapter + 1} 章`, chapter: state.chapter };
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
  const quoteEntry = selectedTicket();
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
  ctx.fillText(activeBook().title, 120, 310);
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

function updateOnlineDownloadUI() {
  const job = state.onlineDownload;
  if (job.id === state.onlineSelectedId) {
    const track = $('.online-detail .online-progress-track span');
    if (track) track.style.width = `${job.progress}%`;
    const bar = $('.online-detail .online-progress-track');
    if (bar) bar.setAttribute('aria-valuenow', String(job.progress));
    const pct = $('.online-detail [data-download-percent]');
    if (pct) pct.textContent = `${job.progress}%`;
    const rowPct = $('.online-detail [data-download-percent-row]');
    if (rowPct) rowPct.textContent = `${job.progress}%`;
  }
  const card = $(`[data-action="select-online-book"][data-book-id="${job.id}"] .online-row-state`);
  if (card && job.status === 'downloading') card.textContent = `收书中 ${job.progress}%`;
  updateDockProgress();
}

function updateDockProgress() {
  const job = state.onlineDownload;
  const bar = $('#download-dock .download-dock-progress i');
  if (bar) bar.style.width = `${job.progress}%`;
  const pct = $('#download-dock .download-dock-percent');
  if (pct) pct.textContent = `${job.progress}%`;
}

let dockRenderedKey = '';
function renderOnlineDock() {
  const dock = $('#download-dock');
  if (!dock) return;
  const job = state.onlineDownload;
  const book = findOnlineBook(job.id);
  const detailVisible = state.view === 'study' && state.studyTab === 'online' && state.onlineSelectedId === job.id;
  const shouldShow = book && state.onlineDownloadDock && !detailVisible && state.view !== 'reader' && (job.status === 'downloading' || job.status === 'done' || job.status === 'error');
  if (!shouldShow) {
    dock.hidden = true;
    dock.innerHTML = '';
    dockRenderedKey = '';
    document.body.dataset.dock = '0';
    return;
  }
  dock.hidden = false;
  document.body.dataset.dock = '1';
  const key = `${job.id}:${job.status}`;
  if (key === dockRenderedKey) {
    updateDockProgress();
    return;
  }
  const hadFocus = !!document.activeElement?.closest('#download-dock');
  dockRenderedKey = key;
  if (job.status === 'downloading') {
    dock.innerHTML = `<button class="download-dock-main" type="button" data-action="resume-online-download" aria-label="回到正在下载的《${esc(book.title)}》">
      <span class="download-dock-icon">${icon('download')}</span>
      <span class="download-dock-copy"><strong>收书篓 · 正在收下</strong><span>《${esc(book.title)}》</span><span class="download-dock-progress"><i style="width:${job.progress}%"></i></span></span>
      <span class="download-dock-percent">${job.progress}%</span>
    </button><button class="download-dock-close" type="button" data-action="dismiss-online-dock" aria-label="收起收书篓">${icon('close')}</button>`;
  } else if (job.status === 'error') {
    dock.innerHTML = `<button class="download-dock-main" type="button" data-action="retry-online-download" data-book-id="${book.id}" aria-label="重试下载《${esc(book.title)}》">
      <span class="download-dock-icon download-dock-icon--error">${icon('close')}</span>
      <span class="download-dock-copy"><strong>这次没收到</strong><span>《${esc(book.title)}》 · 点击重试</span></span>
      <span class="download-dock-arrow">${icon('arrow')}</span>
    </button><button class="download-dock-close" type="button" data-action="dismiss-online-dock" aria-label="收起收书篓">${icon('close')}</button>`;
  } else {
    dock.innerHTML = `<button class="download-dock-main" type="button" data-action="open-online-book" data-book-id="${book.id}" aria-label="打开已收入的《${esc(book.title)}》">
      <span class="download-dock-icon">${icon('check')}</span>
      <span class="download-dock-copy"><strong>已收进书房</strong><span>《${esc(book.title)}》 · 打开阅读</span></span>
      <span class="download-dock-arrow">${icon('arrow')}</span>
    </button><button class="download-dock-close" type="button" data-action="dismiss-online-dock" aria-label="收起收书篓">${icon('close')}</button>`;
  }
  if (hadFocus) requestAnimationFrame(() => $('#download-dock .download-dock-main')?.focus({ preventScroll: true }));
}

function startOnlineDownload(book) {
  if (!book) return;
  if (state.onlineDownloaded.includes(book.id)) {
    openOnlineBook(book.id);
    return;
  }
  if (onlineDownloadTimer) {
    clearInterval(onlineDownloadTimer);
    onlineDownloadTimer = null;
  }
  onlinePendingEpub = buildOnlineEpub(book);
  state.onlineDownload = { id: book.id, status: 'downloading', progress: 6 };
  state.onlineDownloadDock = true;
  render();
  announce(`开始下载《${book.title}》`);
  requestAnimationFrame(() => $('.online-detail [data-action="cancel-online-download"]')?.focus({ preventScroll: true }));
  onlineDownloadTimer = setInterval(() => {
    if (state.onlineDownload.status !== 'downloading' || state.onlineDownload.id !== book.id) return;
    state.onlineDownload.progress = Math.min(100, state.onlineDownload.progress + 11);
    if (onlineFailArmed && !state.onlineFailUsed && state.onlineDownload.progress >= 39) {
      clearInterval(onlineDownloadTimer);
      onlineDownloadTimer = null;
      onlinePendingEpub = null;
      state.onlineFailUsed = true;
      state.onlineDownload = { id: book.id, status: 'error', progress: state.onlineDownload.progress, reason: '演示注入：书源暂时无法回应。可重试，或改用其他书源 / 本地导入。' };
      render();
      announce(state.onlineDownload.reason);
      return;
    }
    if (state.onlineDownload.progress >= 100) finishOnlineDownload(book);
    else updateOnlineDownloadUI();
  }, 250);
}

function finishOnlineDownload(book) {
  if (!onlinePendingEpub || state.onlineDownload.id !== book.id || state.onlineDownload.status !== 'downloading') return;
  clearInterval(onlineDownloadTimer);
  onlineDownloadTimer = null;
  const bytes = onlinePendingEpub;
  onlinePendingEpub = null;
  state.onlineDownload = { id: book.id, status: 'done', progress: 100 };
  if (!state.onlineDownloaded.includes(book.id)) {
    state.onlineDownloaded.push(book.id);
    const shelfClass = { moss: 'cover-forest', dusk: 'cover-red', mountain: 'cover-blue', lake: 'cover-blue', night: 'cover-blue', tea: 'cover-straw', sunrise: 'cover-red', rain: 'cover-blue' }[book.cover] || 'cover-forest';
    state.shelfBooks.push({ title: book.title, author: book.author, cover: book.coverMark.slice(0, 4), className: shelfClass, status: '已收入 · 可离线读', onlineId: book.id });
  }
  downloadBlob(new Blob([bytes], { type: 'application/epub+zip' }), onlineEpubFilename(book));
  render();
  announce(`《${book.title}》已收入书房`);
  const letterOpen = state.view === 'study' && state.studyTab === 'online' && state.onlineSelectedId === book.id;
  if (letterOpen) requestAnimationFrame(() => $('#online-detail-title')?.focus({ preventScroll: true }));
}

function cancelOnlineDownload() {
  clearInterval(onlineDownloadTimer);
  onlineDownloadTimer = null;
  onlinePendingEpub = null;
  const id = state.onlineDownload.id;
  state.onlineDownload = { id: null, status: 'idle', progress: 0, reason: '' };
  state.onlineDownloadDock = false;
  render();
  requestAnimationFrame(() => ($('.online-detail [data-action="download-online-book"]') || $('.online-detail [data-action="retry-online-download"]') || $(`[data-action="select-online-book"][data-book-id="${id}"]`))?.focus({ preventScroll: true }));
  announce('已取消下载。书还在书海里，随时可以再取。');
}

function openOnlineBook(id) {
  const book = findOnlineBook(id);
  if (!book) return;
  if (!state.onlineDownloaded.includes(id)) {
    state.view = 'study'; state.studyTab = 'online'; state.onlineSelectedId = id; render();
    requestAnimationFrame(() => $('#online-detail-title')?.focus({ preventScroll: true }));
    showToast('先把这本书收进书房，再慢慢读。');
    return;
  }
  state.activeBookId = `online:${id}`;
  state.view = 'reader';
  state.focus = false;
  state.drawer = null;
  state.typography = false;
  state.completion = false;
  state.chapter = 0;
  state.ticketQuote = null;
  state.onlineDownloadDock = false;
  render({ keepScroll: false });
}

function selectedTicket() {
  const saved = state.entries.find((entry) => entry.id === state.ticketQuote && entry.kind === 'highlight');
  if (saved) return saved;
  if (state.ticketQuote?.startsWith('quick-') && activeBook().onlineId) {
    const paras = activeChapters()[state.chapter]?.paras || [];
    const text = paras[Number(state.ticketQuote.slice(6))];
    if (text) return { id: state.ticketQuote, text };
  }
  return null;
}

const actions = {
  'nav-study': () => { state.view = 'study'; state.focus = false; state.drawer = null; render(); },
  'nav-reader': () => { state.view = 'reader'; state.drawer = null; render(); },
  'nav-journal': () => { state.view = 'journal'; state.focus = false; state.drawer = null; render(); },
  'start-reading': () => { state.activeBookId = 'local:forest'; state.chapter = state.localChapter; state.view = 'reader'; state.focus = false; state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'back-study': () => { state.view = 'study'; state.focus = false; state.typography = false; render(); },
  'study-tab': (el) => { state.studyTab = el.dataset.value; render(); },
  'shelf-filter': (el) => { state.shelfFilter = el.dataset.value; render(); },
  'mood-pick': (el) => { state.moodPick = el.dataset.value; render(); },
  'set-variant': (el) => setVariant(el.dataset.value),
  'variant-prev': () => setVariant(['A', 'B', 'C'][(['A', 'B', 'C'].indexOf(state.variant) + 2) % 3]),
  'variant-next': () => setVariant(['A', 'B', 'C'][(['A', 'B', 'C'].indexOf(state.variant) + 1) % 3]),
  'prev-chapter': () => { state.chapter = Math.max(0, state.chapter - 1); if (!activeBook().onlineId) state.localChapter = state.chapter; state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'next-chapter': () => { state.chapter = Math.min(activeChapters().length - 1, state.chapter + 1); if (!activeBook().onlineId) state.localChapter = state.chapter; state.drawer = null; state.typography = false; state.completion = false; render({ keepScroll: false }); },
  'online-filter': (el) => { state.onlineFilter = el.dataset.value; state.onlineSelectedId = null; render(); },
  'switch-online-source': (el) => { state.onlineSourceId = el.dataset.value; state.onlineSelectedId = null; state.onlineFilter = 'all'; render(); requestAnimationFrame(() => $(`[data-action="switch-online-source"][data-value="${state.onlineSourceId}"]`)?.focus({ preventScroll: true })); },
  'copy-opds-url': async (el) => {
    const original = el.innerHTML;
    try {
      await navigator.clipboard.writeText(GUTENBERG_OPDS_URL);
      el.innerHTML = `${icon('check')}已复制`;
      announce('古登堡 OPDS 地址已复制，可粘到「OPDS 书源」里连接。');
    } catch {
      el.innerHTML = '复制失败，请手动选中地址';
      announce('复制失败，请手动选中地址文本复制。');
    }
    setTimeout(() => { if (el.isConnected) el.innerHTML = original; }, 2000);
  },
  'redownload-online-book': (el) => {
    const book = findOnlineBook(el.dataset.bookId);
    if (!book) return;
    downloadBlob(new Blob([buildOnlineEpub(book)], { type: 'application/epub+zip' }), onlineEpubFilename(book));
    announce('已在本机重新生成一份 EPUB。');
  },
  'submit-online-search': () => { state.onlineSubmittedQuery = state.onlineQuery.trim(); state.onlineSelectedId = null; render(); requestAnimationFrame(() => $('#online-results-title')?.focus({ preventScroll: true })); },
  'clear-online-search': () => { state.onlineQuery = ''; state.onlineSubmittedQuery = ''; state.onlineSelectedId = null; render(); requestAnimationFrame(() => $('#online-search-input')?.focus({ preventScroll: true })); },
  'reset-online-search': () => { state.onlineQuery = ''; state.onlineSubmittedQuery = ''; state.onlineFilter = 'all'; state.onlineSelectedId = null; render(); requestAnimationFrame(() => $('#online-search-input')?.focus({ preventScroll: true })); },
  'select-online-book': (el) => { state.onlineSelectedId = el.dataset.bookId; render(); requestAnimationFrame(() => $('#online-detail-title')?.focus({ preventScroll: true })); },
  'close-online-detail': () => { const id = state.onlineSelectedId; state.onlineSelectedId = null; render(); requestAnimationFrame(() => $(`[data-action="select-online-book"][data-book-id="${id}"]`)?.focus({ preventScroll: true })); },
  'download-online-book': (el) => startOnlineDownload(findOnlineBook(el.dataset.bookId)),
  'cancel-online-download': () => cancelOnlineDownload(),
  'retry-online-download': (el) => startOnlineDownload(findOnlineBook(el.dataset.bookId)),
  'resume-online-download': () => { if (!state.onlineDownload.id) return; state.view = 'study'; state.studyTab = 'online'; state.onlineSelectedId = state.onlineDownload.id; render(); requestAnimationFrame(() => $('#online-detail-title')?.focus({ preventScroll: true })); },
  'dismiss-online-dock': () => { state.onlineDownloadDock = false; renderOnlineDock(); },
  'open-online-book': (el) => openOnlineBook(el.dataset.bookId),
  'open-shelf-online-book': (el) => openOnlineBook(el.dataset.value),
  'open-source-sheet': () => openModal('source'),
  'close-source-sheet': () => closeModal(),

  'toggle-typography': () => { state.typography = !state.typography; state.drawer = null; render(); },
  'reset-type': () => { state.fontSize = 20; state.leading = 1.9; state.measure = 680; render(); showToast('已恢复这本书的默认排版。'); },
  'toggle-focus': () => { state.focus = !state.focus; state.typography = false; state.drawer = null; render(); },
  'close-drawer': () => { state.drawer = null; render(); },
  'open-footnote': () => { state.drawer = 'footnote'; render(); },
  'open-highlight': (el) => {
    const entry = state.entries.find((item) => item.id === el.dataset.entryId);
    if (!entry) return;
    state.activeBookId = 'local:forest'; state.localChapter = entry.chapter; state.selectedText = entry.text; state.chapter = entry.chapter; state.drawer = 'echo'; render();
  },
  'save-echo': () => {
    const text = state.selectedText || activeChapters()[state.chapter]?.paras?.[0] || '';
    state.draft = state.draft.trim() ? `${state.draft.trimEnd()}\n\n「${text}」\n` : `「${text}」\n`;
    state.view = 'journal'; state.drawer = null; render();
    $('#journal-draft')?.focus();
    showToast('原句已放在纸上，感受由你来写。');
  },
  'open-rediscovery': () => { state.activeBookId = 'local:forest'; state.localChapter = 0; state.view = 'reader'; state.chapter = 0; state.selectedText = '你不必马上把石子变成花。先坐下来，把肩膀放松一点。'; state.drawer = 'echo'; render(); },
  'return-highlight': (el) => { state.activeBookId = 'local:forest'; state.localChapter = Number(el.dataset.chapter); state.chapter = state.localChapter; state.view = 'reader'; state.drawer = null; render(); },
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
  'guide-finish': () => { closeModal(); state.activeBookId = 'local:forest'; state.localChapter = 0; state.view = 'reader'; state.chapter = 0; render(); },
  'open-more': () => openModal('more'),
  'close-modal': () => closeModal(),
  'complete-book': () => { state.completion = true; render(); $('.completion-inline.expanded')?.scrollIntoView({ block: 'end', behavior: state.reducedMotion ? 'auto' : 'smooth' }); },
  'close-completion': () => { state.completion = false; render(); },
  'choose-ticket-quote': (el) => { state.ticketQuote = el.dataset.value; render(); },
  'save-ticket': () => {
    const chosen = selectedTicket();
    if (!chosen) return;
    const today = new Intl.DateTimeFormat('zh-CN', { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date());
    state.entries.unshift({ id: `ticket-${++entrySequence}`, kind: 'ticket', date: today, title: '一张完读纸签', text: chosen.text, source: `${activeBook().title} · 全书完` });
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
  if (target.id === 'online-search-input') {
    state.onlineQuery = target.value;
    const clear = $('.online-search-clear');
    if (clear) clear.hidden = !target.value;
    if (!event.isComposing) {
      state.onlineSubmittedQuery = target.value.trim();
      state.onlineSelectedId = null;
      updateOnlineResults();
    }
  }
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

document.addEventListener('compositionend', (event) => {
  if (event.target.id === 'online-search-input') {
    state.onlineQuery = event.target.value;
    state.onlineSubmittedQuery = event.target.value.trim();
    state.onlineSelectedId = null;
    const clear = $('.online-search-clear');
    if (clear) clear.hidden = !event.target.value;
    updateOnlineResults();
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
    else if (event.target.id === 'online-search-input' && state.onlineQuery) actions['clear-online-search']();
    else if (state.view === 'study' && state.studyTab === 'online' && state.onlineSelectedId) actions['close-online-detail']();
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
  if (!state.modal && state.view === 'study' && state.studyTab === 'online' && state.onlineSelectedId && event.key === 'Tab') {
    const focusable = $$('#online-detail button:not(:disabled), #online-detail [tabindex="0"]');
    if (focusable.length) {
      const first = focusable[0];
      const last = focusable.at(-1);
      if (!document.activeElement.closest('#online-detail')) { event.preventDefault(); first.focus(); }
      else if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    }
    return;
  }
  const studyTab = event.target.closest('.study-tabs .tab');
  if (studyTab && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) {
    event.preventDefault();
    const tabs = $$('.study-tabs .tab');
    const idx = tabs.indexOf(studyTab);
    let next = idx;
    if (event.key === 'ArrowLeft') next = (idx - 1 + tabs.length) % tabs.length;
    else if (event.key === 'ArrowRight') next = (idx + 1) % tabs.length;
    else if (event.key === 'Home') next = 0;
    else next = tabs.length - 1;
    tabs[next].focus();
    tabs[next].click();
    return;
  }
  if (event.target.id === 'online-search-input' && event.key === 'Enter' && !event.isComposing) {
    event.preventDefault();
    actions['submit-online-search']();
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
    activeBookId: state.activeBookId, localChapter: state.localChapter, shelfBooks: state.shelfBooks,
    onlineQuery: state.onlineQuery, onlineSubmittedQuery: state.onlineSubmittedQuery, onlineSourceId: state.onlineSourceId, onlineFilter: state.onlineFilter,
    onlineSelectedId: state.onlineSelectedId, onlineDownload: state.onlineDownload, onlineDownloaded: state.onlineDownloaded,
    onlineDownloadDock: state.onlineDownloadDock,
  })),
  getKnownActions: () => Object.keys(actions),
};
window.__glowRain = () => rain?.getDebug() || null;
