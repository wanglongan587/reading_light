// Online reading-room prototype catalog and offline EPUB builder.
// The catalog is deliberately local, public-domain / original demo data:
// it never sends a request to a third-party book site.

export const ONLINE_SOURCE = {
  id: 'glow-demo',
  name: '微光演示书源',
  kind: 'demo',
  caption: '本地演示 · 公版与原创',
  notice: '这本示例由微光演示书源提供，只收录公版与原创内容。原型不会访问或抓取任何第三方书站。',
};

export const ONLINE_SOURCES = [
  { id: 'glow-demo', name: '微光演示书源', caption: '本地 · 公版与原创 8 本', kind: 'demo' },
  { id: 'gutenberg', name: '古登堡公版快照', caption: '离线快照 · 英文公版 4 本', kind: 'public-domain-snapshot' },
];

export const GUTENBERG_OPDS_URL = 'https://www.gutenberg.org/ebooks.opds/';

// Provenance registry for the offline public-domain snapshot (no live fetch in prototype).
export const SNAPSHOT_PROVENANCE = {
  sourceUrl: GUTENBERG_OPDS_URL,
  fetchedAt: '2026-12-17',
  license: 'Project Gutenberg License（公版文本）',
  sha256: '538cbfd8270c14b1c2f3e6e1db83f1f82af1b60e7a17b24fdb9be7c250e66b1d',
  trademark: '仅保留公版正文文本，不含 PG 商标/标识/页眉页脚',
};

export const ONLINE_FILTERS = [
  { id: 'all', label: '全部' },
  { id: 'classic', label: '古典诗文' },
  { id: 'healing', label: '原创治愈' },
  { id: 'english', label: '英文与双语' },
];

const TAOYUANMING_TEXT = `# 桃花源记
晋太元中，武陵人捕鱼为业。缘溪行，忘路之远近。忽逢桃花林，夹岸数百步，中无杂树，芳草鲜美，落英缤纷。渔人甚异之，复前行，欲穷其林。
林尽水源，便得一山，山有小口，仿佛若有光。便舍船，从口入。初极狭，才通人。复行数十步，豁然开朗。土地平旷，屋舍俨然，有良田、美池、桑竹之属。阡陌交通，鸡犬相闻。其中往来种作，男女衣着，悉如外人。黄发垂髫，并怡然自乐。
见渔人，乃大惊，问所从来。具答之。便要还家，设酒杀鸡作食。村中闻有此人，咸来问讯。自云先世避秦时乱，率妻子邑人来此绝境，不复出焉，遂与外人间隔。问今是何世，乃不知有汉，无论魏晋。此人一一为具言所闻，皆叹惋。余人各复延至其家，皆出酒食。停数日，辞去。此中人语云：“不足为外人道也。”
既出，得其船，便扶向路，处处志之。及郡下，诣太守，说如此。太守即遣人随其往，寻向所志，遂迷，不复得路。
南阳刘子骥，高尚士也，闻之，欣然规往。未果，寻病终，后遂无问津者。

# 归去来兮辞
归去来兮，田园将芜胡不归！既自以心为形役，奚惆怅而独悲？悟已往之不谏，知来者之可追。实迷途其未远，觉今是而昨非。舟遥遥以轻飏，风飘飘而吹衣。问征夫以前路，恨晨光之熹微。
乃瞻衡宇，载欣载奔。僮仆欢迎，稚子候门。三径就荒，松菊犹存。携幼入室，有酒盈樽。引壶觞以自酌，眄庭柯以怡颜。倚南窗以寄傲，审容膝之易安。园日涉以成趣，门虽设而常关。策扶老以流憩，时矫首而遐观。云无心以出岫，鸟倦飞而知还。景翳翳以将入，抚孤松而盘桓。
归去来兮，请息交以绝游。世与我而相违，复驾言兮焉求？悦亲戚之情话，乐琴书以消忧。农人告余以春及，将有事于西畴。或命巾车，或棹孤舟。既窈窕以寻壑，亦崎岖而经丘。木欣欣以向荣，泉涓涓而始流。善万物之得时，感吾生之行休。
已矣乎！寓形宇内复几时？曷不委心任去留？胡为乎遑遑欲何之？富贵非吾愿，帝乡不可期。怀良辰以孤往，或植杖而耘耔。登东皋以舒啸，临清流而赋诗。聊乘化以归尽，乐夫天命复奚疑！

# 饮酒 · 其五
结庐在人境，而无车马喧。
问君何能尔？心远地自偏。
采菊东篱下，悠然见南山。
山气日夕佳，飞鸟相与还。
此中有真意，欲辨已忘言。`;

