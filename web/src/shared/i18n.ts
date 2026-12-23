export type RadioLocale = 'zh-CN' | 'en-US';

export function normalizeLocale(raw?: string | null): RadioLocale {
  if (raw && raw.toLowerCase().startsWith('en')) {
    return 'en-US';
  }
  return 'zh-CN';
}

export interface RadioCopy {
  pageTitle: string;
  backToShelf: string;
  backToReader: string;
  toggleSidebar: string;
  showSidebar: string;
  hideSidebar: string;
  sleepTimer: string;
  sleepRemaining: (mins: number) => string;
  sleepOff: string;
  /** Shown on the stage during the final minute of the sleep timer (never steals focus). */
  sleepEndingHint: string;
  sleepExtend: string;
  /** Keyboard cheat-sheet shown above the FM tick band the first time the dial takes focus. */
  dialHint: string;
  freezeFrame: string;
  unfreezeFrame: string;
  pureGlowEnter: string;
  pureGlowExit: string;
  play: string;
  pause: string;
  prevStation: string;
  nextStation: string;
  nextSegment: string;
  saveToJournal: string;
  favoriteAdd: string;
  favoriteRemove: string;
  fxConsole: string;
  stationSwitcher: string;
  exploreDrawer: string;
  commandPalette: string;
  closePanel: string;
  topBarLabel: string;
  toolbarLabel: string;
  toolbarGroupPlayback: string;
  toolbarGroupAtmosphere: string;
  stageLabel: string;
  fmRibbonLabel: string;
  fmSliderLabel: string;
  volumeLabel: string;
  statusTuning: string;
  statusConnecting: string;
  statusOffline: string;
  statusHostSpeaking: string;
  statusPaused: string;
  statusFrozen: string;
  noStationSelected: string;
  dialValueWithStation: (mhz: string, name: string) => string;
  announcedStationLocked: (mhz: string, name: string) => string;
  defaultLyricLine: string;
  fxTitle: string;
  sceneLabel: string;
  sceneGroupHealing: string;
  sceneGroupLight: string;
  sceneAuto: string;
  sceneAutoDesc: string;
  sceneRainGlass: string;
  sceneRainGlassDesc: string;
  sceneDustParticles: string;
  sceneDustParticlesDesc: string;
  sceneCoverMosaic: string;
  sceneCoverMosaicDesc: string;
  sceneStarRiver: string;
  sceneStarRiverDesc: string;
  sceneEclipseHalo: string;
  sceneEclipseHaloDesc: string;
  sceneNeonDrizzle: string;
  sceneNeonDrizzleDesc: string;
  scenePrismFlock: string;
  scenePrismFlockDesc: string;
  sceneAbyssalBloom: string;
  sceneAbyssalBloomDesc: string;
  sceneSonicTopography: string;
  sceneSonicTopographyDesc: string;
  sceneVinylOrbit: string;
  sceneVinylOrbitDesc: string;
  sceneTunnelDrum: string;
  sceneTunnelDrumDesc: string;
  scenePlanet: string;
  scenePlanetDesc: string;
  scenePureGlass: string;
  scenePureGlassDesc: string;
  sceneHearthEmber: string;
  sceneHearthEmberDesc: string;
  sceneMoonlitCaustics: string;
  sceneMoonlitCausticsDesc: string;
  sceneAuroraVeil: string;
  sceneAuroraVeilDesc: string;
  sceneFireflyGlade: string;
  sceneFireflyGladeDesc: string;
  sceneMistShafts: string;
  sceneMistShaftsDesc: string;
  sceneSnowfallHush: string;
  sceneSnowfallHushDesc: string;
  sceneInkWashHills: string;
  sceneInkWashHillsDesc: string;
  sceneTideLull: string;
  sceneTideLullDesc: string;
  sceneJellyfishDrift: string;
  sceneJellyfishDriftDesc: string;
  sceneSakuraDrift: string;
  sceneSakuraDriftDesc: string;
  sceneLeafShadows: string;
  sceneLeafShadowsDesc: string;
  sceneTeaSteam: string;
  sceneTeaSteamDesc: string;
  sceneCandleScreen: string;
  sceneCandleScreenDesc: string;
  moodLabel: string;
  moodCalm: string;
  moodBalanced: string;
  moodExpressive: string;
  moodCustom: string;
  paramIntensity: string;
  paramMist: string;
  paramRefraction: string;
  paramIntensityRain: string;
  paramMistRain: string;
  paramRefractionRain: string;
  paramIntensityCloud: string;
  paramMistCloud: string;
  paramRefractionCloud: string;
  paramReactivity: string;
  paramCameraMotion: string;
  paramGlassOpacity: string;
  lampColorLabel: string;
  lampAmber: string;
  lampEmber: string;
  lampStarry: string;
  lampRose: string;
  lampModeLabel: string;
  lampModeAudio: string;
  lampModeBreathe: string;
  lampModeSteady: string;
  backdropLabel: string;
  backdropPure: string;
  backdropStation: string;
  backdropFluid: string;
  backdropCustom: string;
  textureLabel: string;
  glassDispersion: string;
  glassSoft: string;
  densityFine: string;
  densityBalanced: string;
  densityEco: string;
  hotkeyHint: string;
  pickCustomBackdrop: string;
  clearCustomBackdrop: string;
  visualSlotsLabel: string;
  visualSlotNameLabel: string;
  visualSlotNamePlaceholder: string;
  visualSlotEmpty: string;
  visualSlotSave: (index: number) => string;
  visualSlotApply: (name: string) => string;
  visualSlotDefaultName: (index: number, sceneName: string) => string;
  visualSlotSavedNotice: (name: string) => string;
  firstEntryHint: string;
  dismissHint: string;
  stationsTitle: string;
  stationsEmpty: string;
  openExplore: string;
  dismissToast: string;
  pureGlowHint: string;
  announcedFrozen: string;
  announcedUnfrozen: string;
  announcedPureGlowOn: string;
  announcedPureGlowOff: string;
  announcedPanelOpened: (name: string) => string;
  announcedPanelClosed: (name: string) => string;
}

