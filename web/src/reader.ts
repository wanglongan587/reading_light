import ePub, { EpubCFI } from 'epubjs';
import type { BridgeCommand, BridgeCommandEnvelope, BridgeEvent, BridgeEventEnvelope, BridgeHighlight, BridgeTheme, ReaderMode, ZenAction } from './bridge.generated';

/** Host → WebView payload; the discriminated union is generated from the Rust contract. */
type Command = BridgeCommandEnvelope;
type Theme = BridgeTheme;
type Highlight = BridgeHighlight;
type Mode = ReaderMode;
type DictTuple = readonly [headword: string, reading: string, brief: string, literaryNote: string];
type DictEntry = { headword: string; reading: string; brief: string; literaryNote: string };

const ZEN_ACTIONS = new Set<ZenAction>(['exit_focus', 'toc', 'typography', 'prev', 'next', 'search']);
function parseZenAction(value?: string): ZenAction | null {
 return value && ZEN_ACTIONS.has(value as ZenAction) ? (value as ZenAction) : null;
}

declare global { interface Window { ipc?:{postMessage:(s:string)=>void}; glowReceive:(cmd:Command)=>void; __events?:unknown[] } }

// Calibrated v2.3 bipolar highlight ink tokens (DESIGN.md §2.2)
const HIGHLIGHT_COLORS_LIGHT: Record<string, string> = {
 amber: '#9E5E16',
 sage: '#2C7352',
 rose: '#AF4556',
 prism: '#4D5E91',
};
const HIGHLIGHT_COLORS_DARK: Record<string, string> = {
 amber: '#E0A854',
 sage: '#6CC096',
 rose: '#DF8A97',
 prism: '#92A8D6',
};