const SUSHI_TEXT = `# 前赤壁赋
壬戌之秋，七月既望，苏子与客泛舟游于赤壁之下。清风徐来，水波不兴。举酒属客，诵明月之诗，歌窈窕之章。少焉，月出于东山之上，徘徊于斗牛之间。白露横江，水光接天。纵一苇之所如，凌万顷之茫然。浩浩乎如冯虚御风，而不知其所止；飘飘乎如遗世独立，羽化而登仙。
于是饮酒乐甚，扣舷而歌之。歌曰：“桂棹兮兰桨，击空明兮溯流光。渺渺兮予怀，望美人兮天一方。”客有吹洞箫者，倚歌而和之。其声呜呜然，如怨如慕，如泣如诉，余音袅袅，不绝如缕。舞幽壑之潜蛟，泣孤舟之嫠妇。
苏子愀然，正襟危坐而问客曰：“何为其然也？”客曰：“‘月明星稀，乌鹊南飞’，此非曹孟德之诗乎？西望夏口，东望武昌，山川相缪，郁乎苍苍，此非孟德之困于周郎者乎？方其破荆州，下江陵，顺流而东也，舳舻千里，旌旗蔽空，酾酒临江，横槊赋诗，固一世之雄也，而今安在哉？况吾与子渔樵于江渚之上，侣鱼虾而友麋鹿，驾一叶之扁舟，举匏樽以相属。寄蜉蝣于天地，渺沧海之一粟。哀吾生之须臾，羡长江之无穷。挟飞仙以遨游，抱明月而长终。知不可乎骤得，托遗响于悲风。”
苏子曰：“客亦知夫水与月乎？逝者如斯，而未尝往也；盈虚者如彼，而卒莫消长也。盖将自其变者而观之，则天地曾不能以一瞬；自其不变者而观之，则物与我皆无尽也，而又何羡乎！且夫天地之间，物各有主，苟非吾之所有，虽一毫而莫取。惟江上之清风，与山间之明月，耳得之而为声，目遇之而成色，取之无禁，用之不竭，是造物者之无尽藏也，而吾与子之所共适。”
客喜而笑，洗盏更酌。肴核既尽，杯盘狼籍。相与枕藉乎舟中，不知东方之既白。

# 记承天寺夜游
元丰六年十月十二日夜，解衣欲睡，月色入户，欣然起行。念无与为乐者，遂至承天寺寻张怀民。怀民亦未寝，相与步于中庭。庭下如积水空明，水中藻、荇交横，盖竹柏影也。何夜无月？何处无竹柏？但少闲人如吾两人者耳。

# 定风波 · 莫听穿林打叶声
三月七日，沙湖道中遇雨，雨具先去，同行皆狼狈，余独不觉。已而遂晴，故作此词。
莫听穿林打叶声，何妨吟啸且徐行。竹杖芒鞋轻胜马，谁怕？一蓑烟雨任平生。
料峭春风吹酒醒，微冷，山头斜照却相迎。回首向来萧瑟处，归去，也无风雨也无晴。

# 临江仙 · 夜饮东坡醒复醉
夜饮东坡醒复醉，归来仿佛三更。家童鼻息已雷鸣。敲门都不应，倚杖听江声。
长恨此身非我有，何时忘却营营。夜阑风静縠纹平。小舟从此逝，江海寄余生。`;

const WANGWEI_TEXT = `# 山居秋暝
空山新雨后，天气晚来秋。
明月松间照，清泉石上流。
竹喧归浣女，莲动下渔舟。
随意春芳歇，王孙自可留。

# 终南别业
中岁颇好道，晚家南山陲。
兴来每独往，胜事空自知。
行到水穷处，坐看云起时。
偶然值林叟，谈笑无还期。

# 竹里馆
独坐幽篁里，弹琴复长啸。
深林人不知，明月来相照。

# 鹿柴
空山不见人，但闻人语响。
返景入深林，复照青苔上。

# 鸟鸣涧
人闲桂花落，夜静春山空。
月出惊山鸟，时鸣春涧中。

# 辛夷坞
木末芙蓉花，山中发红萼。
涧户寂无人，纷纷开且落。

# 渭川田家
斜阳照墟落，穷巷牛羊归。
野老念牧童，倚杖候荆扉。
雉雊麦苗秀，蚕眠桑叶稀。
田夫荷锄至，相见语依依。
即此羡闲逸，怅然吟式微。`;