const ZH_COPY: RadioCopy = {
  pageTitle: '微光深夜电台',
  backToShelf: '回到书房',
  backToReader: '返回阅读',
  toggleSidebar: '切换侧边栏',
  showSidebar: '展开侧边栏',
  hideSidebar: '收起侧边栏',
  sleepTimer: '睡眠定时',
  sleepRemaining: (mins: number) => `${mins} 分钟后静默`,
  sleepOff: '定时关闭',
  sleepEndingHint: '还有一分钟就要安静了 · 定时关闭后不会自动续播',
  sleepExtend: '再听 15 分钟',
  dialHint: '←/→ 调频 ±0.1 MHz · PageUp/PageDown 跳台 · Home/End 到频段两端',
  freezeFrame: '定格画面',
  unfreezeFrame: '恢复动态',
  pureGlowEnter: '纯享微光',
  pureGlowExit: '退出纯享',
  play: '播放电台',
  pause: '暂停电台',
  prevStation: '上一电台',
  nextStation: '下一电台',
  nextSegment: '切换夜话段落',
  saveToJournal: '摘录到手账',
  favoriteAdd: '收藏电台',
  favoriteRemove: '取消收藏',
  fxConsole: '光影控制台',
  stationSwitcher: '电台频段目录',
  exploreDrawer: '发现更多电台',
  commandPalette: '快捷命令',
  closePanel: '关闭面板',
  topBarLabel: '电台顶部控制栏',
  toolbarLabel: '电台舞台工具栏',
  toolbarGroupPlayback: '播放控制',
  toolbarGroupAtmosphere: '光影与频道',
  stageLabel: '深夜电台夜话舞台',
  fmRibbonLabel: '调频标尺与音量',
  fmSliderLabel: '调频频率',
  volumeLabel: '电台音量',
  statusTuning: '正在调频寻台',
  statusConnecting: '正在接入电台信号',
  statusOffline: '离线温柔续播中',
  statusHostSpeaking: '夜话播讲中',
  statusPaused: '已暂停',
  statusFrozen: '画面已定格',
  noStationSelected: '深夜微光频道',
  dialValueWithStation: (mhz, name) => `${mhz} MHz，${name}`,
  announcedStationLocked: (mhz, name) => `已锁定 ${mhz} MHz，${name}`,
  defaultLyricLine: '窗外夜色正浓，桌灯留一盏给你。',
  fxTitle: '窗景光影调节',
  sceneLabel: '意境窗景',
  sceneGroupHealing: '治愈窗景',
  sceneGroupLight: '粒子与光',
  sceneAuto: '随台自动',
  sceneAutoDesc: '跟随电台切换意境',
  sceneRainGlass: '雨夜玻璃窗',
  sceneRainGlassDesc: '雨滴停留 · 汇聚 · 滑落',
  sceneDustParticles: '星尘',
  sceneDustParticlesDesc: '极细星点 · 呼吸闪烁',
  sceneCoverMosaic: '封面粒子',
  sceneCoverMosaicDesc: '底景化为点阵',
  sceneStarRiver: '星河',
  sceneStarRiverDesc: '五道星流 · 随声微亮',
  sceneEclipseHalo: '月蚀圣环',
  sceneEclipseHaloDesc: '黑曜轨道 · 冷金日冕',
  sceneNeonDrizzle: '雨幕霓虹',
  sceneNeonDrizzleDesc: '城市雨丝 · 色谱残光',
  scenePrismFlock: '折光蝶群',
  scenePrismFlockDesc: '折纸翼阵 · 光谱迁徙',
  sceneAbyssalBloom: '深海绽放',
  sceneAbyssalBloomDesc: '生物荧光 · 潮汐花冠',
  sceneSonicTopography: '音域回响',
  sceneSonicTopographyDesc: '二十四频段地形',
  sceneVinylOrbit: '唱片',
  sceneVinylOrbitDesc: '同心纹路 · 蝶形反光',
  sceneTunnelDrum: '滚筒',
  sceneTunnelDrumDesc: '环形隧道 · 迎面而来',
  scenePlanet: '星球',
  scenePlanetDesc: '灯照气态星 · 断续星环',
  scenePureGlass: '虚空',
  scenePureGlassDesc: '无粒子 · 纯净玻璃',
  sceneHearthEmber: '壁炉余烬',
  sceneHearthEmberDesc: '暖炉火星 · 热浪微漾',
  sceneMoonlitCaustics: '月光焦散',
  sceneMoonlitCausticsDesc: '长虹玻璃 · 涟漪干涉',
  sceneAuroraVeil: '极光帷幕',
  sceneAuroraVeilDesc: '极光垂幕 · 缓慢流转',
  sceneFireflyGlade: '萤火林间',
  sceneFireflyGladeDesc: '萤火明灭 · 林间慢行',
  sceneMistShafts: '晨雾光束',
  sceneMistShaftsDesc: '晨雾漫窗 · 光束斜落',
  sceneSnowfallHush: '落雪无声',
  sceneSnowfallHushDesc: '雪落无声 · 窗角结霜',
  sceneInkWashHills: '水墨远山',
  sceneInkWashHillsDesc: '远山淡墨 · 留白呼吸',
  sceneTideLull: '潮汐',
  sceneTideLullDesc: '潮来潮往 · 浪线轻呼吸',
  sceneJellyfishDrift: '深海水母',
  sceneJellyfishDriftDesc: '水母缓游 · 微光呼吸',
  sceneSakuraDrift: '樱落',
  sceneSakuraDriftDesc: '花瓣缓落 · 随风轻旋',
  sceneLeafShadows: '叶影窗光',
  sceneLeafShadowsDesc: '午后树影 · 纸面摇光',
  sceneTeaSteam: '茶烟',
  sceneTeaSteamDesc: '杯口三缕 · 缓慢散开',
  sceneCandleScreen: '烛影屏风',
  sceneCandleScreenDesc: '屏后烛火 · 竖格漏光',
  moodLabel: '时间张力',
  moodCalm: '微澜',
  moodBalanced: '匀息',
  moodExpressive: '潮汐',
  moodCustom: '自定义',
  paramIntensity: '光影浓度',
  paramMist: '窗雾弥散',
  paramRefraction: '玻璃折射',
  paramIntensityRain: '雨势',
  paramMistRain: '雾气',
  paramRefractionRain: '折射率',
  paramIntensityCloud: '星点亮度',
  paramMistCloud: '光晕',
  paramRefractionCloud: '色散',
  paramReactivity: '声光律动',
  paramCameraMotion: '镜头呼吸',
  paramGlassOpacity: '词卡透光',
  lampColorLabel: '灯色气氛',
  lampAmber: '暖琥珀',
  lampEmber: '壁炉炭',
  lampStarry: '星砂蓝',
  lampRose: '暮玫瑰',
  lampModeLabel: '灯光律动',
  lampModeAudio: '随声微漾',
  lampModeBreathe: '四七八呼吸',
  lampModeSteady: '恒温长亮',
  backdropLabel: '窗外底景',
  backdropPure: '纯净玻璃',
  backdropStation: '电台原画',
  backdropFluid: '渐变流体',
  backdropCustom: '自选底景',
  textureLabel: '玻璃与粒子',
  glassDispersion: '色散玻璃',
  glassSoft: '轻量毛玻璃',
  densityFine: '细腻',
  densityBalanced: '均衡',
  densityEco: '节能',
  hotkeyHint: '[ ] 切换意境 · G 切换玻璃色散',
  pickCustomBackdrop: '上传图片或视频',
  clearCustomBackdrop: '清除自选底景',
  visualSlotsLabel: '视觉配方槽位',
  visualSlotNameLabel: '配方名称',
  visualSlotNamePlaceholder: '留空自动命名（最多 40 字）',
  visualSlotEmpty: '空配方位',
  visualSlotSave: (index: number) => `保存至槽位 ${index + 1}`,
  visualSlotApply: (name: string) => `应用配方：${name}`,
  visualSlotDefaultName: (index: number, sceneName: string) => `${sceneName} ${index + 1}`,
  visualSlotSavedNotice: (name: string) => `已保存配方「${name}」`,
  firstEntryHint: '拖动下方标尺调频，点击右侧调音台调节窗景与灯色',
  dismissHint: '关闭提示',
  stationsTitle: '已调谐频道',
  stationsEmpty: '暂无可用电台频道',
  openExplore: '浏览全部电台与自定义',
  dismissToast: '关闭提示',
  pureGlowHint: '按 P 或双击画面退出纯享',
  announcedFrozen: '已定格当前画面',
  announcedUnfrozen: '已恢复意境画面',
  announcedPureGlowOn: '已进入纯享微光模式',
  announcedPureGlowOff: '已退出纯享微光模式',
  announcedPanelOpened: (name: string) => `已打开${name}`,
  announcedPanelClosed: (name: string) => `已关闭${name}`,
};