// Synchronized 112-entry offline literary glossary (source: crates/core/src/dictionary.rs)
const OFFLINE_DICT: readonly DictTuple[] = [["豁然开朗","huò rán kāi lǎng","从狭窄幽暗处忽然步入开阔明亮的境地；也形容思绪陡然贯通。","语出陶渊明《桃花源记》：“复行数十步，豁然开朗。”"],["落英缤纷","luò yīng bīn fēn","坠落的花瓣繁多而纷扬，色彩柔和错落。","“英”指花朵，句中既有花瓣飘落之态，亦有春林静谧之气。"],["怡然自乐","yí rán zì lè","安适愉快、自得其乐，不依赖外界喧哗。","“怡然”指心神舒缓平和的喜悦。"],["黄发垂髫","huáng fà chuí tiáo","借指老人与孩童。","古人称高龄老人发白转黄为“黄发”，孩童垂下的额发为“垂髫”。"],["阡陌交通","qiān mò jiāo tōng","田间南北与东西走向的小路纵横相通。","南北为“阡”，东西为“陌”，此处写乡野安宁互通的景象。"],["心为形役","xīn wéi xíng yì","内心被外在形体、生计或世俗牵绊所驱使。","出自《归去来兮辞》，是陶渊明回望仕途、决定顺从本心的转折句。"],["熹微","xī wēi","清晨天光初现、柔和微弱的样子。","“恨晨光之熹微”以微光映衬归家途中的急切与柔情。"],["出岫","chū xiù","云雾自然地从山谷岩穴间飘散而出。","“云无心以出岫，鸟倦飞而知还”比喻顺应本性、不执着于进退。"],["盘桓","pán huán","流连徘徊、不忍遽去。","“抚孤松而盘桓”写人在暮色中轻抚青松的从容驻足。"],["既望","jì wàng","农历每月十六日，即满月（望日）之后的第一天。","农历十五称“望”，十六称“既望”，月色依然饱满清亮。"],["清风徐来","qīng fēng xú lái","清爽的晚风缓缓拂过。","《前赤壁赋》开篇八字“清风徐来，水波不兴”定下整篇的澄澈基调。"],["羽化而登仙","yǔ huà ér dēng xiān","轻盈飘然、仿佛脱去尘累而凌空飞升。","苏轼以极轻的意象写出江上泛舟时的身心舒展。"],["愀然","qiǎo rán","神色变得凝重、肃然或略带忧思。","常用于情绪从欢畅转向沉思的叙事转折处。"],["扁舟","piān zhōu","轻盈小巧的一叶小船（此处“扁”读 piān）。","中国古典文学中常象征自由、远游与江湖淡泊。"],["沧海一粟","cāng hǎi yī sù","大海中的一粒小米，喻个体在浩瀚时空里的渺小。","苏轼先言“渺沧海之一粟”，继而转入“物与我皆无尽也”的旷达。"],["须臾","xū yú","极短的片刻时间。","“哀吾生之须臾，羡长江之无穷”对比短暂人生与永恒江流。"],["无尽藏","wú jìn zàng","取用不竭的宝藏（此处“藏”读 zàng）。","原为佛家语，苏轼借指江上清风与山间明月这类不需占有的丰饶之美。"],["藻荇交横","zǎo xìng jiāo héng","水草纵横交错的样子。","《记承天寺夜游》借水中藻荇喻月下竹柏疏影，全篇不著一“月”字而月色满庭。"],["闲人","xián rén","不急于奔忙逐利、仍有余暇欣赏月色与草木的人。","在苏轼笔下，“闲人”并非贬义，而是保有清静心境的温柔自嘲。"],["竹杖芒鞋","zhú zhàng máng xié","竹子手杖与草编凉鞋，指轻便朴素的行装。","即便遇雨狼狈，手中一杖、脚下一履仍能步履轻快。"],["一蓑烟雨","yī suō yān yǔ","披着一件蓑衣在烟雨中从容前行，喻坦然面对人生起伏。","“一蓑烟雨任平生”是东坡面对逆境最具治愈力的一句词。"],["料峭","liào qiào","形容早春微寒、带着清冽寒意的风。","“料峭春风吹酒醒”以微冷反衬后文“山头斜照却相迎”的暖意。"],["萧瑟","xiāo sè","草木摇落、风声凄清的样子；亦指经历过的低谷处境。","回头看刚刚走过的风雨处，心定之后便“也无风雨也无晴”。"],["营营","yíng yíng","为了世俗得失而往来奔波、劳神不息的样子。","“何时忘却营营”道出每个疲惫夜晚想放下执念的心愿。"],["縠纹","hú wén","如轻纱绉绸般细密柔软的水面波纹。","“夜阑风静縠纹平”写深夜风止水静，心境亦随之归于平缓。"],["秋暝","qiū míng","秋日的傍晚时分，“暝”指日暮天色渐暗。","王维以雨后薄暮写山居，明暗冷暖交织成一幅水墨画。"],["行到水穷处","xíng dào shuǐ qióng chù","漫步走到溪流尽头，不再焦虑无路可走。","下句“坐看云起时”展现随遇而安、在停顿处看见新风景的禅意。"],["幽篁","yōu huáng","幽静深密的竹林。","“独坐幽篁里”以青翠安静的竹林隔开尘嚣。"],["返景","fǎn yǐng","傍晚夕阳西斜时回照入林的余晖（“景”同“影”，指日光）。","出自王维《鹿柴》，一束斜阳照在青苔上，反衬深林极静。"],["依依","yī yī","柔和轻缓、眷恋不舍或亲切从容的神态。","“相见语依依”写乡邻傍晚归途上不紧不慢的闲话家常。"],["留白","liú bái","刻意保留空白与停顿，让视线与思绪得以呼吸。","书画与生活皆贵在留白——不必把每一分钟都填满。"],["怅然","chàng rán","若有所失、微微惆怅而不激烈的失落感。","多指触景生情时的片刻出神。"],["氤氲","yīn yūn","烟气、雾霭或茶香轻轻弥漫萦绕的样子。","常用来描绘雨夜灯光、热茶水汽与山间薄雾的柔和质感。"],["阑珊","lán shān","将尽、渐稀或灯光零落微弱的样子。","如“灯火阑珊处”，指喧闹退去之后仍安静亮着的一盏灯。"],["羁旅","jī lǚ","长期旅居异乡、漂泊在外的生活状态。","古典诗词常见主题，常寄托思乡与自我安顿之情。"],["逍遥","xiāo yáo","悠然自得、不受拘束的精神舒展。","源自《庄子·逍遥游》，重在内心通透而非外物占有。"],["deliberately","/dɪˈlɪb.ə.rət.li/","从容而清醒地；带着觉察、有意识地去生活或行动。","Thoreau wrote 'to live deliberately'—choosing presence over rush."],["solitude","/ˈsɒl.ɪ.tjuːd/","丰盈而安宁的独处（不同于感到匮乏的孤独 loneliness）。","在文学中常指向与自己温柔相处的安静时光。"],["resignation","/ˌrez.ɪɡˈneɪ.ʃən/","无奈的顺从、听天由命地放弃抵抗。","梭罗在《瓦尔登湖》中说他不想过毫无生气的“凑合人生”。"],["marrow","/ˈmær.əʊ/","精髓、核心滋养（本义为骨髓）。","'suck out all the marrow of life' 意为深深品味生活最本真的滋味。"],["wholesome","/ˈhəʊl.səm/","有益身心健康、使人清爽安稳的。","梭罗称大部分时间的独处对心神而言是 wholesome 的。"],["wearisome","/ˈwɪə.ri.səm/","令人疲倦乏力、耗散心神的。","形容即便身处人群，过度社交也会悄然消耗安静的能量。"],["melancholy","/ˈmel.ən.kɒl.i/","深沉而安静的忧郁、淡淡的哀愁。","古典文学常将其视作沉思与敏感心灵的底色。"],["imbibes","/ɪmˈbaɪbz/","深深汲取、仿佛每一寸感官都在吸收滋养。","'imbibes delight through every pore' 描绘黄昏漫步时通透的愉悦。"],["vagrants","/ˈveɪ.ɡrənts/","自由漂泊的旅人、没有固定归处的漫游者。","泰戈尔用 'little vagrants' 温柔地称呼风、落叶与掠过窗前的飞鸟。"],["constancy","/ˈkɒn.stən.si/","恒久不变的坚守、安静而长情的陪伴。","出自《飞鸟集》：灯座在阴影里以 constancy 托举着光明。"],["ephemeral","/ɪˈfem.ər.əl/","朝生暮死般的、转瞬即逝却动人的。","常用来形容黄昏云彩、花期与某个值得珍惜的阅读片刻。"],["serene","/səˈriːn/","澄澈宁静、波澜不惊的。","带有天空放晴、湖面平整般的安抚质感。"],["luminous","/ˈluː.mɪ.nəs/","散发柔和微光的、清亮而通透的。","既可形容月光与灯晕，也可形容一段清晰动人的文字。"],["sanctuary","/ˈsæŋk.tʃu.ə.ri/","庇护所、心灵可以安全停泊的静谧空间。","书房与书页，正是繁忙世界之外随手可及的 sanctuary。"],["静谧","jìng mì","安宁清净、没有丝毫躁扰的柔和安静。","比单纯的无声多了一层温润的包容感，常形容夜色与书房。"],["余韵","yú yùn","乐声、茶香或好句子在停顿之后仍萦绕心间的悠长回味。","合上书页后的片刻出神，正是文字在心里留下的余韵。"],["清欢","qīng huān","淡雅素净、不借外物喧闹的细微欢喜。","苏轼有“人间有味是清欢”，指一壶清茶、几页闲书中的安然。"],["素履","sù lǚ","朴素无华的鞋履，常喻保持本心、不炫耀也不急躁地前行。","“素履以往”意为带着简单清明的初心，安稳走自己的路。"],["松弛","sōng chí","卸下紧绷与戒备，让身体与心绪回到舒展自然的节律。","并非懈怠，而是允许自己像拉满后轻轻放下的弓弦一样休整。"],["微澜","wēi lán","水面上轻柔细小的波纹，也指心中泛起的细微触动。","读书时偶遇一句知心话，心湖便会轻轻荡开一阵微澜。"],["澄澈","chéng chè","水清见底、通透无浊，亦形容思绪明朗清净。","常用于雨过天晴、情绪沉淀之后的清明状态。"],["栖息","qī xī","飞鸟归林停歇，引申为疲惫的心灵找到安心歇脚之处。","每天睡前的十分钟阅读，就是让思绪安稳栖息的枝头。"],["片刻","piàn kè","短暂却完整的一小段时间。","哪怕一天只有片刻属于自己，也足够把心重新安放稳当。"],["归途","guī tú","回家的路，也指从外界喧嚣回到内在安宁的过程。","文学中常以归途映照卸下防备、找回自我的瞬间。"],["灯火","dēng huǒ","夜色里温暖亮着的灯光，象征人间烟火与长情守候。","桌前的一盏台灯，就是夜晚最温柔的坐标。"],["远行","yuǎn xíng","离开熟悉原地去往更辽阔之处，也指借由书页展开的精神漫游。","身体留在一盏灯下，思绪却能随文字完成一场安静的远行。"],["潮汐","cháo xī","海水有节律的涨落，常喻情绪与精力自然的起伏周期。","理解情绪如潮汐，便不再为低落时的退潮感到自责。"],["tranquility","/træŋˈkwɪl.ə.ti/","宁静致远的平和心境，不受外界浮躁惊扰。","常与静湖、晚风与独处书房相伴出现。"],["stillness","/ˈstɪl.nəs/","万籁俱寂时的静止与沉定。","在 stillness 之中，细小的灵感与内在声音往往更容易浮现。"],["reverie","/ˈrev.ər.i/","温柔的白日梦、沉醉其中的出神遐想。","雨天望向窗外或在书页间短暂停顿，便是一场轻盈的 reverie。"],["equanimity","/ˌek.wəˈnɪm.ə.ti/","面对顺逆境遇仍能保持的从容定力与内心的平稳。","与苏轼“也无风雨也无晴”的旷达心境遥相呼应。"],["impermanence","/ɪmˈpɜː.mə.nəns/","无常；万物不断流转变化的本质。","看见无常既让人珍惜眼前一页微光，也让人相信低谷终会过去。"],["serenity","/səˈren.ə.ti/","澄净安详、云淡风轻的内在安定。","带有被温柔接住后的明朗平静。"],["resilience","/rɪˈzɪl.jəns/","韧性；经历弯曲或疲惫之后，慢慢恢复舒展的力量。","真正的 resilience 不是硬撑，而是允许自己先休息再出发。"],["twilight","/ˈtwaɪ.laɪt/","黄昏薄暮或拂晓微明，昼夜柔和交接的过渡时刻。","蓝调时刻的天色与台灯微光相遇，是极适合慢读的时分。"],["lullaby","/ˈlʌl.ə.baɪ/","摇篮曲；任何轻柔缓慢、能安抚入眠的声音或文字节律。","细雨声与舒缓的朗读语速，都是写给成年人的温柔 lullaby。"],["lantern","/ˈlæn.tən/","提灯、暖光灯笼；在暗处护住一小片光亮与方向的器物。","提一盏灯不必照亮整座山林，照见眼前一步就足以安心。"],["haven","/ˈheɪ.vən/","避风港、可以安心歇脚的温柔所在。","愿每一座本地书房都成为远离信息焦虑的 quiet haven。"],["solace","/ˈsɒl.əs/","慰藉；在疲惫或失落时轻轻托住情绪的温暖安慰。","一句恰好读懂此刻心情的文字，胜过千言说教的 solace。"],["quietude","/ˈkwaɪ.ə.tjuːd/","清静恬淡的状态，偏重内心远离纷扰后的悠然。","比 quiet 更具文学气息，常形容长夜独坐读书的氛围。"],["palimpsest","/ˈpæl.ɪmp.sest/","重写羊皮纸；层层叠印着旧日痕迹却又承载新文字的事物或记忆。","常用来比喻一座老城或个人记忆：旧经验并未彻底消失，而是隐约透出底色。"],["catharsis","/kəˈθɑː.sɪs/","情感宣泄后的澄明净化，经历深层共鸣后的轻盈释怀。","源自亚里士多德《诗学》，指悲剧或动人文本带来的心灵洗涤。"],["halcyon","/ˈhæl.si.ən/","宁静晴朗、无风无浪的黄金时光。","典出古希腊翠鸟筑巢令冬海平静的传说，多用来追忆温柔旧日。"],["chiaroscuro","/kiˌɑː.rəˈskʊə.rəʊ/","明暗对照法；光与影交错烘托出的立体层次与氛围。","源自意大利语“明与暗”，既见于古典油画，也用于形容冷暖交织的叙事笔调。"],["aphorism","/ˈæf.ə.rɪ.zəm/","凝练而发人深省的格言、警句或断想。","蒙田、帕斯卡与尼采等思想家皆善用简短 aphorism 留住一闪而过的洞见。"],["allegory","/ˈæl.ə.ɡər.i/","寓言体；借由表层故事或意象隐喻更深层的哲思与人心。","阅读寓言时，表面情节与内在象征往往像两层并行展开的乐谱。"],["sublime","/səˈblaɪm/","崇高而令人生敬畏之美，宏大得让人一时失语。","美学中常与雪山、星空、沧海相连，区别于小巧精致的精致之美。"],["pastoral","/ˈpɑː.stər.əl/","田园牧歌式的；描绘乡野、林泉与质朴慢生活的温和格调。","与陶渊明田园诗意东西呼应，皆寄托远离繁杂尘嚣的向往。"],["contemplative","/kənˈtem.plə.tɪv/","沉思的、静观的；不急于下判断，而是安安静静凝望与体会。","慢读本身就是一种 contemplative practice（静观练习）。"],["stoicism","/ˈstəʊ.ɪ.sɪ.zəm/","斯多葛主义；专注自己可掌控之事，对外在起伏保持清明与节制。","马可·奥勒留《沉思录》的核心底色：温柔而坚定地安顿内心。"],["ineffable","/ɪnˈef.ə.bəl/","难以言喻的；美好或深邃得超越语言边界。","读到极动人处却说不出评语的片刻，正是 ineffable 的质感。"],["liminal","/ˈlɪm.ɪ.nəl/","阈限的、过渡地带般的；处在旧阶段刚落幕、新阶段尚未完全展开之间。","清晨未醒、列车穿隧道、合上一本书尚未翻开下一本，都是温柔的 liminal space。"],["serendipity","/ˌser.ənˈdɪp.ə.ti/","不期而遇的美好巧合、无意间拾得的惊喜。","在旧书店随手抽出一本书、或某句划线恰巧接住今晚心情，都是阅读里的 serendipity。"],["nostalgia","/nɒsˈtæl.dʒə/","带着温柔微痛的怀旧与思乡之情。","词源由希腊语“归途”与“隐痛”构成，常在旧纸香与雨声中悄然浮起。"],["zeitgeist","/ˈzaɪt.ɡaɪst/","时代精神；一个特定年代共同呼吸的思潮、审美与情绪底色。","借自德语，阅读经典时能借由人物对话触摸百年前的 zeitgeist。"],["ascetic","/əˈset.ɪk/","克己简朴的、主动减少外物冗余以守住内心清明的。","既可指清修苦行，也常用于形容极简克制的写作与生活美学。"],["labyrinth","/ˈlæb.ə.rɪnθ/","曲折深邃的迷宫，亦喻复杂交织的记忆、图书馆与命运。","博尔赫斯笔下反复出现的核心意象：每一本书都是一座通向他处的迷宫。"],["resonance","/ˈrez.ən.əns/","共振、回响；文字与读者的真实生命经验产生同频震动。","微光“文字的回响”便取此意：好句子隔着时空仍能与你轻轻共振。"],["patina","/ˈpæt.ɪ.nə/","包浆、岁月温润的旧泽；器物或书页经长久陪伴留下的柔和光泽。","反复翻阅、留有批注的书，便在时光里养出了独属于你的 patina。"],["petrichor","/ˈpet.rɪ.kɔːr/","久旱逢雨后，雨滴落进干燥泥土与石阶时散发出的清冽泥土香。","极受文学喜爱的造词，一闻到它便仿佛看见雨夜窗台与书灯。"],["sonder","/ˈsɒn.dər/","忽然意识到身旁每个擦肩而过的陌生人，都拥有同样丰沛复杂的完整人生。","带来一种既谦卑又温柔的共情，让孤独在灯火阑珊处得到抚慰。"],["vernal","/ˈvɜː.nəl/","春日的、带着初生新绿与温和生机的。","常见于古典英诗与自然随笔，如 vernal equinox（春分）与春风。"],["tapestry","/ˈtæp.ə.stri/","织锦挂毯；喻由众多细微人物、伏笔与时光编织而成的宏阔画卷。","长篇小说往往像一张徐徐展开的 tapestry，读到后半程才看见完整花纹。"],["ethos","/ˈiː.θɒs/","精神气质、内在品格与价值底色。","古希腊修辞三要素之一，强调言说者真诚可信的立身之本。"],["pathos","/ˈpeɪ.θɒs/","唤起深切怜悯、温柔共情与动容悲悯的艺术感染力。","不靠煽情嘶喊，而靠克制细节让读者眼眶微微发热的力量。"],["logos","/ˈləʊ.ɡɒs/","理性、逻辑秩序与清晰言辞背后的内在法则。","古希腊哲学中亦指贯穿万物的静默秩序。"],["wanderlust","/ˈwɒn.də.lʌst/","对远行、漫步与探索未知风景的温柔渴望。","无法立刻启程时，翻开一本游记便能安抚心底的 wanderlust。"],["epilogue","/ˈep.ɪ.lɒɡ/","尾声、后记；在主线落幕后轻轻收束余韵的一段文字。","像合上书页前的最后一次深呼吸，给人物与读者留出告别的时间。"],["soliloquy","/səˈlɪl.ə.kwi/","独白；无人打扰时向自己内心敞开的坦诚低语。","戏剧中角色直面真心的时刻，也像深夜写给自己的私人手账。"],["cadence","/ˈkeɪ.dəns/","语调的起伏节律、句子的轻重缓急与收束韵味。","好散文即便默读，也能在心里听见如呼吸般自然的 cadence。"],["物哀","wù āi","面对花落月移与世间无常时，油然而生的细腻感动与温柔怜惜。","并非消沉悲伤，而是因为懂得时光易逝，才更深切地热爱眼前片刻。"],["浮生","fú shēng","飘忽流转、如水上轻舟般短暂而轻盈的人生。","“偷得浮生半日闲”道出在忙碌隙缝里为自己留一盏茶的珍贵。"],["风雅","fēng yǎ","不流于俗套的清雅审美与从容生活情致。","原指《诗经》中的《国风》与《大雅》《小雅》，后泛指诗意格调。"],["淡泊","dàn bó","不急功近利、对外在名利保持舒缓距离的清净心境。","“非淡泊无以明志，非宁静无以致远”点出安静与清醒之间的联系。"],["意象","yì xiàng","融入作者情思的具体物象，如孤灯、秋雨、扁舟与远山。","诗文往往不直接言说悲喜，而是借一个安静的意象让读者自行会意。"],["知音","zhī yīn","无需多言便能听懂弦外之音的知己。","跨时空读到百年前作者写下的一句话而心头一颤，也是一种纸页间的知音。"]];