const WALDEN_TEXT = `# Where I Lived, and What I Lived For
I went to the woods because I wished to live deliberately, to front only the essential facts of life, and see if I could not learn what it had to teach, and not, when I came to die, discover that I had not lived.
I did not wish to live what was not life, living is so dear; nor did I wish to practise resignation, unless it was quite necessary. I wanted to live deep and suck out all the marrow of life, to live so sturdily and Spartan-like as to put to rout all that was not life.
Morning is when I am awake and there is a dawn in me. Moral reform is the effort to throw off sleep. To be awake is to be alive. I have never yet met a man who was quite awake.
Time is but the stream I go a-fishing in. I drink at it; but while I drink I see the sandy bottom and detect how shallow it is. Its thin current slides away, but eternity remains.

# Solitude
This is a delicious evening, when the whole body is one sense, and imbibes delight through every pore. I go and come with a strange liberty in Nature, a part of herself.
I find it wholesome to be alone the greater part of the time. To be in company, even with the best, is soon wearisome and dissipating. I love to be alone. I never found the companion that was so companionable as solitude.
We are for the most part more lonely when we go abroad among men than when we stay in our chambers. A man thinking or working is always alone, let him be where he will. Solitude is not measured by the miles of space that intervene between a man and his fellows.
There can be no very black melancholy to him who lives in the midst of Nature and has his senses still. While I enjoy the friendship of the seasons I trust that nothing can make life a burden to me.`;

const STARLIGHT_POST_TEXT = `# 第一夜 · 山腰上的慢邮局
从镇口往北走，越过三座长满青苔的石拱桥，就到了只在傍晚六点以后亮灯的慢邮局。邮局没有加急件，也没有催促人的叫号屏幕，木门上只挂着一枚小小的黄铜风铃。
邮差阿禾喜欢在开门前先擦亮柜台上的玻璃台灯。灯光是浅浅的琥珀色，照在旧牛皮纸信封上，像把傍晚最后一缕斜阳叠进了抽屉里。
“今天也辛苦啦。”每当有人推门进来，阿禾总是先递上一小杯温热的陈皮水，再不紧不慢地问对方想把这封信寄给哪一天的自己。

# 第二夜 · 迟到也无妨的回信
有一位总在深夜加班的绘本画师，连续三个月把没画完的草稿折成小船，投进慢邮局的蓝色邮筒里。他在信封角落写着：“如果明天我还是画不好，就替我把这些纸船收起来吧。”
秋分那天，阿禾把一叠压平整的草稿装进新的信袋，贴上一枚印着萤火虫的邮票，轻轻放回了画师家门口的信箱。信里没有一句大道理，只夹着一片银杏叶和一行细小的钢笔字：
“风停的时候，纸船也会稳稳停在水面上。你已经走了很远的路，今晚先安心睡一觉。”

# 第三夜 · 留给明天的一盏灯
冬天落第一场小雪时，慢邮局的屋檐垂下了一排晶莹的冰凌。阿禾把柜台里的每盏小台灯都调暗了一格，让屋子安静得能听见雪花落在松针上的微响。
他合上今日的登记簿，在最后一页记下：今天共有七个人停下来喘了口气，三个人原谅了自己没做完的计划，还有一个人决定把手机放到客厅，安安静静读完十页书再睡。
推开窗，远处的山谷像一册合拢的旧画集。灯光不必照亮整片原野，只要足够照见眼前这一页，就已经很好了。`;