const EN_COPY: RadioCopy = {
  pageTitle: 'Glow Late-Night Radio',
  backToShelf: 'Back to Study',
  backToReader: 'Back to Reader',
  toggleSidebar: 'Toggle sidebar',
  showSidebar: 'Show sidebar',
  hideSidebar: 'Hide sidebar',
  sleepTimer: 'Sleep timer',
  sleepRemaining: (mins: number) => `${mins} min left`,
  sleepOff: 'Timer off',
  sleepEndingHint: 'One minute until the radio goes quiet · it will not resume on its own',
  sleepExtend: '15 more minutes',
  dialHint: '←/→ tune ±0.1 MHz · PageUp/PageDown jump stations · Home/End band ends',
  freezeFrame: 'Freeze frame',
  unfreezeFrame: 'Resume motion',
  pureGlowEnter: 'Pure glow',
  pureGlowExit: 'Exit pure glow',
  play: 'Play radio',
  pause: 'Pause radio',
  prevStation: 'Previous station',
  nextStation: 'Next station',
  nextSegment: 'Next voice segment',
  saveToJournal: 'Save line to journal',
  favoriteAdd: 'Favorite station',
  favoriteRemove: 'Remove favorite',
  fxConsole: 'Atmosphere console',
  stationSwitcher: 'Station dial directory',
  exploreDrawer: 'Explore stations',
  commandPalette: 'Command palette',
  closePanel: 'Close panel',
  topBarLabel: 'Radio top controls',
  toolbarLabel: 'Radio stage toolbar',
  toolbarGroupPlayback: 'Playback controls',
  toolbarGroupAtmosphere: 'Atmosphere and stations',
  stageLabel: 'Late-night radio lyric stage',
  fmRibbonLabel: 'FM tuning scale and volume',
  fmSliderLabel: 'FM frequency',
  volumeLabel: 'Radio volume',
  statusTuning: 'Tuning frequency',
  statusConnecting: 'Connecting stream',
  statusOffline: 'Offline ambient fallback',
  statusHostSpeaking: 'Host speaking',
  statusPaused: 'Paused',
  statusFrozen: 'Frame frozen',
  noStationSelected: 'Midnight Sanctuary',
  dialValueWithStation: (mhz, name) => `${mhz} MHz, ${name}`,
  announcedStationLocked: (mhz, name) => `Locked onto ${mhz} MHz, ${name}`,
  defaultLyricLine: 'Night settles outside the pane while one warm lamp stays lit.',
  fxTitle: 'Window Atmosphere',
  sceneLabel: 'Scene',
  sceneGroupHealing: 'Healing windows',
  sceneGroupLight: 'Particles and light',
  sceneAuto: 'Auto by station',
  sceneAutoDesc: 'Follows the tuned station',
  sceneRainGlass: 'Rain Glass',
  sceneRainGlassDesc: 'Drops linger, gather, slide',
  sceneDustParticles: 'Star Dust',
  sceneDustParticlesDesc: 'Fine points, slow twinkle',
  sceneCoverMosaic: 'Cover Mosaic',
  sceneCoverMosaicDesc: 'Backdrop rebuilt from points',
  sceneStarRiver: 'Star River',
  sceneStarRiverDesc: 'Five streams, audio glow',
  sceneEclipseHalo: 'Eclipse Halo',
  sceneEclipseHaloDesc: 'Obsidian orbits, cold gold corona',
  sceneNeonDrizzle: 'Neon Drizzle',
  sceneNeonDrizzleDesc: 'City rain, spectral afterglow',
  scenePrismFlock: 'Prism Flock',
  scenePrismFlockDesc: 'Folded wings, spectral migration',
  sceneAbyssalBloom: 'Abyssal Bloom',
  sceneAbyssalBloomDesc: 'Bioluminescent petal crown',
  sceneSonicTopography: 'Sonic Topography',
  sceneSonicTopographyDesc: '24-band audio terrain',
  sceneVinylOrbit: 'Vinyl',
  sceneVinylOrbitDesc: 'Fine grooves, bow-tie sheen',
  sceneTunnelDrum: 'Drum Tunnel',
  sceneTunnelDrumDesc: 'Rings flying past you',
  scenePlanet: 'Planet',
  scenePlanetDesc: 'Lamp-lit giant, gapped ring',
  scenePureGlass: 'Void',
  scenePureGlassDesc: 'No particles, pure glass',
  sceneHearthEmber: 'Hearth Ember',
  sceneHearthEmberDesc: 'Warm sparks, gentle heat',
  sceneMoonlitCaustics: 'Moonlit Caustics',
  sceneMoonlitCausticsDesc: 'Fluted glass, ripple interference',
  sceneAuroraVeil: 'Aurora Veil',
  sceneAuroraVeilDesc: 'Slow curtains of polar light',
  sceneFireflyGlade: 'Firefly Glade',
  sceneFireflyGladeDesc: 'Fireflies breathing in dark grass',
  sceneMistShafts: 'Morning Mist Shafts',
  sceneMistShaftsDesc: 'Morning mist, slanting light',
  sceneSnowfallHush: 'Snowfall Hush',
  sceneSnowfallHushDesc: 'Slow snow, frost at the corners',
  sceneInkWashHills: 'Ink Wash Hills',
  sceneInkWashHillsDesc: 'Ink-wash ridges on quiet paper',
  sceneTideLull: 'Tide Lull',
  sceneTideLullDesc: 'Slow tide breathing in and out',
  sceneJellyfishDrift: 'Jellyfish Drift',
  sceneJellyfishDriftDesc: 'Jellyfish pulsing in deep water',
  sceneSakuraDrift: 'Sakura Drift',
  sceneSakuraDriftDesc: 'Petals falling, slowly turning',
  sceneLeafShadows: 'Leaf Shadows',
  sceneLeafShadowsDesc: 'Afternoon foliage on sunlit paper',
  sceneTeaSteam: 'Tea Steam',
  sceneTeaSteamDesc: 'Three wisps rising from the cup',
  sceneCandleScreen: 'Candle Screen',
  sceneCandleScreenDesc: 'A candle behind a slatted screen',
  moodLabel: 'Motion cadence',
  moodCalm: 'Calm',
  moodBalanced: 'Balanced',
  moodExpressive: 'Expressive',
  moodCustom: 'Custom',
  paramIntensity: 'Light intensity',
  paramMist: 'Window mist',
  paramRefraction: 'Glass refraction',
  paramIntensityRain: 'Rain amount',
  paramMistRain: 'Mist',
  paramRefractionRain: 'Refraction',
  paramIntensityCloud: 'Point brightness',
  paramMistCloud: 'Halo',
  paramRefractionCloud: 'Dispersion',
  paramReactivity: 'Audio response',
  paramCameraMotion: 'Camera drift',
  paramGlassOpacity: 'Card translucency',
  lampColorLabel: 'Lamp hue',
  lampAmber: 'Warm Amber',
  lampEmber: 'Hearth Ember',
  lampStarry: 'Starry Slate',
  lampRose: 'Dusk Rose',
  lampModeLabel: 'Lamp rhythm',
  lampModeAudio: 'Audio sync',
  lampModeBreathe: '4-7-8 breath',
  lampModeSteady: 'Steady glow',
  backdropLabel: 'Backdrop source',
  backdropPure: 'Pure glass',
  backdropStation: 'Station art',
  backdropFluid: 'Gradient fluid',
  backdropCustom: 'Custom media',
  textureLabel: 'Glass and particles',
  glassDispersion: 'Dispersion glass',
  glassSoft: 'Light frosted',
  densityFine: 'Fine',
  densityBalanced: 'Balanced',
  densityEco: 'Eco',
  hotkeyHint: '[ ] cycle scenes · G toggle glass dispersion',
  pickCustomBackdrop: 'Upload image or video',
  clearCustomBackdrop: 'Clear custom media',
  visualSlotsLabel: 'Visual preset slots',
  visualSlotNameLabel: 'Preset name',
  visualSlotNamePlaceholder: 'Optional name (max 40 chars)',
  visualSlotEmpty: 'Empty slot',
  visualSlotSave: (index: number) => `Save to slot ${index + 1}`,
  visualSlotApply: (name: string) => `Apply preset: ${name}`,
  visualSlotDefaultName: (index: number, sceneName: string) => `${sceneName} ${index + 1}`,
  visualSlotSavedNotice: (name: string) => `Saved preset "${name}"`,
  firstEntryHint: 'Drag the FM dial to tune, or open the console on the right to shape light and window mood',
  dismissHint: 'Dismiss hint',
  stationsTitle: 'Tuned Channels',
  stationsEmpty: 'No radio stations available',
  openExplore: 'Browse all stations and custom',
  dismissToast: 'Dismiss notice',
  pureGlowHint: 'Press P or double-click canvas to exit',
  announcedFrozen: 'Frame frozen',
  announcedUnfrozen: 'Frame resumed',
  announcedPureGlowOn: 'Pure glow mode enabled',
  announcedPureGlowOff: 'Pure glow mode exited',
  announcedPanelOpened: (name: string) => `Opened ${name}`,
  announcedPanelClosed: (name: string) => `Closed ${name}`,
};

export function getCopy(locale: RadioLocale): RadioCopy {
  return locale === 'en-US' ? EN_COPY : ZH_COPY;
}

export function applyLocale(root: HTMLElement, rawLocale?: string | null): RadioLocale {
  const locale = normalizeLocale(rawLocale);
  root.lang = locale;
  const copy = getCopy(locale);
  document.title = copy.pageTitle;
  return locale;
}