const TRIM_RE = /^[\s，。！？、；：“”‘’《》（）,.\!?;:"'()]+|[\s，。！？、；：“”‘’《》（）,.\!?;:"'()]+$/g;
function cleanSelection(raw: string): string {
 return raw.trim().replace(TRIM_RE, '');
}
function isAsciiWord(s: string): boolean {
 return /^[\x00-\x7F]+$/.test(s);
}
function lookupOfflineFootnote(selection: string): DictEntry | null {
 const cleaned = cleanSelection(selection);
 if (!cleaned) return null;
 const lower = cleaned.toLowerCase();
 // 1. Exact match first
 for (const [headword, reading, brief, literaryNote] of OFFLINE_DICT) {
  if (headword === cleaned || headword.toLowerCase() === lower) {
   return { headword, reading, brief, literaryNote };
  }
 }
 // 2. Selection contains a known headword (prefer the longest headword match by UTF-8 byte length)
 let best: DictEntry | null = null;
 let bestBytes = 0;
 const asciiTokens = lower.split(/[^a-z]+/).filter(Boolean);
 const enc = typeof TextEncoder !== 'undefined' ? new TextEncoder() : null;
 const byteLen = (s: string) => enc ? enc.encode(s).length : s.length * 3;
 for (const [headword, reading, brief, literaryNote] of OFFLINE_DICT) {
  const hit = isAsciiWord(headword)
   ? asciiTokens.some(word => word === headword || word.startsWith(headword))
   : cleaned.includes(headword);
  if (hit) {
   const len = byteLen(headword);
   if (!best || len > bestBytes) {
    best = { headword, reading, brief, literaryNote };
    bestBytes = len;
   }
  }
 }
 if (best) return best;
 // 3. Headword contains a >=2-char CJK or >=4-char English query
 if (Array.from(cleaned).length >= 2) {
  for (const [headword, reading, brief, literaryNote] of OFFLINE_DICT) {
   const match = isAsciiWord(headword)
    ? lower.length >= 4 && headword.toLowerCase().startsWith(lower)
    : headword.includes(cleaned);
   if (match) {
    return { headword, reading, brief, literaryNote };
   }
  }
 }
 return null;
}

const session = new URLSearchParams(location.search).get('session') || 'test';
let book:any, rendition:any, currentCfi='', currentEndCfi='', mode:Mode='scrolled', theme:Theme;
let displayedPage=0, displayedTotal=0;
let counter=0, lastCommand=0, selectedCfi='', selectedText='', disposed=false;
let activeDictEntry:DictEntry|null=null;
let draggingSelection=false;
let queue=Promise.resolve(); let relocating=false; let generation=0;
let tocEntries:{label:string;href:string}[]=[], currentHref='', locationsReady=false, searchGeneration=0;
let pendingSearch:{gen:number;id?:number}|null=null;
let bookHighlights:Highlight[]=[]; const appliedHighlights=new Map<string,string>();
let ttsActiveCfi:string|null=null;
let openWatchdog:ReturnType<typeof setTimeout>|undefined;
let readerFailed=false;
let pendingReflow=false;
let pendingModeRemount=false;
let pendingLocationSync=false;
let lastEdge:'top'|'bottom'|'none'='none';
let lastSentEdge:'top'|'bottom'|'none'='none';
let locationSeq=0;
let markerSyncRaf=0;

class TimeoutError extends Error {}

const reader=document.querySelector<HTMLElement>('#reader')!;
const marginMarkers=document.querySelector<HTMLElement>('#margin-markers')!;
const readingProgress=document.querySelector<HTMLProgressElement>('#reading-progress')!;
const status=document.querySelector<HTMLElement>('#status')!;
const liveFeedback=document.querySelector<HTMLElement>('#live-feedback');
const pill=document.querySelector<HTMLElement>('#selection-pill')!;
const hlPalette=document.querySelector<HTMLElement>('.hl-palette');
const echo=document.querySelector<HTMLButtonElement>('#echo')!;
const footnoteBtn=document.querySelector<HTMLButtonElement>('#footnote-btn')!;
const footnoteCard=document.querySelector<HTMLElement>('#footnote-card')!;
const fnHeadword=document.querySelector<HTMLElement>('#fn-headword')!;
const fnReading=document.querySelector<HTMLElement>('#fn-reading')!;
const fnBrief=document.querySelector<HTMLElement>('#fn-brief')!;
const fnNote=document.querySelector<HTMLElement>('#fn-note')!;
const fnClose=document.querySelector<HTMLButtonElement>('#fn-close')!;
const hlDots=Array.from(document.querySelectorAll<HTMLButtonElement>('.hl-dot'));
const zenBar=document.querySelector<HTMLElement>('#zen-bar')!;
const zenBottomBar=document.querySelector<HTMLElement>('#zen-bottom-bar')!;
const zenTitle=document.querySelector<HTMLElement>('#zen-title');
const zenChapter=document.querySelector<HTMLElement>('#zen-chapter');
const zenPct=document.querySelector<HTMLElement>('#zen-pct');
const zenBtns=Array.from(document.querySelectorAll<HTMLButtonElement>('[data-zen-action]'));
const supportsPopover='popover' in HTMLElement.prototype&&typeof (pill as {showPopover?:()=>void}).showPopover==='function';
const supportsFocusgroup='focusGroup' in HTMLElement.prototype;
let selectionTimer:ReturnType<typeof setTimeout>|undefined;

function send(event:BridgeEvent){
 const envelope:BridgeEventEnvelope={version:1,session,request_id:++counter,...event};
 if(window.ipc) window.ipc.postMessage(JSON.stringify(envelope));
 else (window.__events??=[]).push(envelope);
}
function isEnglish(){
 if(theme?.locale)return theme.locale.toLowerCase().startsWith('en');
 return (document.documentElement.lang||'').toLowerCase().startsWith('en');
}
function t(zh:string,enText:string){
 return isEnglish()?enText:zh;
}
function setStatus(message:string,isAlert=false){
 status.setAttribute('role',isAlert?'alert':'status');
 status.textContent=message;
}
function announceLive(message:string){
 if(!liveFeedback||!message)return;
 liveFeedback.textContent='';
 void liveFeedback.offsetWidth;
 liveFeedback.textContent=message;
}
function toolbarItems(toolbar:HTMLElement){
 return Array.from(toolbar.querySelectorAll<HTMLButtonElement>('button')).filter(btn=>!btn.hidden&&!btn.disabled);
}
function syncToolbarTabstops(toolbar:HTMLElement){
 if(supportsFocusgroup)return;
 const items=toolbarItems(toolbar);
 if(!items.length)return;
 const active=document.activeElement instanceof HTMLButtonElement&&items.includes(document.activeElement)?document.activeElement:items.find(item=>item.tabIndex===0)||items[0];
 for(const item of items)item.tabIndex=item===active?0:-1;
}
function showManualPopover(el:HTMLElement){
 if(supportsPopover){
  try{
   if(!el.matches(':popover-open'))el.showPopover();
  }catch{
   el.dataset.popoverOpen='yes';
  }
 }else{
  el.dataset.popoverOpen='yes';
 }
}
function hideManualPopover(el:HTMLElement){
 if(supportsPopover){
  try{
   if(el.matches(':popover-open'))el.hidePopover();
  }catch{}
 }
 delete el.dataset.popoverOpen;
}
function isManualPopoverOpen(el:HTMLElement){
 if(supportsPopover){
  try{if(el.matches(':popover-open'))return true;}catch{}
 }
 return el.dataset.popoverOpen==='yes';
}
function openSelectionPill(){
 showManualPopover(pill);
 syncToolbarTabstops(pill);
}
function closeSelectionPill(){
 hideManualPopover(pill);
}
function closeFootnoteCard(){
 hideManualPopover(footnoteCard);
}
function hideEcho(){
 if(selectionTimer!==undefined){clearTimeout(selectionTimer);selectionTimer=undefined;}
 closeFootnoteCard();
 closeSelectionPill();
 echo.hidden=true;
 selectedText='';
 selectedCfi='';
 activeDictEntry=null;
}
function isToolbarFocused(target:EventTarget|null){
 const node=target instanceof Node?target:null;
 return Boolean(node&&(zenBar.contains(node)||zenBottomBar.contains(node)||pill.contains(node)||footnoteCard.contains(node)||marginMarkers.contains(node)));
}
function hexChannels(hex?:string):[number,number,number]|null{
 const clean=hex?.replace('#','').trim();
 if(!clean||!/^[0-9a-f]{6}$/i.test(clean))return null;
 return [parseInt(clean.slice(0,2),16),parseInt(clean.slice(2,4),16),parseInt(clean.slice(4,6),16)];
}
function relativeLuminance(rgb:[number,number,number]){
 const lin=(v:number)=>{const s=v/255;return s<=0.04045?s/12.92:Math.pow((s+0.055)/1.055,2.4);};
 return 0.2126*lin(rgb[0])+0.7152*lin(rgb[1])+0.0722*lin(rgb[2]);
}
function contrastRatio(a:[number,number,number],b:[number,number,number]){
 const la=relativeLuminance(a),lb=relativeLuminance(b);
 return (Math.max(la,lb)+0.05)/(Math.min(la,lb)+0.05);
}
function mixRgb(a:[number,number,number],b:[number,number,number],weightB:number):string{
 const mix=(x:number,y:number)=>Math.round(x+(y-x)*weightB).toString(16).padStart(2,'0');
 return `#${mix(a[0],b[0])}${mix(a[1],b[1])}${mix(a[2],b[2])}`;
}
function scrollbarThumbColor(paperHex?:string,accentHex?:string,textHex?:string){
 const paper=hexChannels(paperHex);
 const accent=hexChannels(accentHex);
 const text=hexChannels(textHex);
 if(!paper||!accent||!text)return '#497aa8';
 for(const weight of [0,0.25,0.5,0.75,1]){
  const candidateHex=mixRgb(accent,text,weight);
  const candidateRgb=hexChannels(candidateHex);
  if(candidateRgb&&contrastRatio(candidateRgb,paper)>=3.2)return candidateHex;
 }
 return textHex||'#497aa8';
}
function isDarkTheme(){
 if(!theme)return false;
 if(theme.id==='night'||theme.id==='prism'||theme.id==='lantern')return true;
 const channels=hexChannels(theme.paper);
 return channels?relativeLuminance(channels)<0.179:false;
}
function resolveHighlightFill(color?:string){
 const map=isDarkTheme()?HIGHLIGHT_COLORS_DARK:HIGHLIGHT_COLORS_LIGHT;
 return (color&&map[color])||theme?.accent||map.amber;
}
function colorDisplayName(color?:string){
 const en=isEnglish();
 switch(color){
  case 'sage': return en?'Sage':'苔藓微绿';
  case 'rose': return en?'Rose':'干玫微红';
  case 'prism': return en?'Dusk':'暮蓝青石';
  default: return en?'Amber':'琥珀暖黄';
 }
}
function clearOpenWatchdog(){if(openWatchdog!==undefined){clearTimeout(openWatchdog);openWatchdog=undefined;}}
let failureContext='';
const failureLog:string[]=[];
function failure(reason?:unknown){
 failureLog.push(failureContext+'|'+(reason instanceof Error?reason.message:String(reason)));
 readerFailed=true;
 clearOpenWatchdog();
 const detail=reason instanceof Error?reason.message:typeof reason==='string'?reason:'';
 failureContext=`${failureContext}|${detail}|cfi=${currentCfi}|href=${currentHref}|mode=${mode}|searchGen=${searchGeneration}`;
 if(reason instanceof Error)console.error(`[GLOW_READER] ${reason.message}`);
 const message=t('这一页暂时没有打开。请返回书架后重试。','Could not open this page right now. Return to Library and try again.');
 setStatus(message,true);
 send({kind:'error',text:message});
}
function recoverNavigation(){
 if(readerFailed){readerFailed=false;setStatus('');send({kind:'opened'});}
}
function triggerPageTransition(){
 if(theme?.reduced_motion)return;
 reader.classList.add('page-settling');
 requestAnimationFrame(()=>requestAnimationFrame(()=>reader.classList.remove('page-settling')));
}
async function withTimeout<T>(task:Promise<T>,milliseconds:number,label:string):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  return await Promise.race([task,new Promise<T>((_,reject)=>{
   timer=setTimeout(()=>reject(new TimeoutError(t(`${label}加载超时`,`${label} timed out`))),milliseconds);
  })]);
 }finally{
  if(timer!==undefined)clearTimeout(timer);
 }
}
async function displayChapter(target?:string,displayTimeoutMs=15000){
 const active=rendition;
 const section=book.spine.get(target);
 if(!section)throw new Error(t('未找到对应章节','Chapter not found'));
 failureContext+=`|display=${String(target).slice(0,120)}`;
 try{
  await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,t('章节内容','Chapter content'));
 }catch(error){
  if(!(error instanceof TimeoutError))throw error;
  failureContext+='|load-retry';
  try{section.unload();}catch{}
  await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,t('章节内容','Chapter content'));
 }
 failureContext+='|loaded';
 let rejectDisplay:(reason:unknown)=>void=()=>{};
 const displayError=new Promise<never>((_,reject)=>{rejectDisplay=reject;});
 const onError=(reason:unknown)=>rejectDisplay(reason instanceof Error?reason:new Error(t('章节显示失败','Failed to display chapter')));
 active.on('displayError',onError);
 try{
  await withTimeout(Promise.race([active.display(target),displayError]),displayTimeoutMs,t('章节','Chapter'));
  failureContext+='|displayed';
 }finally{
  active.off('displayError',onError);
 }
}
function readNavigation(items:any[]):{label:string;href:string}[]{
 const entries:{label:string;href:string}[]=[];
 const walk=(nodes:any[])=>{
  for(const item of nodes){
   const label=typeof item?.label==='string'?item.label.trim().slice(0,300):'';
   if(label&&typeof item?.href==='string')entries.push({label,href:item.href});
   if(Array.isArray(item?.subitems))walk(item.subitems);
  }
 };
 walk(Array.isArray(items)?items:[]);
 return entries;
}
function chapterForHref(href:string){
 if(!href)return '';
 const clean=href.split('#')[0];
 const entry=tocEntries.find(item=>item.href.split('#')[0]===clean);
 return entry?.label||'';
}
function firstReadableHref(entries:{label:string;href:string}[],book:any){
 const chapter=entries.find(entry=>/^(第[\d一二三四五六七八九十百千零〇两]+[章节回卷篇部]|chapter\s+[\divxlcdm]+|part\s+[\divxlcdm]+|正文|prologue|epilogue)(?:\.?\s*|[:：、]\s*|$)/i.test(entry.label.trim()));
 if(chapter)return chapter.href;
 const content=entries.find(entry=>!/^(封面|版权|书名|扉页|目录|书籍信息|cover|copyright|title\s*page|contents|人物介绍|人物关系|地图)/i.test(entry.label.trim()));
 return content?.href||entries[0]?.href||book.spine?.get(0)?.href;
}
function resolveHighlightText(item:Highlight):string{
 if(item.text&&item.text.trim())return item.text.trim();
 try{
  const range=rendition?.getRange(item.cfi);
  const live=range?.toString()?.trim();
  if(live)return live;
 }catch{}
 return '';
}
function openEchoForHighlight(item:Highlight){
 const text=resolveHighlightText(item);
 if(!text||!item.cfi)return;
 hideEcho();
 send({kind:'echo',text,cfi:item.cfi});
}
function scheduleMarginMarkersSync(){
 if(markerSyncRaf||disposed)return;
 markerSyncRaf=requestAnimationFrame(()=>{
  markerSyncRaf=0;
  syncMarginMarkers();
 });
}
function syncMarginMarkers(){
 if(!marginMarkers)return;
 if(!rendition||!bookHighlights.length||isReaderHidden()){
  if(marginMarkers.childElementCount)marginMarkers.replaceChildren();
  return;
 }
 const containerRect=reader.getBoundingClientRect();
 const frag=document.createDocumentFragment();
 const placedTops:number[]=[];
 for(const item of bookHighlights){
  if(!item.cfi)continue;
  let range:Range|null=null;
  let frameRect:DOMRect|null=null;
  try{
   range=rendition.getRange(item.cfi);
   const doc=range?.startContainer?.ownerDocument;
   const frameEl=doc?.defaultView?.frameElement as HTMLElement|null;
   if(frameEl)frameRect=frameEl.getBoundingClientRect();
  }catch{}
  if(!range||!frameRect)continue;
  const r=range.getBoundingClientRect();
  if(r.width===0&&r.height===0)continue;
  const top=frameRect.top+r.top;
  const bottom=frameRect.top+r.bottom;
  if(bottom<containerRect.top||top>containerRect.bottom)continue;
  // Also ensure highlight is horizontally within viewport in paginated mode
  const left=frameRect.left+r.left;
  const right=frameRect.left+r.right;
  if(mode==='paginated'&&(right<containerRect.left||left>containerRect.right))continue;
  let btnTop=Math.max(containerRect.top+6,Math.min(containerRect.bottom-36,top+r.height/2-16));
  for(const prev of placedTops){
   if(Math.abs(btnTop-prev)<24)btnTop=Math.min(containerRect.bottom-36,prev+24);
  }
  placedTops.push(btnTop);
  const btn=document.createElement('button');
  btn.type='button';
  btn.className='margin-mark';
  btn.dataset.cfi=item.cfi;
  btn.dataset.color=item.color||'amber';
  const snippet=resolveHighlightText(item).slice(0,28);
  const label=isEnglish()
   ? `${colorDisplayName(item.color)} highlight mark: ${snippet || 'open echo slip'}`
   : `${colorDisplayName(item.color)}页边色标：${snippet || '打开页边回响'}`;
  btn.title=label;
  btn.setAttribute('aria-label',label);
  btn.style.top=`${Math.round(btnTop)}px`;
  btn.addEventListener('click',(ev)=>{
   ev.stopPropagation();
   openEchoForHighlight(item);
  });
  frag.appendChild(btn);
 }
 marginMarkers.replaceChildren(frag);
}
function addHighlight(item:Highlight){
 if(!rendition||!item?.cfi)return;
 const fill=resolveHighlightFill(item.color);
 const dark=isDarkTheme();
 const signature=`${fill}|${dark?'d':'l'}`;
 if(appliedHighlights.get(item.cfi)===signature){
  scheduleMarginMarkersSync();
  return;
 }
 if(appliedHighlights.has(item.cfi)){
  try{rendition.annotations.remove(item.cfi,'highlight');}catch{}
  appliedHighlights.delete(item.cfi);
 }
 try{
  rendition.annotations.highlight(
   item.cfi,
   {id:item.id,color:item.color||'amber'},
   ()=>{
    // Clicking an existing highlight opens Tier 2 echo margin slip unless dragging a new selection
    if(draggingSelection)return;
    for(const content of rendition.getContents()){
     const sel=content?.document?.getSelection?.();
     if(sel&&!sel.isCollapsed&&sel.toString().trim().length>0)return;
    }
    const latest=bookHighlights.find(h=>h.cfi===item.cfi)||item;
    openEchoForHighlight(latest);
   },
   'glow-highlight',
   {fill,'fill-opacity':dark?'0.30':'0.24','mix-blend-mode':dark?'screen':'multiply','cursor':'pointer'}
  );
  appliedHighlights.set(item.cfi,signature);
  scheduleMarginMarkersSync();
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
}
function removeHighlight(cfi:string){
 if(!cfi)return;
 try{rendition?.annotations.remove(cfi,'highlight');}catch{}
 appliedHighlights.delete(cfi);
 scheduleMarginMarkersSync();
}
function applyHighlights(items:Highlight[]){
 for(const item of items)addHighlight(item);
 scheduleMarginMarkersSync();
}
function progressFor(cfi:string){
 if(!locationsReady||!book?.locations)return undefined;
 try{
  const value=book.locations.percentageFromCfi(cfi);
  return Number.isFinite(value)?Math.max(0,Math.min(1,value)):undefined;
 }catch{return undefined;}
}
function updateProgressBar(progress?:number){
 if(progress===undefined)return;
 const pctNumber=Math.max(0,Math.min(100,progress*100));
 const pct=`${Math.round(pctNumber)}%`;
 document.documentElement.style.setProperty('--progress',`${pctNumber.toFixed(2)}%`);
 readingProgress.value=Number(pctNumber.toFixed(2));
 readingProgress.setAttribute('aria-valuetext',pct);
 if(zenPct)zenPct.textContent=pct;
}
function sendLocation(){
 if(!currentCfi)return;
 locationSeq++;
 const progress=progressFor(currentCfi);
 const chapter=chapterForHref(currentHref);
 updateProgressBar(progress);
 if(zenChapter)zenChapter.textContent=chapter;
 if(rendition){
  for(const content of rendition.getContents())syncFrameTitle(content);
 }
 scheduleMarginMarkersSync();
 send({kind:'location',cfi:currentCfi,chapter,...(progress===undefined?{}:{progress})});
}
function syncIframeCssVars(doc:Document){
 if(!theme)return;
 const dark=isDarkTheme();
 const thumb=scrollbarThumbColor(theme.paper,theme.accent,theme.text);
 const root=doc.documentElement;
 root.style.colorScheme=dark?'dark':'light';
 root.style.setProperty('--glow-paper',theme.paper);
 root.style.setProperty('--glow-ink',theme.text);
 root.style.setProperty('--glow-accent',theme.accent);
 root.style.setProperty('--glow-sb-thumb',thumb);
 root.style.setProperty('--glow-font',theme.font);
 root.style.setProperty('--glow-font-size',`${theme.font_size}px`);
 root.style.setProperty('--glow-line-height',`${theme.line_height}`);
 root.style.setProperty('--glow-width',`${theme.width}px`);
 root.dataset.reducedMotion=theme.reduced_motion?'yes':'no';
}
function styles(){
 const value:Record<string,Record<string,string>>={
  'html':{'background':'var(--glow-paper) !important','scrollbar-color':'var(--glow-sb-thumb) var(--glow-paper)','scrollbar-width':'thin'},
  'body':{'color':'var(--glow-ink) !important','background':'var(--glow-paper) !important','font-family':'var(--glow-font) !important','font-size':'var(--glow-font-size) !important','line-height':'var(--glow-line-height) !important','padding':'28px 36px !important','max-width':'var(--glow-width)','margin':'0 auto !important','overflow-wrap':'anywhere'},
  'body *:not(pre):not(code):not(blockquote)':{'color':'var(--glow-ink) !important','background-color':'transparent !important','font-family':'inherit !important'},
  'p':{'line-height':'var(--glow-line-height) !important','margin-bottom':'0.95em !important'},
  'h1':{'font-size':'1.35em !important','font-weight':'500','margin':'1.6em 0 !important'},
  'h2':{'font-size':'1.2em !important'},
  'img':{'max-width':'100% !important','height':'auto !important'},
  'a':{'color':'var(--glow-accent) !important'},
  'code, pre, kbd, samp':{'font-family':'Consolas, "Courier New", monospace !important','color':'var(--glow-ink) !important'},
  'blockquote':{'color':'var(--glow-ink) !important'},
  '::selection':{'background':'color-mix(in oklab, var(--glow-accent) 28%, transparent)'},
  'html[data-reduced-motion="yes"] *':{'animation':'none !important','transition':'none !important'},
 };
 return value;
}
function styleText(){
 const base=Object.entries(styles()).map(([selector,declarations])=>`${selector}{${Object.entries(declarations).map(([name,value])=>`${name}:${value}`).join(';')}}`).join('\n');
 const extra=[
  `@supports not (scrollbar-color:auto){html{scrollbar-width:auto}::-webkit-scrollbar{width:10px;height:10px;background:var(--glow-paper) !important}::-webkit-scrollbar-thumb{background:var(--glow-sb-thumb) !important;border-radius:999px;border:2px solid var(--glow-paper)}}`,
  `@media (prefers-contrast:more){html{scrollbar-width:auto;scrollbar-color:auto}}`,
  `@media (forced-colors:active){html,body{background:Canvas !important;color:CanvasText !important;scrollbar-width:auto;scrollbar-color:auto}body *:not(pre):not(code):not(blockquote){color:CanvasText !important;background-color:transparent !important}a{color:LinkText !important}}`,
 ].join('\n');
 return `${base}\n${extra}`;
}
function resetZenEdge(){
 lastEdge='none';
 document.documentElement.dataset.zenTop='no';
 document.documentElement.dataset.zenBottom='no';
}
function reportEdge(y:number){
 let edge:'top'|'bottom'|'none'=lastEdge;
 if(y<=44)edge='top';
 else if(y>=innerHeight-44)edge='bottom';
 else if(y>84&&y<innerHeight-84)edge='none';
 if(edge!==lastEdge){
  lastEdge=edge;
  document.documentElement.dataset.zenTop=edge==='top'?'yes':'no';
  document.documentElement.dataset.zenBottom=edge==='bottom'?'yes':'no';
 }
 if(edge!==lastSentEdge){
  lastSentEdge=edge;
  send({kind:'edge',text:edge});
 }
}
document.addEventListener('mousemove',e=>reportEdge(e.clientY),{passive:true});
document.addEventListener('mouseleave',()=>{
 resetZenEdge();
});
function syncFrameTitle(content:any){
 const frameEl=content?.window?.frameElement as HTMLElement|null;
 if(!frameEl)return;
 const en=isEnglish();
 const sectionHref=String(content?.section?.href||'');
 const chapter=chapterForHref(sectionHref)||chapterForHref(currentHref);
 const bookTitle=theme?.book_title?.trim();
 let title:string;
 if(bookTitle&&chapter)title=`${bookTitle} · ${chapter}`;
 else if(bookTitle)title=en?`${bookTitle} · Reader`:`《${bookTitle}》阅读正文`;
 else if(chapter)title=chapter;
 else title=en?'Book content':'电子书正文';
 frameEl.setAttribute('title',title);
}
function updateFootnoteButtonState(){
 const en=isEnglish();
 const hit=activeDictEntry;
 footnoteBtn.setAttribute('aria-disabled',hit?'false':'true');
 if(hit){
  const label=en?`Footnote: ${hit.headword}`:`查看纸边注脚：${hit.headword}`;
  footnoteBtn.title=label;
  footnoteBtn.setAttribute('aria-label',label);
 }else{
  const label=en?'Not in offline 112-entry glossary':'离线词典未收录（可在页边回响中查看）';
  footnoteBtn.title=label;
  footnoteBtn.setAttribute('aria-label',label);
 }
}
function syncSelectionFromDoc(doc:Document,content:any){
 if(draggingSelection)return;
 const selection=doc.getSelection();
 if(!selection?.rangeCount||selection.isCollapsed){hideEcho();return;}
 const range=selection.getRangeAt(0);
 const text=selection.toString().trim();
 if(!text||text.length>4000){hideEcho();return;}
 const bounds=range.getBoundingClientRect();
 const frameEl=content?.window?.frameElement as HTMLElement|null;
 if(!frameEl||(bounds.width===0&&bounds.height===0)){hideEcho();return;}
 const frame=frameEl.getBoundingClientRect();
 selectedText=text;
 selectedCfi=content.cfiFromRange(range);
 activeDictEntry=lookupOfflineFootnote(selectedText);
 updateFootnoteButtonState();
 closeFootnoteCard();
 echo.hidden=false;
 openSelectionPill();
 const pillW=pill.offsetWidth||280;
 const pillH=pill.offsetHeight||44;
 const centerX=frame.left+bounds.left+bounds.width/2-pillW/2;
 // Prefer above the selected sentence; flip below only when space above is insufficient (DESIGN §4.1)
 const aboveY=frame.top+bounds.top-pillH-10;
 const belowY=frame.top+bounds.bottom+10;
 const top=aboveY>=10?aboveY:(belowY+pillH<=innerHeight-10?belowY:Math.max(10,aboveY));
 pill.style.left=`${Math.max(10,Math.min(innerWidth-pillW-10,centerX))}px`;
 pill.style.top=`${Math.max(10,Math.min(innerHeight-pillH-10,top))}px`;
 send({kind:'selection',text:selectedText,cfi:selectedCfi});
}
function openOfflineFootnoteCard(){
 if(!activeDictEntry)return;
 fnHeadword.textContent=activeDictEntry.headword;
 fnReading.textContent=activeDictEntry.reading;
 fnBrief.textContent=activeDictEntry.brief;
 fnNote.textContent=activeDictEntry.literaryNote;
 showManualPopover(footnoteCard);
 const pillRect=pill.getBoundingClientRect();
 const cardW=footnoteCard.offsetWidth||290;
 const cardH=footnoteCard.offsetHeight||140;
 const left=Math.max(12,Math.min(innerWidth-cardW-12,pillRect.left+pillRect.width/2-cardW/2));
 const belowY=pillRect.bottom+8;
 const aboveY=pillRect.top-cardH-8;
 const top=belowY+cardH<=innerHeight-12?belowY:(aboveY>=12?aboveY:Math.max(12,innerHeight-cardH-12));
 footnoteCard.style.left=`${left}px`;
 footnoteCard.style.top=`${top}px`;
}
function applyLocale(){
 const en=isEnglish();
 document.documentElement.lang=en?'en-US':'zh-CN';
 document.title=en?'Glow · Reader':'微光 · 阅读';
 readingProgress.setAttribute('aria-label',en?'Reading progress':'阅读进度');
 reader.setAttribute('aria-label',en?'Book content':'电子书正文');
 marginMarkers.setAttribute('aria-label',en?'Highlight margin marks':'页边色标');
 zenBar.setAttribute('aria-label',en?'Focus mode toolbar':'专注模式工具栏');
 zenBottomBar.setAttribute('aria-label',en?'Focus navigation bar':'专注翻页栏');
 pill.setAttribute('aria-label',en?'Selection ink toolbar':'选区微墨条');
 hlPalette?.setAttribute('aria-label',en?'Highlight ink colors':'选择划线墨色');
 footnoteCard.setAttribute('aria-label',en?'Offline paper-margin footnote':'离线纸边注脚');
 fnClose.setAttribute('aria-label',en?'Close footnote':'收起注脚');
 fnClose.title=en?'Close footnote':'收起注脚';
 const dotLabels:Record<string,[string,string]>={
  amber:['琥珀暖黄划线','Amber highlight'],
  sage:['苔藓微绿划线','Sage highlight'],
  rose:['干玫微红划线','Rose highlight'],
  prism:['暮蓝青石划线','Dusk highlight'],
 };
 for(const dot of hlDots){
  const pair=dotLabels[dot.dataset.color||''];
  if(pair){
   const label=en?pair[1]:pair[0];
   dot.title=label;
   dot.setAttribute('aria-label',label);
  }
 }
 const setLabel=(btn:HTMLButtonElement,zh:string,enText:string,zhAria:string,enAria:string)=>{
  const span=btn.querySelector('span');
  if(span)span.textContent=en?enText:zh;
  btn.setAttribute('aria-label',en?enAria:zhAria);
 };
 setLabel(footnoteBtn,'注脚','Footnote','离线纸边注脚','Offline footnote');
 setLabel(echo,'回响','Echo','打开页边回响纸条','Open margin echo slip');
 updateFootnoteButtonState();
 const zenLabels:Record<ZenAction,[string,string]>={
  toc:['目录','TOC'],
  search:['搜索','Search'],
  typography:['排版','Type'],
  exit_focus:['退出专注','Exit Zen'],
  prev:['上一页','Prev'],
  next:['下一页','Next'],
 };
 for(const btn of zenBtns){
  const key=parseZenAction(btn.dataset.zenAction);
  if(key){
   const pair=zenLabels[key];
   btn.textContent=en?pair[1]:pair[0];
  }
 }
 if(readerFailed){
  setStatus(t('这一页暂时没有打开。请返回书架后重试。','Could not open this page right now. Return to Library and try again.'),true);
 }
 if(rendition){
  for(const content of rendition.getContents())syncFrameTitle(content);
 }
 scheduleMarginMarkersSync();
}
async function applyTheme(inPlaceOnly=false){
 if(!theme)return;
 applyLocale();
 const dark=isDarkTheme();
 document.documentElement.style.colorScheme=dark?'dark':'light';
 document.documentElement.dataset.theme=theme.id||'forest';
 document.documentElement.dataset.dark=dark?'yes':'no';
 document.documentElement.dataset.reducedMotion=theme.reduced_motion?'yes':'no';
 document.documentElement.dataset.warmFilter=theme.warm_filter?'yes':'no';
 const focus=Boolean(theme.focus_mode);
 document.documentElement.dataset.focus=focus?'yes':'no';
 zenBar.hidden=!focus;
 zenBar.inert=!focus;
 zenBottomBar.hidden=!focus;
 zenBottomBar.inert=!focus;
 if(focus){
  syncToolbarTabstops(zenBar);
  syncToolbarTabstops(zenBottomBar);
 }else{
  resetZenEdge();
  lastSentEdge='none';
  if(document.activeElement instanceof HTMLElement&&(zenBar.contains(document.activeElement)||zenBottomBar.contains(document.activeElement))){
   document.activeElement.blur();
  }
 }
 if(zenTitle&&theme.book_title)zenTitle.textContent=theme.book_title;
 const thumb=scrollbarThumbColor(theme.paper,theme.accent,theme.text);
 document.documentElement.style.setProperty('--paper',theme.paper);
 document.documentElement.style.setProperty('--ink',theme.text);
 document.documentElement.style.setProperty('--accent',theme.accent);
 document.documentElement.style.setProperty('--sb-thumb',thumb);
 document.documentElement.style.setProperty('--font',theme.font);
 document.documentElement.style.setProperty('--size',`${theme.font_size}px`);
 document.documentElement.style.setProperty('--leading',`${theme.line_height}`);
 document.documentElement.style.setProperty('--width',`${theme.width}px`);
 if(rendition&&!isReaderHidden()&&!pendingReflow&&!pendingModeRemount){
  for(const content of rendition.getContents()){
   if(inPlaceOnly&&content?.document?.documentElement?.dataset?.glowStyled==='yes'){
    syncIframeCssVars(content.document);
    syncFrameTitle(content);
    await syncIframeFont(content.document);
   }else{
    await prepareContent(content);
   }
  }
  applyHighlights(bookHighlights);
 }
}
async function syncIframeFont(doc:Document){
 if(theme?.font_url){
  let style=doc.querySelector<HTMLStyleElement>('#glow-font');
  if(!style){style=doc.createElement('style');style.id='glow-font';doc.head.append(style);}
  const rule=`@font-face{font-family:"${theme.font}";src:url("${theme.font_url}")}`;
  if(style.textContent!==rule){
   style.textContent=rule;
   if(doc.fonts){
    try{await withTimeout(doc.fonts.load(`${theme.font_size}px "${theme.font}"`),2500,t('字体','Font'));}catch{}
   }
  }
 }else{
  doc.querySelector('#glow-font')?.remove();
 }
}
async function prepareContent(content:any){
 const doc:Document=content.document;
 syncIframeCssVars(doc);
 syncFrameTitle(content);
 // Inject CSS-variable stylesheet once per iframe document; subsequent theme/typography updates mutate CSS vars in-place.
 if(doc.documentElement.dataset.glowStyled!=='yes'){
  content.addStylesheetCss(styleText(),'glow-theme');
  doc.documentElement.dataset.glowStyled='yes';
 }
 await syncIframeFont(doc);
 if(doc.fonts&&!doc.documentElement.dataset.glowFontsReady){
  doc.documentElement.dataset.glowFontsReady='yes';
  try{await withTimeout(doc.fonts.ready,2500,t('字体','Font'));}catch{}
 }
 if(doc.documentElement.dataset.glowBound)return;
 doc.documentElement.dataset.glowBound='yes';
 doc.addEventListener('keydown',onKey);
 doc.addEventListener('click',(event)=>{
  const a=(event.target as Element)?.closest('a');
  if(a){const href=a.getAttribute('href')||'';if(/^[a-z]+:|^\/\//i.test(href)){event.preventDefault();event.stopImmediatePropagation();}}
 },true);
 doc.addEventListener('mousemove',(event)=>{
  const frame=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
  if(frame)reportEdge(frame.top+event.clientY);
 },{passive:true});
 const scheduleSelection=(delay:number)=>{
  if(selectionTimer!==undefined)clearTimeout(selectionTimer);
  selectionTimer=setTimeout(()=>{
   selectionTimer=undefined;
   syncSelectionFromDoc(doc,content);
  },delay);
 };
 doc.addEventListener('mousedown',()=>{
  draggingSelection=true;
  if(selectionTimer!==undefined){clearTimeout(selectionTimer);selectionTimer=undefined;}
  hideEcho();
 });
 doc.addEventListener('scroll',()=>{
  hideEcho();
  scheduleMarginMarkersSync();
 },{passive:true});
 doc.addEventListener('mouseup',()=>{
  draggingSelection=false;
  scheduleSelection(16);
 });
 doc.addEventListener('keyup',(event)=>{
  if(event.shiftKey||event.key==='Shift'||['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End'].includes(event.key)||!doc.getSelection()?.isCollapsed){
   draggingSelection=false;
   scheduleSelection(60);
  }
 });
 doc.addEventListener('selectionchange',()=>{
  if(!draggingSelection)scheduleSelection(90);
 });
}
function onKey(e:KeyboardEvent){
 if(e.key==='Escape'){
  if(isManualPopoverOpen(footnoteCard)){
   e.preventDefault();
   closeFootnoteCard();
   footnoteBtn.focus();
   return;
  }
  hideEcho();
  send({kind:'escape'});
  return;
 }
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();hideEcho();send({kind:'palette'});return;}
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='f'){e.preventDefault();hideEcho();send({kind:'zen_action',action:'search'});return;}
 if(theme?.focus_mode&&(e.key==='F6'||(e.altKey&&e.key.toLowerCase()==='z'))){
  e.preventDefault();
  zenBar.querySelector<HTMLButtonElement>('.zen-btn')?.focus();
  return;
 }
 if((e.ctrlKey||e.metaKey)&&e.key==='Enter'&&selectedText){e.preventDefault();requestEcho();return;}
 if(isToolbarFocused(e.target)||isToolbarFocused(document.activeElement))return;
 if(mode==='paginated'&&!e.shiftKey&&!e.altKey&&!e.ctrlKey&&!e.metaKey&&['ArrowLeft','ArrowRight','PageUp','PageDown'].includes(e.key)){
  e.preventDefault();
  cancelPendingSearch();
  queue=queue.then(async()=>{
   triggerPageTransition();
   await (e.key==='ArrowLeft'||e.key==='PageUp'?rendition.prev():rendition.next());
   await captureLocation();
  }).catch(failure);
 }
}
function clearIframeSelections(){
 if(!rendition)return;
 for(const content of rendition.getContents()){
  try{content.document?.getSelection()?.removeAllRanges();}catch{}
 }
}
function requestEcho(){if(selectedText&&selectedCfi){send({kind:'echo',text:selectedText,cfi:selectedCfi});hideEcho();}}
function requestHighlight(color:string|null,openNote:boolean){
 if(!selectedText||!selectedCfi)return;
 const existingIdx=bookHighlights.findIndex(h=>h.cfi===selectedCfi);
 const resolvedColor=color||(existingIdx>=0&&bookHighlights[existingIdx].color)||'amber';
 const item:Highlight={id:`local-${Date.now()}`,cfi:selectedCfi,text:selectedText,color:resolvedColor};
 if(existingIdx>=0)bookHighlights[existingIdx]={...bookHighlights[existingIdx],color:resolvedColor,text:selectedText};
 else bookHighlights.push(item);
 addHighlight(item);
 send({kind:'highlight',text:selectedText,cfi:selectedCfi,color:resolvedColor,open_note:openNote});
 if(!openNote)announceLive(t('已留下划线','Highlight saved'));
 clearIframeSelections();
 hideEcho();
}

function initToolbarRoving(toolbar:HTMLElement){
 if(supportsFocusgroup)return;
 syncToolbarTabstops(toolbar);
 toolbar.addEventListener('focusin',(event)=>{
  const btn=(event.target as Element|null)?.closest('button');
  if(!btn||!toolbar.contains(btn))return;
  const items=toolbarItems(toolbar);
  for(const item of items)item.tabIndex=item===btn?0:-1;
 });
 toolbar.addEventListener('keydown',(event)=>{
  const items=toolbarItems(toolbar);
  if(!items.length)return;
  const active=document.activeElement instanceof HTMLButtonElement?items.indexOf(document.activeElement):-1;
  let nextIdx=-1;
  if(event.key==='ArrowRight'||event.key==='ArrowDown'){
   nextIdx=active<0?0:(active+1)%items.length;
  }else if(event.key==='ArrowLeft'||event.key==='ArrowUp'){
   nextIdx=active<0?items.length-1:(active-1+items.length)%items.length;
  }else if(event.key==='Home'){
   nextIdx=0;
  }else if(event.key==='End'){
   nextIdx=items.length-1;
  }else{
   return;
  }
  event.preventDefault();
  event.stopPropagation();
  const target=items[nextIdx];
  for(const item of items)item.tabIndex=item===target?0:-1;
  target.focus();
 });
}
initToolbarRoving(pill);
initToolbarRoving(zenBar);
initToolbarRoving(zenBottomBar);

pill.addEventListener('mousedown',e=>e.preventDefault());
footnoteCard.addEventListener('mousedown',e=>e.preventDefault());
echo.addEventListener('click',requestEcho);
footnoteBtn.addEventListener('click',()=>{
 if(footnoteBtn.getAttribute('aria-disabled')==='true'||!activeDictEntry)return;
 if(isManualPopoverOpen(footnoteCard))closeFootnoteCard();
 else openOfflineFootnoteCard();
});
fnClose.addEventListener('click',()=>{
 closeFootnoteCard();
 footnoteBtn.focus();
});
for(const dot of hlDots){
 dot.addEventListener('click',()=>requestHighlight(dot.dataset.color||'amber',false));
}
for(const btn of zenBtns){
 btn.addEventListener('click',()=>{
  if(!theme?.focus_mode)return;
  const action=parseZenAction(btn.dataset.zenAction);
  if(action)send({kind:'zen_action',action});
 });
}
document.addEventListener('keydown',onKey);
document.addEventListener('mouseup',()=>{draggingSelection=false;});

function recordLocationMeta(location:any){
 if(!location?.start?.cfi)return false;
 currentCfi=location.start.cfi;
 currentEndCfi=location.end?.cfi||currentCfi;
 currentHref=location.start.href||currentHref;
 displayedPage=Number(location.start?.displayed?.page||0);
 displayedTotal=Number(location.start?.displayed?.total||0);
 return true;
}
function mountRendition(){
 if(!book)return;
 appliedHighlights.clear();
 marginMarkers.replaceChildren();
 clearTimeout(resizeTimer);
 lastObservedW=reader.clientWidth;
 lastObservedH=reader.clientHeight;
 rendition=book.renderTo(reader,{width:'100%',height:'100%',flow:mode==='paginated'?'paginated':'scrolled-doc',manager:mode==='paginated'?'default':'continuous',spread:'none',allowScriptedContent:false});
 rendition.hooks.content.register(prepareContent);
 rendition.on('relocated',(location:any)=>{if(relocating||pendingReflow||pendingModeRemount||isReaderHidden())return;if(recordLocationMeta(location))sendLocation();});
 rendition.on('rendered',()=>{
  const container=rendition?.manager?.container as HTMLElement|undefined;
  if(container&&!container.dataset.glowScrollBound){
   container.dataset.glowScrollBound='yes';
   container.addEventListener('scroll',()=>{
    hideEcho();
    scheduleMarginMarkersSync();
   },{passive:true});
  }
  scheduleMarginMarkersSync();
 });
 applyHighlights(bookHighlights);
}
async function open(cmd:Extract<Command,{kind:'open'}>){
 readerFailed=false;pendingReflow=false;pendingModeRemount=false;pendingLocationSync=false;
 const own=++generation;clearOpenWatchdog();
 theme=cmd.theme!;mode=cmd.mode||'scrolled';
 applyLocale();
 openWatchdog=setTimeout(()=>failure(new Error(t('打开书籍超时','Book open timed out'))),75000);
 setStatus(t('正在铺开这一页…','Opening page...'));hideEcho();
 updateProgressBar(0);
 rendition?.destroy();book?.destroy();reader.replaceChildren();marginMarkers.replaceChildren();currentCfi='';currentEndCfi='';currentHref='';displayedPage=0;displayedTotal=0;selectedText='';selectedCfi='';locationsReady=false;appliedHighlights.clear();
 const response=await withTimeout(fetch(cmd.url!),15000,t('书籍文件','Book file'));if(!response.ok)throw new Error('book load');
 const data=await withTimeout(response.arrayBuffer(),30000,t('书籍内容','Book content'));if(disposed||own!==generation)return;
 book=ePub(data as any,{replacements:'blobUrl'});
 await withTimeout(Promise.resolve(book.ready),20000,t('书籍结构','Book structure'));if(disposed||own!==generation)return;
 let entries:{label:string;href:string}[]=[];
 try{
  const navigation=await withTimeout(Promise.resolve(book.loaded.navigation),8000,t('目录','Table of contents'));
  entries=readNavigation(navigation.toc).slice(0,2000);
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
 if(disposed||own!==generation)return;
 tocEntries=entries;bookHighlights=cmd.highlights??[];
 send({kind:'toc',entries});
 mountRendition();await applyTheme();
 setStatus(entries.length?t('目录已整理，正在找到你上次停留的页面…','Locating your last reading position...'):t('正在找到可阅读的正文…','Finding readable content...'));
 const firstHref=firstReadableHref(entries,book);
 const requested=cmd.cfi||firstHref;
 let displayed=false;
 if(requested){
  try{await displayChapter(requested);displayed=true;}catch(error){
   if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
  }
 }
 if(!displayed){
  rendition?.destroy();rendition=undefined;
  if(disposed||own!==generation)return;
  mountRendition();await applyTheme();
  setStatus(t('正在换一条路线进入正文…','Trying another chapter...'));
  const fallback=entries.find(entry=>entry.href!==requested)?.href||firstHref;
  if(!fallback)throw new Error(t('没有可显示的章节','No readable chapter found'));
  await displayChapter(fallback);
 }
 await applyTheme();
 try{await withTimeout(captureLocation(),5000,t('阅读位置','Reading position'));}catch{}
 if(disposed||own!==generation)return;
 setStatus('');clearOpenWatchdog();send({kind:'opened'});
 void generateLocations(own);
}
async function captureLocation(){
 if(!rendition||relocating||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
 if(!rendition||relocating||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 const raw=await rendition.manager.currentLocation();
 const location=rendition.located(raw);
 if(recordLocationMeta(location)){
  pendingLocationSync=false;
  sendLocation();
 }
}
async function generateLocations(own:number){
 try{
  await withTimeout(Promise.resolve(book.locations.generate(1600)),60000,t('阅读进度','Reading locations'));
  if(disposed||own!==generation)return;
  locationsReady=true;
  if(relocating||pendingReflow||pendingModeRemount||isReaderHidden()){
   pendingLocationSync=true;
   return;
  }
  await captureLocation();
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
}
function textNodes(doc:Document){
 const nodes:{node:Text;start:number;end:number}[]=[];
 const walker=doc.createTreeWalker(doc.body,NodeFilter.SHOW_TEXT);
 let text='';
 while(walker.nextNode()){
  const node=walker.currentNode as Text;
  const value=node.nodeValue||'';
  if(!value)continue;
  nodes.push({node,start:text.length,end:text.length+value.length});
  text+=value;
 }
 return {nodes,text};
}
function rangeAtOffsets(doc:Document,nodes:{node:Text;start:number;end:number}[],start:number,end:number){
 const startNode=nodes.find(item=>start>=item.start&&start<=item.end)||nodes.at(-1);
 const endNode=nodes.find(item=>end>=item.start&&end<=item.end)||nodes.at(-1);
 if(!startNode||!endNode)return;
 const range=doc.createRange();
 range.setStart(startNode.node,Math.max(0,Math.min(start-startNode.start,startNode.end-startNode.start)));
 range.setEnd(endNode.node,Math.max(0,Math.min(end-endNode.start,endNode.end-endNode.start)));
 return range;
}
function cancelPendingSearch(){
 searchGeneration++;
 const prev=pendingSearch;
 pendingSearch=null;
 if(prev){
  send({kind:'search',results:[],cancelled:true,...(prev.id===undefined?{}:{search_id:prev.id})});
 }
}
async function searchBook(query:string,own:number,searchId?:number){
 const value=query.trim().slice(0,100);
 if(!book||!value||disposed||own!==searchGeneration){
  if(pendingSearch?.gen===own){
   pendingSearch=null;
   if(!disposed&&value&&!book){
    send({kind:'search',results:[],cancelled:true,...(searchId===undefined?{}:{search_id:searchId})});
   }
  }
  return;
 }
 const needle=value.toLocaleLowerCase();
 const results:{cfi:string;excerpt:string;chapter:string}[]=[];
 const currentIndex=currentCfi?book.spine.get(currentCfi)?.index:-1;
 for(const section of book.spine.spineItems||[]){
  if(disposed||own!==searchGeneration)return;
  try{await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,t('章节内容','Chapter content'));}catch{continue;}
  if(disposed||own!==searchGeneration)return;
  try{
   const {nodes,text}=textNodes(section.document);
   if(!nodes.length||!text)continue;
   const haystack=text.toLocaleLowerCase();
   let from=0,position=0;
   while((position=haystack.indexOf(needle,from))!==-1){
    const end=position+needle.length;
    const range=rangeAtOffsets(section.document,nodes,position,end);
    if(range){
     const cfi=section.cfiFromRange(range);
     if(cfi&&!results.some(item=>item.cfi===cfi)){
      const excerpt=text.slice(Math.max(0,position-55),Math.min(text.length,end+75)).replace(/\s+/g,' ').trim();
      results.push({cfi,excerpt,chapter:chapterForHref(section.href)});
     }
    }
    if(results.length>=80)break;
    from=Math.max(end,position+1);
   }
  }catch(error){
   if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
  }
  if(disposed||own!==searchGeneration)return;
  if(section.index!==currentIndex){
   try{section.unload();}catch{}
  }
  if(results.length>=80)break;
 }
 if(disposed||own!==searchGeneration)return;
 if(pendingSearch?.gen===own)pendingSearch=null;
 send({kind:'search',text:value,results,cancelled:false,...(searchId===undefined?{}:{search_id:searchId})});
}
function isReaderHidden(){
 return document.hidden||reader.clientWidth<=0||reader.clientHeight<=0;
}
type ScrollAnchor={sectionIdx:number;el:Element;relTop:number};
function captureScrolledAnchor(savedCfi:string):ScrollAnchor|null{
 if(!rendition||mode!=='scrolled')return null;
 const container=rendition.manager?.container as HTMLElement|undefined;
 if(!container)return null;
 const containerRect=container.getBoundingClientRect();
 // Prefer the exact CFI range element first
 if(savedCfi){
  try{
   const range=rendition.getRange(savedCfi);
   const node=range?.startContainer;
   const el=node?(node.nodeType===Node.ELEMENT_NODE?(node as Element):node.parentElement):null;
   const doc=el?.ownerDocument;
   const frameRect=(doc?.defaultView?.frameElement as HTMLElement|null)?.getBoundingClientRect();
   if(el&&frameRect){
    const sectionIdx=book?.spine?.get(savedCfi)?.index??-1;
    const relTop=(frameRect.top+el.getBoundingClientRect().top)-containerRect.top;
    return {sectionIdx,el,relTop};
   }
  }catch{}
 }
 // Fallback: first visible paragraph in viewport
 for(const content of rendition.getContents()){
  const frameRect=(content.window?.frameElement as HTMLElement|null)?.getBoundingClientRect();
  if(!frameRect)continue;
  for(const el of content.document.querySelectorAll('p,h1,h2,h3,blockquote,li')){
   const r=el.getBoundingClientRect();
   const relTop=(frameRect.top+r.top)-containerRect.top;
   const relBottom=(frameRect.top+r.bottom)-containerRect.top;
   if(relBottom>0&&relTop<containerRect.height){
    return {sectionIdx:content.sectionIndex,el,relTop};
   }
  }
 }
 return null;
}
function restoreScrolledAnchor(anchor:ScrollAnchor){
 const container=rendition?.manager?.container as HTMLElement|undefined;
 if(!container||!anchor.el.isConnected)return false;
 const doc=anchor.el.ownerDocument;
 const frameRect=(doc?.defaultView?.frameElement as HTMLElement|null)?.getBoundingClientRect();
 if(!frameRect)return false;
 const containerRect=container.getBoundingClientRect();
 const currentRelTop=(frameRect.top+anchor.el.getBoundingClientRect().top)-containerRect.top;
 const delta=currentRelTop-anchor.relTop;
 if(Math.abs(delta)>0.5){
  container.scrollTop=Math.max(0,container.scrollTop+delta);
 }
 return true;
}
async function reanchorScrolled(saved:string){
 if(!saved||!rendition||mode!=='scrolled')return;
 await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
 await applyTheme(true);
 try{
  const targetIdx=book.spine.get(saved)?.index;
  const anchorId=[...saved.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]).find(id=>/^p\d+$/.test(id))||'';
  const container=rendition.manager?.container as HTMLElement|undefined;
  if(!container)return;
  const containerRect=container.getBoundingClientRect();
  for(const content of rendition.getContents()){
   if(typeof targetIdx==='number'&&content.sectionIndex!==targetIdx)continue;
   const frameRect=(content.window?.frameElement as HTMLElement|null)?.getBoundingClientRect();
   if(!frameRect)continue;
   const el=(anchorId&&content.document.getElementById(anchorId))||content.document.body?.firstElementChild||content.document.body;
   if(!el)continue;
   const elRect=el.getBoundingClientRect();
   const targetTop=container.scrollTop+(frameRect.top-containerRect.top)+elRect.top;
   container.scrollTop=Math.max(0,targetTop);
   break;
  }
 }catch{}
}
async function reflow(cmd:Extract<Command,{kind:'configure'|'restore'}>){
 if(!rendition||!book)return;
 const prevTheme=theme;
 const prevMode=mode;
 const nextTheme=('theme' in cmd&&cmd.theme)||theme;
 const nextMode=('mode' in cmd&&cmd.mode)||mode;
 const modeChanged=nextMode!==prevMode;
 const layoutChanged=!!prevTheme&&!!nextTheme&&(
  nextTheme.font!==prevTheme.font
  ||nextTheme.font_size!==prevTheme.font_size
  ||nextTheme.line_height!==prevTheme.line_height
  ||nextTheme.width!==prevTheme.width
  ||nextTheme.font_url!==prevTheme.font_url
 );
 const hidden=isReaderHidden();
 const needsRemount=modeChanged||pendingModeRemount;
 const needsLayout=!hidden&&(cmd.kind==='restore'||needsRemount||layoutChanged);
 if('theme' in cmd&&cmd.theme)theme=cmd.theme;
 if(hidden){
  if(modeChanged){mode=nextMode;pendingModeRemount=true;}
  pendingReflow=true;
  await applyTheme(true);
  return;
 }
 if(!needsLayout){
  await applyTheme(true);
  return;
 }
 pendingReflow=false;
 const saved=currentCfi;
 relocating=true;
 hideEcho();
 try{
  if(needsRemount){
   mode=nextMode;
   pendingModeRemount=false;
   failureContext+=`|remount=${mode}`;
   rendition.destroy();
   rendition=undefined;
   reader.replaceChildren();
   marginMarkers.replaceChildren();
   await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
   if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
   mountRendition();
   await applyTheme();
   if(saved){
    try{
     await displayChapter(saved,5000);
    }catch(error){
     if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
     if(!(error instanceof TimeoutError))throw error;
     failureContext+='|remount-retry';
     rendition?.destroy();
     rendition=undefined;
     reader.replaceChildren();
     marginMarkers.replaceChildren();
     await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
     if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
     mountRendition();
     await applyTheme();
     await displayChapter(saved,10000);
    }
    await reanchorScrolled(saved);
   }
   applyHighlights(bookHighlights);
  }else if(cmd.kind==='configure'&&layoutChanged&&mode==='scrolled'){
   // Zero-flash smooth typography reflow in scrolled mode: update CSS vars in-place + re-pin anchor without destroying iframes
   const scrollAnchor=captureScrolledAnchor(saved);
   await applyTheme(true);
   await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
   if(!scrollAnchor||!restoreScrolledAnchor(scrollAnchor)){
    await reanchorScrolled(saved);
   }
   scheduleMarginMarkersSync();
  }else{
   await applyTheme(true);
   const prevLoc=rendition.location;
   if(saved)rendition.location=undefined;
   try{
    rendition.resize(reader.clientWidth,reader.clientHeight);
   }finally{
    if(saved&&!rendition.location)rendition.location=prevLoc;
   }
   if(saved){
    try{
     await displayChapter(saved,5000);
     await reanchorScrolled(saved);
    }catch(error){
     if(isReaderHidden()){pendingReflow=true;return;}
     if(!(error instanceof TimeoutError))throw error;
     failureContext+='|remount-retry';
     rendition.destroy();
     rendition=undefined;
     reader.replaceChildren();
     marginMarkers.replaceChildren();
     await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
     if(isReaderHidden()){pendingReflow=true;return;}
     mountRendition();
     await applyTheme();
     await displayChapter(saved,10000);
     await reanchorScrolled(saved);
     applyHighlights(bookHighlights);
    }
   }
  }
 }catch(error){
  if(isReaderHidden()){pendingReflow=true;return;}
  throw error;
 }finally{relocating=false;}
 await captureLocation();
 recoverNavigation();
}
function clearTtsHighlight(){
 if(ttsActiveCfi&&rendition){
  try{rendition.annotations.remove(ttsActiveCfi,'highlight');}catch{}
 }
 ttsActiveCfi=null;
}
function findSentenceInDocument(doc:Document, needleRaw:string){
 const clean=needleRaw.replace(/\s+/g,' ').trim();
 if(!clean)return null;
 const {nodes,text}=textNodes(doc);
 if(!nodes.length||!text)return null;
 const hay=text.toLocaleLowerCase();
 const candidates=[clean, clean.slice(0,28), clean.slice(0,14)].filter(s=>s.length>=4);
 for(const probe of candidates){
  const idx=hay.indexOf(probe.toLocaleLowerCase());
  if(idx!==-1){
   const end=Math.min(text.length, idx+clean.length);
   return rangeAtOffsets(doc,nodes,idx,end);
  }
 }
 return null;
}
function applyTtsAnnotation(cfi:string, scrollRange?:Range){
 clearTtsHighlight();
 if(!rendition||!cfi)return;
 const dark=isDarkTheme();
 const fill=theme?.accent||'#1F66A6';
 try{
  rendition.annotations.highlight(
   cfi,
   {tts:true},
   undefined,
   'glow-tts-active',
   {fill,'fill-opacity':dark?'0.34':'0.24','mix-blend-mode':dark?'screen':'multiply'}
  );
  ttsActiveCfi=cfi;
 }catch{}
 if(scrollRange){
  const el=scrollRange.startContainer.nodeType===Node.ELEMENT_NODE
   ?(scrollRange.startContainer as Element)
   :scrollRange.startContainer.parentElement;
  try{
   el?.scrollIntoView({behavior:theme?.reduced_motion?'auto':'smooth',block:'center'});
  }catch{}
 }
}
async function highlightTtsSentence(sentence:string){
 if(!rendition||!book||!sentence.trim()){clearTtsHighlight();return;}
 for(const content of rendition.getContents()){
  try{
   const range=findSentenceInDocument(content.document,sentence);
   if(range){
    const cfi=content.cfiFromRange(range);
    if(cfi){
     if(mode==='paginated'){
      await displayChapter(cfi);
      await captureLocation();
     }
     applyTtsAnnotation(cfi,range);
     return;
    }
   }
  }catch{}
 }
 const currentIndex=currentCfi?book.spine.get(currentCfi)?.index??0:0;
 const items=book.spine?.spineItems||[];
 for(let i=Math.max(0,currentIndex);i<Math.min(items.length,currentIndex+3);i++){
  const section=items[i];
  if(!section)continue;
  try{
   await withTimeout(Promise.resolve(section.load(book.load.bind(book))),8000,t('朗读同步','Read-aloud sync'));
   const range=findSentenceInDocument(section.document,sentence);
   if(range){
    const cfi=section.cfiFromRange(range);
    if(cfi){
     triggerPageTransition();
     await displayChapter(cfi);
     await captureLocation();
     applyTtsAnnotation(cfi);
     return;
    }
   }
  }catch{}
 }
}
window.glowReceive=(cmd)=>{
 if(cmd.version!==1||cmd.session!==session||!Number.isSafeInteger(cmd.request_id)||cmd.request_id<=lastCommand)return;
 lastCommand=cmd.request_id;
 let searchGenForCmd=0;
 let searchIdForCmd:number|undefined;
 if(cmd.kind==='search'||cmd.kind==='open'||cmd.kind==='locate'||cmd.kind==='next'||cmd.kind==='prev'||cmd.kind==='configure'||cmd.kind==='restore'){
  cancelPendingSearch();
  searchGenForCmd=searchGeneration;
  if(cmd.kind==='search'&&(cmd.query||'').trim().length>0){
   searchIdForCmd=cmd.search_id;
   pendingSearch={gen:searchGenForCmd,id:searchIdForCmd};
  }
 }
 queue=queue.then(async()=>{
  if(disposed)return;
  failureContext=`cmd=${cmd.kind}#`+cmd.request_id;
  switch(cmd.kind){
   case 'open':clearTtsHighlight();await open(cmd);break;
   case 'configure':await reflow(cmd);break;
   case 'locate':
    if(rendition){triggerPageTransition();await displayChapter(cmd.cfi||cmd.href);await captureLocation();recoverNavigation();}
    break;
   case 'next':
    hideEcho();
    if(rendition){triggerPageTransition();await rendition.next();await captureLocation();recoverNavigation();}
    break;
   case 'prev':
    hideEcho();
    if(rendition){triggerPageTransition();await rendition.prev();await captureLocation();recoverNavigation();}
    break;
   case 'restore':await reflow(cmd);break;
   case 'search':await searchBook(cmd.query||'',searchGenForCmd,searchIdForCmd);break;
   case 'highlight':
    if(cmd.highlight){
     const idx=bookHighlights.findIndex(item=>item.cfi===cmd.highlight!.cfi);
     if(idx>=0)bookHighlights[idx]=cmd.highlight;
     else bookHighlights.push(cmd.highlight);
     addHighlight(cmd.highlight);
    }
    break;
   case 'unhighlight':
    bookHighlights=bookHighlights.filter(item=>item.cfi!==cmd.cfi);
    removeHighlight(cmd.cfi||'');
    break;
   case 'tts_highlight':
    await highlightTtsSentence(cmd.text||'');
    break;
   case 'tts_clear':
    clearTtsHighlight();
    break;
  }
 }).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
};
function collectVisibleAnchors(filterSectionIdx?:number){
 const ids:string[]=[];
 if(!rendition)return ids;
 const containerRect=reader.getBoundingClientRect();
 for(const content of rendition.getContents()){
  if(typeof filterSectionIdx==='number'&&content.sectionIndex!==filterSectionIdx)continue;
  try{
   const frameRect=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
   if(!frameRect)continue;
   for(const el of content.document.querySelectorAll('[id]')){
    const id=el.id;
    if(!id)continue;
    const r=el.getBoundingClientRect();
    const top=frameRect.top+r.top, bottom=frameRect.top+r.bottom;
    const left=frameRect.left+r.left, right=frameRect.left+r.right;
    if(bottom>containerRect.top&&top<containerRect.bottom&&right>containerRect.left&&left<containerRect.right){
     ids.push(id);
    }
   }
  }catch{}
 }
 return ids;
}
function checkRestoreState(preCfi:string,expectedMode:string){
 const manager=String(rendition?.settings?.manager||'');
 const expectedManager=expectedMode==='paginated'?'default':'continuous';
 const targetIdx=preCfi?book?.spine?.get(preCfi)?.index:undefined;
 const visibleAnchors=collectVisibleAnchors(typeof targetIdx==='number'?targetIdx:undefined);
 const anchorMatches=[...preCfi.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]);
 const preAnchorId=anchorMatches.find(id=>/^p\d+$/.test(id))||anchorMatches.at(-1)||'';
 const anchorVisible=!!preAnchorId&&visibleAnchors.includes(preAnchorId);
 let inCfiRange=false;
 if(preCfi&&currentCfi&&currentEndCfi){
  try{
   const cmp=new EpubCFI();
   inCfiRange=cmp.compare(preCfi,currentCfi)>=0&&cmp.compare(preCfi,currentEndCfi)<=0;
  }catch{}
 }
 let adjacentPage=false;
 if(preAnchorId&&rendition){
  const containerRect=reader.getBoundingClientRect();
  const viewW=Math.max(containerRect.width,reader.clientWidth,1);
  const viewH=Math.max(containerRect.height,reader.clientHeight,1);
  for(const content of rendition.getContents()){
   if(typeof targetIdx==='number'&&content.sectionIndex!==targetIdx)continue;
   try{
    const el=content.document.getElementById(preAnchorId);
    if(!el)continue;
    const frameRect=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
    if(!frameRect)continue;
    const r=el.getBoundingClientRect();
    const relLeft=frameRect.left+r.left-containerRect.left;
    const relTop=frameRect.top+r.top-containerRect.top;
    if(mode==='paginated'){
     if(relLeft>=-viewW*1.15&&relLeft<=viewW*1.15)adjacentPage=true;
    }else{
     if(relTop>=-viewH*1.15&&relTop<=viewH*1.15)adjacentPage=true;
    }
   }catch{}
  }
 }
 const preChapter=preCfi.split('!')[0]||'';
 const sameChapter=!!preChapter&&currentCfi.startsWith(preChapter);
 const modeOk=mode===expectedMode&&manager===expectedManager;
 const rangeOk=Boolean(currentCfi&&currentEndCfi);
 const positionOk=!preCfi
  ||inCfiRange
  ||anchorVisible
  ||adjacentPage
  ||(!preAnchorId&&sameChapter&&displayedPage<=2);
 const settling=relocating||pendingReflow||pendingModeRemount;
 const ok=!settling&&modeOk&&rangeOk&&positionOk&&!readerFailed;
 return {
  ok,
  settling,
  mode,
  expectedMode,
  manager,
  expectedManager,
  cfi:currentCfi,
  endCfi:currentEndCfi,
  displayedPage,
  displayedTotal,
  visibleAnchors,
  preAnchorId,
  inCfiRange,
  anchorVisible,
  adjacentPage,
  sameChapter,
  hidden:document.hidden,
  readerWidth:reader.clientWidth,
  readerHeight:reader.clientHeight,
  locationSeq,
 };
}
// Read-only probes for native smoke & failure diagnostics; never part of the bridge.
(window as any).__glowDebug=()=>({cfi:currentCfi,endCfi:currentEndCfi,href:currentHref,mode,manager:String(rendition?.settings?.manager||''),displayedPage,displayedTotal,visibleAnchors:collectVisibleAnchors(),failed:readerFailed,searchGen:searchGeneration,locationSeq,hidden:document.hidden,readerWidth:reader.clientWidth,readerHeight:reader.clientHeight,pendingReflow,pendingModeRemount,lastFailure:failureContext,failures:failureLog.slice(-8),status:status.textContent,offlineDictCount:OFFLINE_DICT.length,marginMarkerCount:marginMarkers.childElementCount});
(window as any).__glowCheckRestore=checkRestoreState;
let resizeTimer:ReturnType<typeof setTimeout>;
let lastObservedW=0, lastObservedH=0;
new ResizeObserver(()=>{clearTimeout(resizeTimer);resizeTimer=setTimeout(()=>{
 const w=reader.clientWidth, h=reader.clientHeight;
 if(!rendition||document.hidden||w<=0||h<=0)return;
 const widthChanged=w!==lastObservedW;
 const heightChanged=h!==lastObservedH;
 lastObservedW=w; lastObservedH=h;
 if(!pendingReflow&&!widthChanged&&(mode==='scrolled'||!heightChanged)){
  if(pendingLocationSync){
   pendingLocationSync=false;
   queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] resize-location-sync');failure(reason);});
  }
  return;
 }
 queue=queue.then(()=>{failureContext='cmd=resize-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
},150);}).observe(reader);
document.addEventListener('visibilitychange',()=>{
 if(document.hidden||!rendition)return;
 if(pendingReflow){
  queue=queue.then(()=>{failureContext='cmd=visibility-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
 }else if(pendingLocationSync){
  pendingLocationSync=false;
  queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] visibility-location-sync');failure(reason);});
 }
});
window.addEventListener('beforeunload',()=>{disposed=true;clearTimeout(resizeTimer);if(markerSyncRaf)cancelAnimationFrame(markerSyncRaf);rendition?.destroy();book?.destroy();});
send({kind:'ready'});