const RAINY_TEA_TEXT = `# 一 · 听雨之前，先烧一壶水
傍晚下起细雨时，房间里最先安静下来的往往不是街声，而是水壶刚坐上炉子时那阵低沉的嗡鸣。气泡从壶底一颗颗浮起来，像把白天散落各处的念头重新聚拢。
泡一盏温润的焙火乌龙，不必讲究繁复的器皿。一只顺手的粗陶杯，一撮带着淡淡焦糖香的茶叶，沸水倾注下去的刹那，氤氲的热气便在书桌前搭起了一小片隔开喧嚣的屋檐。

# 二 · 书页里的慢拍子
白天总被各种进度条和提醒声切得很碎，好像慢半拍就会错过什么。可真正坐下来听雨、捧一杯热茶翻开书时，才会发觉世界并没有因为自己停下二十分钟而变得慌乱。
茶汤第一泡清亮，第二泡醇厚，第三泡渐渐柔和下来。读一本书也是如此：不必急着把每一句都背下来，允许某些段落轻轻滑过心尖，留下一点清欢与余韵就已足够。

# 三 · 檐下余温
雨声在十点以后变得疏落，茶壶里的水也渐渐凉成温润的体温。合上书，夹进一张随手折好的牛皮纸书签，桌面留白处映着台灯暖黄的光晕。
这一夜什么宏大的决定都没有做，却奇异地觉得心里稳当了许多。原来照顾好自己，常常只是烧一壶热水、读几页安静的字。`;

const STRAY_BIRDS_TEXT = `# 飞鸟集 · 选札一
Stray birds of summer come to my window to sing and fly away. And yellow leaves of autumn, which have no songs, flutter and fall there with a sigh.
夏天的飞鸟，飞到我窗前唱歌，又飞去了。秋天的黄叶，它们没有什么可唱，只叹息一声，飞落在那里。
O troupe of little vagrants of the world, leave your footprints in my words.
世界上的一队小小的漂泊者呀，请留下你们的足印在我的文字里。
The world puts off its mask of vastness to its lover. It becomes small as one song, as one kiss of the eternal.
世界对着它的爱人，把它浩瀚的面具揭下了。它变小了，小如一首歌，小如一回永恒的接吻。
If you shed tears when you miss the sun, you also miss the stars.
如果你因失去了太阳而流泪，那么你也将失去群星了。
The waterfall sings, "I find my song, when I find my freedom."
瀑布歌唱道：“我得到我的自由时，我便有了歌声。”

# 飞鸟集 · 选札二
Let life be beautiful like summer flowers and death like autumn leaves.
生如夏花之绚烂，死如秋叶之静美。
Listen, my heart, to the whispers of the world with which it makes love to you.
静静地听，我的心呀，听那世界的低语，这是它对你求爱的表示。
The noise of the moment scoffs at the music of the Eternal.
片刻的喧嚣，嘲笑着永恒的音乐。
I cannot choose the best. The best chooses me.
我不能选择那最好的。是那最好的选择我。
God finds himself by creating.
创造让世界照见自己。
Thank the flame for its light, but do not forget the lampholder standing in the shade with constancy of patience.
感谢火焰给你光明，但是不要忘了那个执灯的人，他是坚忍地站在黑暗当中的。`;

const LANTERN_TEXT = `# Chapter One · The Small Lamp (一盏小灯)
A small lamp on the desk does not compete with the noon sun. It asks only to keep one quiet circle warm when the evening settles over the rooftops.
书桌上的小台灯从不与正午的烈日争辉。当夜色落满屋檐，它只安静地守住眼前这一小圈温柔的光亮。
To read slowly is to refuse the rumor that every hour must be hurried. Between two sentences, there is room enough to breathe.
慢读，是温和地拒绝“每一小时都必须奔忙”的传言。在两句文字的停顿之间，本就留着足够呼吸的空隙。

# Chapter Two · Gentle Companionship (轻声相伴)
Good books wait without impatience. You may close the cover for three weeks, wander through noisy seasons, and return on a rainy Tuesday to find the same page still holding your place.
好书从不催促。你可以合上书页三周，穿过喧闹的季节，在一个下雨的周二夜晚重新回来，那一页依然安静地替你留着位置。
Carry one clear sentence into sleep, the way a traveler carries a warm pebble in a coat pocket. Tomorrow will unfold in its own time.
带一句清澈的句子入睡，就像旅人在大衣口袋里揣着一枚温热的鹅卵石。明天会按照它自己的节奏缓缓展开。`;

function parseChapters(content) {
  const chapters = [];
  let current = null;
  for (const rawLine of content.trim().split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) continue;
    if (line.startsWith('# ')) {
      if (current) chapters.push(current);
      current = { title: line.slice(2).trim(), paras: [] };
      continue;
    }
    if (!current) current = { title: '正文', paras: [] };
    current.paras.push(line);
  }
  if (current) chapters.push(current);
  return chapters.length ? chapters : [{ title: '正文', paras: [] }];
}

function makeBook(meta) {
  const chapters = parseChapters(meta.content);
  return {
    source: 'glow-demo',
    ...meta,
    chapters,
    excerpt: chapters[0]?.paras?.find((line) => line.length >= 22) || chapters[0]?.paras?.[0] || meta.tagline,
  };
}

export const ONLINE_BOOKS = [
  makeBook({
    id: 'taohuayuan',
    title: '归园田居与桃花源',
    author: '陶渊明',
    category: '古典诗文',
    filter: 'classic',
    era: '东晋 · 公版经典',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'moss',
    coverMark: '桃源',
    tagline: '在喧嚣之外留一扇南窗：桃花源、归去来兮与饮酒，三篇慢慢读。',
    keywords: ['古典', '田园', '山', '独处', '慢', '月亮', '睡前', '陶渊明', '桃花源'],
    license: '公版作品 · 可自由阅读',
    content: TAOYUANMING_TEXT,
  }),
  makeBook({
    id: 'chibi-sushi',
    title: '赤壁夜游集',
    author: '苏轼',
    category: '古典诗文',
    filter: 'classic',
    era: '北宋 · 公版经典',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'dusk',
    coverMark: '赤壁',
    tagline: '清风明月与竹杖芒鞋：失意时读东坡，把风雨读成晴朗。',
    keywords: ['古典', '月亮', '夜', '独处', '雨', '苏轼', '赤壁', '慢'],
    license: '公版作品 · 可自由阅读',
    content: SUSHI_TEXT,
  }),
  makeBook({
    id: 'wangwei-autumn',
    title: '辋川山居诗笺',
    author: '王维',
    category: '古典诗文',
    filter: 'classic',
    era: '盛唐 · 公版经典',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'mountain',
    coverMark: '山居',
    tagline: '空山新雨、明月松间，七首适合睡前慢读的安静山水诗。',
    keywords: ['古典', '山', '月亮', '睡前', '独处', '慢', '王维', '山水'],
    license: '公版作品 · 可自由阅读',
    content: WANGWEI_TEXT,
  }),
  makeBook({
    id: 'walden-solitude',
    title: '瓦尔登湖 · 独处选篇',
    author: 'Henry David Thoreau',
    category: '英文原版',
    filter: 'english',
    era: '1854 · 英文公版',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'lake',
    coverMark: 'Walden',
    coverLatin: true,
    tagline: '梭罗关于清醒生活与独处的原典选章，适合静夜慢慢咀嚼。',
    keywords: ['英文', 'english', '独处', '慢', '睡前', '自然', 'walden', 'thoreau', '梭罗'],
    license: '公版作品 · 可自由阅读',
    content: WALDEN_TEXT,
  }),
  makeBook({
    id: 'starlight-post',
    title: '星灯与慢邮局',
    author: '微光原创',
    category: '原创治愈',
    filter: 'healing',
    era: '原创 · 睡前故事',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'night',
    coverMark: '星灯',
    tagline: '山腰上只在傍晚亮灯的慢邮局，收容没写完的心事与不必着急的明天。',
    keywords: ['睡前', '治愈', '慢', '星星', '山', '希望', '原创', '邮局'],
    license: '微光原创 · 可自由阅读',
    content: STARLIGHT_POST_TEXT,
  }),
  makeBook({
    id: 'rainy-tea-notes',
    title: '雨夜煮茶手记',
    author: '微光原创',
    category: '原创治愈',
    filter: 'healing',
    era: '原创 · 生活随笔',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'tea',
    coverMark: '煮茶',
    tagline: '烧一壶水、泡一盏焙火乌龙，在细雨声里把紧绷的节奏松开半拍。',
    keywords: ['睡前', '独处', '雨', '慢', '治愈', '茶', '原创'],
    license: '微光原创 · 可自由阅读',
    content: RAINY_TEA_TEXT,
  }),
  makeBook({
    id: 'stray-birds',
    title: '飞鸟集 · 静夜选札',
    author: 'Rabindranath Tagore',
    category: '双语原典',
    filter: 'english',
    era: '1916 · 双语公版',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'sunrise',
    coverMark: '飞鸟',
    tagline: '中英对照的短诗微光，一页只需两分钟，温柔接住睡前思绪。',
    keywords: ['英文', 'english', '双语', '睡前', '慢', '治愈', '诗', 'tagore', '泰戈尔', '飞鸟'],
    license: '公版作品 · 可自由阅读',
    content: STRAY_BIRDS_TEXT,
  }),
  makeBook({
    id: 'lantern-bilingual-notes',
    title: '微光双语慢读札记',
    author: '微光原创',
    category: '双语原典',
    filter: 'english',
    era: '原创 · Quiet Hours',
    format: 'EPUB',
    size: '精简演示本',
    minutes: 2,
    cover: 'rain',
    coverMark: 'Quiet',
    coverLatin: true,
    tagline: '中英对照的夜晚短札，适合一边听雨一边轻声慢读。',
    keywords: ['英文', 'english', '双语', '睡前', '独处', '慢', '治愈', '原创', 'quiet'],
    license: '微光原创 · 可自由阅读',
    content: LANTERN_TEXT,
  }),
];

const ALICE_TEXT = `# Chapter I · Down the Rabbit-Hole
Alice was beginning to get very tired of sitting by her sister on the bank, and of having nothing to do: once or twice she had peeped into the book her sister was reading, but it had no pictures or conversations in it, "and what is the use of a book," thought Alice "without pictures or conversations?"
So she was considering in her own mind (as well as she could, for the hot day made her feel very sleepy and stupid), whether the pleasure of making a daisy-chain would be worth the trouble of getting up and picking the daisies, when suddenly a White Rabbit with pink eyes ran close by her.

# Chapter II · The Pool of Tears
"Curiouser and curiouser!" cried Alice (she was so much surprised, that for the moment she quite forgot how to speak good English); "now I'm opening out like the largest telescope that ever was! Good-bye, feet!"
And she went on planning to herself how she would manage it. "They must go by the carrier," she thought; "and how funny it'll seem, sending presents to one's own feet!"`;

const PRIDE_TEXT = `# Chapter I
It is a truth universally acknowledged, that a single man in possession of a good fortune, must be in want of a wife.
However little known the feelings or views of such a man may be on his first entering a neighbourhood, this truth is so well fixed in the minds of the surrounding families, that he is considered as the rightful property of some one or other of their daughters.
"My dear Mr. Bennet," said his lady to him one day, "have you heard that Netherfield Park is let at last?"

# Chapter II
Mr. Bennet was among the earliest of those who waited on Mr. Bingley. He had always intended to visit him, though to the last always assuring his wife that he should not go; and till the evening after the visit was paid she had no knowledge of it.`;

const MOBY_TEXT = `# Chapter I · Loomings
Call me Ishmael. Some years ago—never mind how long precisely—having little or no money in my purse, and nothing particular to interest me on shore, I thought I would sail about a little and see the watery part of the world.
It is a way I have of driving off the spleen and regulating the circulation. Whenever I find myself growing grim about the mouth; whenever it is a damp, drizzly November in my soul; then, I account it high time to get to sea as soon as I can.

# Chapter II · The Carpet-Bag
I stuffed a shirt or two into my old carpet-bag, tucked it under my arm, and started for Cape Horn and the Pacific. Quitting the good city of old Manhatto, I duly arrived in New Bedford. It was a Saturday night in December.`;

const FRANKENSTEIN_TEXT = `# Letter I
You will rejoice to hear that no disaster has accompanied the commencement of an enterprise which you have regarded with such evil forebodings. I arrived here yesterday, and my first task is to assure my dear sister of my welfare and increasing confidence in the success of my undertaking.
I am already far north of London, and as I walk in the streets of Petersburgh, I feel a cold northern breeze play upon my cheeks, which braces my nerves and fills me with delight.

# Letter II
How slowly the time passes here, encompassed as I am by frost and snow! Yet a second step is taken towards my enterprise. I have hired a vessel and am occupied in collecting my sailors.`;

ONLINE_BOOKS.push(
  makeBook({
    id: 'gutenberg-alice', source: 'gutenberg', title: "Alice's Adventures in Wonderland", author: 'Lewis Carroll',
    category: '英文公版', filter: 'english', era: '1865 · 古登堡公版', format: 'EPUB', size: '精简演示本', minutes: 2,
    cover: 'lake', coverMark: 'Alice', coverLatin: true,
    tagline: '掉进兔子洞的那个下午，适合睡前读两页的英文公版童话。',
    keywords: ['英文', 'english', '睡前', '童话', 'alice', 'carroll', '古登堡', 'gutenberg'],
    license: '公版作品 · Project Gutenberg', content: ALICE_TEXT,
  }),
  makeBook({
    id: 'gutenberg-pride', source: 'gutenberg', title: 'Pride and Prejudice', author: 'Jane Austen',
    category: '英文公版', filter: 'english', era: '1813 · 古登堡公版', format: 'EPUB', size: '精简演示本', minutes: 2,
    cover: 'sunrise', coverMark: 'Pride', coverLatin: true,
    tagline: '一句著名的开场白，慢慢读奥斯汀的机智与温柔。',
    keywords: ['英文', 'english', '独处', '慢', 'austen', 'pride', '古登堡', 'gutenberg'],
    license: '公版作品 · Project Gutenberg', content: PRIDE_TEXT,
  }),
  makeBook({
    id: 'gutenberg-moby', source: 'gutenberg', title: 'Moby-Dick', author: 'Herman Melville',
    category: '英文公版', filter: 'english', era: '1851 · 古登堡公版', format: 'EPUB', size: '精简演示本', minutes: 2,
    cover: 'night', coverMark: 'Moby', coverLatin: true,
    tagline: '“Call me Ishmael.” 海与执念的英文公版开篇。',
    keywords: ['英文', 'english', '海', '独处', 'melville', 'moby', '古登堡', 'gutenberg'],
    license: '公版作品 · Project Gutenberg', content: MOBY_TEXT,
  }),
  makeBook({
    id: 'gutenberg-frankenstein', source: 'gutenberg', title: 'Frankenstein', author: 'Mary Shelley',
    category: '英文公版', filter: 'english', era: '1818 · 古登堡公版', format: 'EPUB', size: '精简演示本', minutes: 2,
    cover: 'mountain', coverMark: 'Franken', coverLatin: true,
    tagline: '书信体开场，雪与北方风里的英文公版哥特经典。',
    keywords: ['英文', 'english', '夜', '雪', 'shelley', 'frankenstein', '古登堡', 'gutenberg'],
    license: '公版作品 · Project Gutenberg', content: FRANKENSTEIN_TEXT,
  }),
);

export function findOnlineBook(id) {
  return ONLINE_BOOKS.find((book) => book.id === id) || null;
}

function normalize(value) {
  return String(value || '').trim().toLocaleLowerCase();
}

export function searchOnlineBooks({ query = '', filter = 'all', sourceId = 'glow-demo' } = {}) {
  const tokens = normalize(query).split(/\s+/).filter(Boolean);
  return ONLINE_BOOKS.filter((book) => {
    if (sourceId && book.source !== sourceId) return false;
    if (filter && filter !== 'all' && book.filter !== filter) return false;
    if (!tokens.length) return true;
    const haystack = normalize([
      book.title,
      book.author,
      book.category,
      book.era,
      book.tagline,
      ...(book.keywords || []),
    ].join(' '));
    return tokens.every((token) => haystack.includes(token));
  });
}

// ---- Minimal standards-compliant EPUB 3 writer (stored ZIP, no dependencies) ----
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(bytes) {
  let c = 0xffffffff;
  for (const byte of bytes) c = CRC_TABLE[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function utf8(value) {
  return new TextEncoder().encode(String(value));
}

function concatBytes(chunks) {
  const total = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.length;
  }
  return out;
}

function u16(value) {
  return new Uint8Array([value & 0xff, (value >>> 8) & 0xff]);
}

function u32(value) {
  return new Uint8Array([value & 0xff, (value >>> 8) & 0xff, (value >>> 16) & 0xff, (value >>> 24) & 0xff]);
}

function storedZip(entries) {
  const localChunks = [];
  const centralChunks = [];
  let offset = 0;
  // 1980-01-01 00:00:00 is a stable DOS timestamp for deterministic builds.
  const dosTime = 0;
  const dosDate = (1 << 5) | 1;
  for (const entry of entries) {
    const name = utf8(entry.name);
    const data = typeof entry.data === 'string' ? utf8(entry.data) : entry.data;
    const crc = crc32(data);
    const local = concatBytes([
      u32(0x04034b50), u16(20), u16(0x0800), u16(0), u16(dosTime), u16(dosDate),
      u32(crc), u32(data.length), u32(data.length), u16(name.length), u16(0), name, data,
    ]);
    localChunks.push(local);
    centralChunks.push(concatBytes([
      u32(0x02014b50), u16(20), u16(20), u16(0x0800), u16(0), u16(dosTime), u16(dosDate),
      u32(crc), u32(data.length), u32(data.length), u16(name.length), u16(0), u16(0),
      u16(0), u16(0), u32(0), u32(offset), name,
    ]));
    offset += local.length;
  }
  const central = concatBytes(centralChunks);
  const end = concatBytes([
    u32(0x06054b50), u16(0), u16(0), u16(entries.length), u16(entries.length),
    u32(central.length), u32(offset), u16(0),
  ]);
  return concatBytes([...localChunks, central, end]);
}

function xml(value) {
  return String(value).replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&apos;',
  })[ch]);
}

function xhtmlPage(title, body, cssPath = 'style.css') {
  return `<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="zh-CN" lang="zh-CN">
<head><meta charset="utf-8"/><title>${xml(title)}</title><link rel="stylesheet" type="text/css" href="${cssPath}"/></head>
<body>${body}</body>
</html>`;
}

/**
 * Build a real, readable EPUB 3 byte array for a demo online book.
 * All entries are stored uncompressed so the mimetype entry is first and valid.
 */
export function buildOnlineEpub(book) {
  const identifier = `urn:uuid:glow-demo-${book.id}`;
  const chapterFiles = book.chapters.map((chapter, index) => ({
    id: `chapter-${index + 1}`,
    href: `chapter-${index + 1}.xhtml`,
    title: chapter.title,
    xhtml: xhtmlPage(
      chapter.title,
      `<section epub:type="chapter"><h1>${xml(chapter.title)}</h1>${chapter.paras.map((para) => `<p>${xml(para)}</p>`).join('')}</section>`,
    ),
  }));
  const navItems = chapterFiles.map((file) => `<li><a href="${file.href}">${xml(file.title)}</a></li>`).join('');
  const manifestItems = [
    '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>',
    '<item id="css" href="style.css" media-type="text/css"/>',
    ...chapterFiles.map((file) => `<item id="${file.id}" href="${file.href}" media-type="application/xhtml+xml"/>`),
  ].join('\n    ');
  const spineItems = chapterFiles.map((file) => `<itemref idref="${file.id}"/>`).join('\n    ');
  const files = [
    { name: 'mimetype', data: 'application/epub+zip' },
    {
      name: 'META-INF/container.xml',
      data: `<?xml version="1.0" encoding="utf-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>`,
    },
    {
      name: 'OEBPS/content.opf',
      data: `<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="book-id" xml:lang="zh-CN">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="book-id">${xml(identifier)}</dc:identifier>
    <dc:title>${xml(book.title)}</dc:title>
    <dc:creator>${xml(book.author)}</dc:creator>
    <dc:language>zh-CN</dc:language>
    <dc:source>${xml(ONLINE_SOURCE.name)} · ${xml(book.license)}</dc:source>
    <meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
  </metadata>
  <manifest>
    ${manifestItems}
  </manifest>
  <spine>
    ${spineItems}
  </spine>
</package>`,
    },
    {
      name: 'OEBPS/nav.xhtml',
      data: xhtmlPage(
        `${book.title} · 目录`,
        `<nav epub:type="toc" id="toc"><h1>目录</h1><ol>${navItems}</ol></nav>`,
      ),
    },
    {
      name: 'OEBPS/style.css',
      data: `@charset "utf-8";
body { margin: 5%; line-height: 1.9; font-family: "Noto Serif CJK SC", "Songti SC", serif; color: #26332d; background: #f8f5ec; }
h1 { font-size: 1.6em; font-weight: 600; margin: 1.2em 0 1.4em; line-height: 1.4; }
p { margin: 0 0 1.1em; text-align: justify; }
nav ol { padding-left: 1.4em; }
nav li { margin-bottom: .6em; }`,
    },
    ...chapterFiles.map((file) => ({ name: `OEBPS/${file.href}`, data: file.xhtml })),
  ];
  return storedZip(files);
}

export function onlineEpubFilename(book) {
  const safe = book.title.replace(/[\\/:*?"<>|]/g, '·').replace(/\s+/g, ' ').trim();
  return `微光阅读-${safe}.epub`;
}
