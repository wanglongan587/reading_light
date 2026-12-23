import ePub, { EpubCFI } from 'epubjs';
import type { BridgeCommand, BridgeCommandEnvelope, BridgeEvent, BridgeEventEnvelope, BridgeHighlight, BridgeTheme, ReaderMode, TtsControlAction, ZenAction } from './bridge.generated';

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
let anchorPinActive=false;
let activePinnedAnchor:AnchorSnapshot|null=null;
let pendingResizeAfterReflow=false;
let lastReadableSpineIdx=-1;
let queuedConfigure:{theme?:Theme;mode?:Mode}|null=null;
let lastStableState:{cfi:string;endCfi:string;href:string;theme:Theme;mode:Mode}|null=null;
let lastStableAnchor:AnchorSnapshot|null=null;
let lastProgrammaticScroll:{top:number;left:number;at:number}|null=null;
let userScrollSeq=0;
let savedHiddenAnchor:AnchorSnapshot|null=null;
let activeEndSelectionCfi='';
let activeSelectionReversed=false;
let activeSelectionDoc:Document|null=null;
let activeSelectionContent:any=null;
let lastEdge:'top'|'bottom'|'none'='none';
let lastSentEdge:'top'|'bottom'|'none'='none';
let locationSeq=0;
let markerSyncRaf=0;
// One-shot "this is the line" ink after a host-driven locate. It lives in the iframe highlight
// registry (no DOM node is created) and is always removed again.
const PULSE_HIGHLIGHT='glow-locate-pulse';
const PULSE_FADE_MS=1500;
const PULSE_STATIC_MS=2000;
// The mark holds at full ink for the first 87% of the pulse and then steps down. Chromium 159
// does not animate ::highlight() (no animation object is created for it), and animating an
// inherited custom property on <html> recalculated the whole chapter document on every frame
// (210 style recalcs per pulse, measured). The fade is therefore approximated with four discrete
// steps - one style recalc each - and the removal itself is the fifth change.
const PULSE_STEP_START_MS=Math.round(PULSE_FADE_MS*0.87);
const PULSE_STEP_ALPHAS=[0.8,0.6,0.4,0.2];
const PULSE_STEP_MS=(PULSE_FADE_MS-PULSE_STEP_START_MS)/(PULSE_STEP_ALPHAS.length+1);
// The wall clock is only a watchdog for a dead frame clock: it may release a fading pulse once no
// frame callback has run for PULSE_STALL_MS, and it looks every PULSE_BACKSTOP_POLL_MS. Frames
// arrive every ~16ms while anything is on screen, so a live frame clock never reaches the stall
// threshold and the fade animation itself always decides when the mark is released. A timer that
// merely fires late therefore cannot race the animation and win.
const PULSE_STALL_MS=400;
const PULSE_BACKSTOP_POLL_MS=100;
let pulseTimer:ReturnType<typeof setTimeout>|undefined;
let pulseRaf=0;
let pulseLastTickAt=0;
let pulseDoc:Document|null=null;
let pulseStepsApplied=0;
function applyPulseStep(doc:Document,step:number){
 try{doc.documentElement?.setAttribute('data-glow-pulse-step',String(step));}catch{}
}
// Product-side timeline of the last locate pulse, surfaced through __glowDebug. The visual fade is
// PULSE_FADE_MS; the "gone within 1.6s" contract is a property of this clock, so it has to be
// observable here instead of being inferred from how fast a probe can round-trip into the frame.
const pulseTimeline={
 count:0,
 mode:'' as ''|'fade'|'static',
 appliedAt:0,
 appliedAtWall:0,
 removedAt:null as number|null,
 removedAtWall:null as number|null,
 reason:'',
 // Frame callbacks that watched this pulse and watchdog looks that were deferred because frames
 // were still arriving. 'timeout' is only recorded when the frame clock stayed silent for
 // PULSE_STALL_MS, so ticks > 0 with no timeout means the animation clock released the mark.
 ticks:0,
 checks:0,
 // Discrete alpha steps applied to the mark so far (see PULSE_STEP_ALPHAS).
 steps:0,
};

type AnchorSnapshot={
 sectionIndex:number;
 chapterPrefix:string;
 cfi:string;
 anchorEl:Element|null;
 relTop:number;
 relLeft:number;
 excerpt:string;
 activeEndCfi?:string;
};
type SavedSelection={
 doc:Document;
 content:any;
 anchorNode:Node;
 anchorOffset:number;
 focusNode:Node;
 focusOffset:number;
 reversed:boolean;
 fullCfi:string;
 activeEndCfi:string;
 text:string;
};

class TimeoutError extends Error {}

const reader=document.querySelector<HTMLElement>('#reader')!;
const marginMarkers=document.querySelector<HTMLElement>('#margin-markers')!;
const status=document.querySelector<HTMLElement>('#status')!;
const liveFeedback=document.querySelector<HTMLElement>('#live-feedback');
const footnoteMissDesc=document.querySelector<HTMLElement>('#footnote-miss-desc');
const pill=document.querySelector<HTMLElement>('#selection-pill')!;
const pillScope=document.querySelector<HTMLElement>('#pill-scope');
const hlPalette=document.querySelector<HTMLElement>('.hl-palette');
const echo=document.querySelector<HTMLButtonElement>('#echo')!;
const excerptBtn=document.querySelector<HTMLButtonElement>('#excerpt-btn')!;
const footnoteBtn=document.querySelector<HTMLButtonElement>('#footnote-btn')!;
const footnoteCard=document.querySelector<HTMLElement>('#footnote-card')!;
const fnHeadword=document.querySelector<HTMLElement>('#fn-headword')!;
const fnReading=document.querySelector<HTMLElement>('#fn-reading')!;
const fnBrief=document.querySelector<HTMLElement>('#fn-brief')!;
const fnNote=document.querySelector<HTMLElement>('#fn-note')!;
const fnClose=document.querySelector<HTMLButtonElement>('#fn-close')!;
const hlDots=Array.from(document.querySelectorAll<HTMLButtonElement>('.hl-dot'));
// The ink the reader used last stays marked on the bar (`aria-pressed`), so "which pen am I holding"
// survives closing the bar and reopening a book inside the same session. The visual ring for it is
// CSS-side; this only owns the state.
const LAST_INK_STORAGE_KEY='glow.reader.lastInk';
function readLastInk():string{
 try{
  const stored=sessionStorage.getItem(LAST_INK_STORAGE_KEY);
  if(stored&&HIGHLIGHT_COLORS_LIGHT[stored])return stored;
 }catch{}
 return 'amber';
}
let lastInkColor=readLastInk();
function syncInkPressed(){
 for(const dot of hlDots)dot.setAttribute('aria-pressed',dot.dataset.color===lastInkColor?'true':'false');
}
function rememberInk(color:string){
 lastInkColor=HIGHLIGHT_COLORS_LIGHT[color]?color:'amber';
 try{sessionStorage.setItem(LAST_INK_STORAGE_KEY,lastInkColor);}catch{}
 syncInkPressed();
}
const zenBar=document.querySelector<HTMLElement>('#zen-bar')!;
const zenBottomBar=document.querySelector<HTMLElement>('#zen-bottom-bar')!;
const zenTitle=document.querySelector<HTMLElement>('#zen-title');
const zenChapter=document.querySelector<HTMLElement>('#zen-chapter');
const zenPct=document.querySelector<HTMLElement>('#zen-pct');
const zenRemaining=document.querySelector<HTMLElement>('#zen-remaining');
const zenBtns=Array.from(document.querySelectorAll<HTMLButtonElement>('[data-zen-action]'));
const jumpBackBar=document.querySelector<HTMLElement>('#jump-back')!;
const jumpBackGo=document.querySelector<HTMLButtonElement>('#jump-back-go')!;
const jumpBackClose=document.querySelector<HTMLButtonElement>('#jump-back-close')!;
const jumpBackPin=document.querySelector<HTMLButtonElement>('#jump-back-pin');
const JUMP_BACK_MS=15000;
let jumpBackOrigin:{cfi:string;chapter:string}|null=null;
let jumpBackTimer:ReturnType<typeof setTimeout>|undefined;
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
// Failures must interrupt (WCAG 2.2 SC 4.1.3 / DESIGN §3.2 "读屏警报"); informational status stays
// polite. `#status` carries an explicit aria-live in index.html, so switching the role alone would
// not switch the politeness — both attributes move together and the region stays atomic so a long
// sentence is announced in one piece.
function setStatus(message:string,isAlert=false){
 status.setAttribute('role',isAlert?'alert':'status');
 status.setAttribute('aria-live',isAlert?'assertive':'polite');
 status.setAttribute('aria-atomic','true');
 status.textContent=message;
}
function announceLive(message:string){
 if(!liveFeedback||!message)return;
 liveFeedback.textContent='';
 void liveFeedback.offsetWidth;
 liveFeedback.textContent=message;
}
// Ambient light (WCAG 2.2 SC 2.2.2 / DESIGN §6.3 静止态严格 0 FPS): the drift is scroll-driven in
// reader.css (`animation-timeline: --glow-scroll`, hoisted to <body> with `timeline-scope`), so it
// produces no frame at all while the reader is not scrolling and there is nothing to start, stop
// or schedule from here. The attribute only records which branch the runtime took.
const ambientScrollDriven=typeof CSS!=='undefined'
 &&CSS.supports('animation-timeline','scroll()')
 &&CSS.supports('timeline-scope','--glow-scroll');
document.documentElement.dataset.ambient=ambientScrollDriven?'scroll':'static';
// The paper-grain layer is on by default and follows the 「去材质总开关」; each of the three media
// queries can change while the reader is open and re-syncs once (no polling, no frame).
syncGrainAttributes();
for(const query of ['(prefers-reduced-motion: reduce)','(forced-colors: active)','(monochrome)']){
 try{window.matchMedia?.(query).addEventListener('change',()=>{syncGrainEverywhere();});}catch{}
}
// `.epub-container` only registers the scroll timeline in scrolled mode; a paginated container
// has no scroll range, so the light must not be scrubbed by a page turn.
function syncModeAttribute(){document.documentElement.dataset.glowMode=mode;}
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
 footnoteCard.style.maxHeight='';
 delete footnoteCard.dataset.state;
 footnoteBtn.setAttribute('aria-expanded','false');
}
// --- Keyboard reachability of the micro-ink bar and of the text selection itself -------------
// The selection lives inside a chapter iframe while the bar lives in this document, so a keyboard
// user cannot Tab to it without walking the whole chapter. Alt+M / Shift+F10 hand focus over, and
// every keyboard close hands focus back to the start of the selection (WCAG 2.2 SC 2.1.1 / 2.1.2,
// DESIGN §4.1). The returned-to element gets a temporary tabindex="-1" anchor and drops it again
// on blur, so the reading surface gains no permanent tab stop.
let dismissedSelection:{doc:Document;anchorNode:Node;anchorOffset:number;focusNode:Node;focusOffset:number}|null=null;
let selectionReturnEl:HTMLElement|null=null;
// Remember the exact selection a keyboard close dismissed, so the selectionchange that returning
// focus produces cannot re-open the bar, while any genuinely new selection still opens it.
function dismissSelectionForKeyboard(){
 const live=findLiveSelection();
 const sel=live?.doc.getSelection?.();
 if(!live||!sel||!sel.rangeCount)return;
 dismissedSelection={doc:live.doc,anchorNode:sel.anchorNode!,anchorOffset:sel.anchorOffset,focusNode:sel.focusNode!,focusOffset:sel.focusOffset};
}
function isDismissedSelection(doc:Document,selection:Selection|null){
 const d=dismissedSelection;
 return Boolean(d&&selection&&d.doc===doc&&d.anchorNode===selection.anchorNode&&d.anchorOffset===selection.anchorOffset&&d.focusNode===selection.focusNode&&d.focusOffset===selection.focusOffset);
}
function rememberSelectionAnchor(){
 const sel=activeSelectionDoc?.getSelection?.();
 const node=sel&&sel.rangeCount?sel.anchorNode:null;
 const el=node?(node.nodeType===Node.ELEMENT_NODE?node as HTMLElement:node.parentElement):null;
 selectionReturnEl=el&&el.isConnected?el:null;
}
function returnFocusToSelection(){
 const el=selectionReturnEl;
 if(!el||!el.isConnected)return false;
 const temporary=!el.hasAttribute('tabindex');
 if(temporary){
  el.setAttribute('tabindex','-1');
  el.dataset.glowTempTab='1';
 }
 try{el.focus({preventScroll:true});}catch{return false;}
 if(temporary){
  el.addEventListener('blur',()=>{
   el.removeAttribute('tabindex');
   delete el.dataset.glowTempTab;
  },{once:true});
 }
 return true;
}
function contentForDoc(doc:Document):any|null{
 if(!rendition)return null;
 return (rendition.getContents?.()||[]).find((item:any)=>item?.document===doc)||null;
}
function findLiveSelection():{doc:Document;content:any}|null{
 if(!rendition)return null;
 for(const content of rendition.getContents?.()||[]){
  const doc:Document|undefined=content?.document;
  const sel=doc?.getSelection?.();
  if(doc&&sel&&!sel.isCollapsed&&sel.toString().trim())return {doc,content};
 }
 return null;
}
function activeContentDoc():{doc:Document;content:any}|null{
 if(activeSelectionDoc&&activeSelectionContent)return {doc:activeSelectionDoc,content:activeSelectionContent};
 if(!rendition)return null;
 const contents:any[]=rendition.getContents?.()||[];
 const idx=currentCfi?book?.spine?.get?.(currentCfi)?.index:undefined;
 const match=typeof idx==='number'?contents.find((item:any)=>item?.sectionIndex===idx):undefined;
 const content=match||contents[0];
 return content?.document?{doc:content.document,content}:null;
}
function focusSelectionPill(){
 let doc=activeSelectionDoc;
 let content=activeSelectionContent;
 if(!doc||!content||doc.getSelection()?.isCollapsed){
  const live=findLiveSelection();
  if(!live)return false;
  doc=live.doc;
  content=live.content;
 }
 syncSelectionFromDoc(doc,content,true);
 if(!isManualPopoverOpen(pill))return false;
 const first=pill.querySelector<HTMLElement>('.hl-dot');
 if(!first)return false;
 first.focus();
 return true;
}
// First rendered text point inside the visible part of the reading surface. epub.js renders the
// whole chapter into the iframe and scrolls the outer container, so visibility has to be judged
// against the frame's own position, not against the iframe viewport.
function firstVisibleTextPoint(doc:Document):{node:Text;offset:number}|null{
 if(!doc?.body)return null;
 const frameEl=doc.defaultView?.frameElement as HTMLElement|null;
 const frameRect=frameEl?.getBoundingClientRect();
 const containerRect=reader.getBoundingClientRect();
 const walker=doc.createTreeWalker(doc.body,NodeFilter.SHOW_TEXT);
 let node:Node|null;
 while((node=walker.nextNode())){
  const text=node.nodeValue||'';
  if(!/\S/.test(text))continue;
  let rects:DOMRect[]=[];
  try{
   const range=doc.createRange();
   range.selectNodeContents(node);
   rects=Array.from(range.getClientRects()).filter(r=>r.width>0||r.height>0);
  }catch{continue;}
  if(!rects.length)continue;
  if(frameRect){
   const visible=rects.some(r=>{
    const top=frameRect.top+r.top,bottom=frameRect.top+r.bottom;
    const left=frameRect.left+r.left,right=frameRect.left+r.right;
    const vertical=bottom>containerRect.top+1&&top<containerRect.bottom-1;
    const horizontal=mode!=='paginated'||(right>containerRect.left+1&&left<containerRect.right-1);
    return vertical&&horizontal;
   });
   if(!visible)continue;
  }
  const idx=text.search(/\S/);
  return {node:node as Text,offset:idx<0?0:idx};
 }
 return null;
}
// Alt+Shift+arrows grow or shrink the selection word by word / line by line through
// Selection.setBaseAndExtent() plus the engine's own caret movement. Bare arrows are never
// intercepted here, so paginated paging and screen-reader browse mode keep their meaning.
function extendSelectionByUnit(doc:Document,direction:1|-1,unit:'word'|'line'){
 const sel=doc?.getSelection?.();
 if(!sel)return false;
 // Only a document without any range gets a fresh caret; an existing caret (a click, an earlier
 // keyboard step) is the reader's own starting point and must not be thrown away.
 if(!sel.rangeCount){
  const start=firstVisibleTextPoint(doc);
  if(!start)return false;
  try{sel.setBaseAndExtent(start.node,start.offset,start.node,start.offset);}catch{return false;}
 }
 const modify=(sel as unknown as {modify?:(alter:string,direction:string,granularity:string)=>void}).modify;
 if(typeof modify!=='function')return false;
 try{modify.call(sel,'extend',direction>0?'forward':'backward',unit);}catch{return false;}
 return !sel.isCollapsed;
}
// Nearest heading above the reading line, Thorium's "H1 … / H2 …" style. Read-only: it never
// touches the DOM, so it cannot become a resident item.
function currentSectionHeading(){
 const target=activeContentDoc();
 const doc=target?.doc;
 const frameEl=target?.content?.window?.frameElement as HTMLElement|null;
 if(!doc?.body||!frameEl)return '';
 const frameRect=frameEl.getBoundingClientRect();
 const containerRect=reader.getBoundingClientRect();
 const readingLine=containerRect.top+containerRect.height*0.6;
 let best:{text:string;top:number}|null=null;
 for(const heading of Array.from(doc.body.querySelectorAll('h1,h2,h3,h4,h5,h6'))){
  const text=(heading.textContent||'').replace(/\s+/g,' ').trim().slice(0,60);
  if(!text)continue;
  const rect=heading.getBoundingClientRect();
  const top=frameRect.top+rect.top;
  if(top>readingLine)continue;
  if(mode==='paginated'&&(frameRect.left+rect.left>containerRect.right||frameRect.left+rect.right<containerRect.left))continue;
  if(!best||top>best.top)best={text:`${heading.tagName} ${text}`,top};
 }
 return best?.text||'';
}
// Shift+Ctrl+K: one polite line in the screen-reader region, no visible control (Thorium format).
function announceWhereAmI(){
 const chapter=chapterForHref(currentHref)||t('当前章节','Current chapter');
 const section=currentSectionHeading();
 const progress=progressFor(currentCfi);
 const parts=[t(`章节：${chapter}`,`Chapter: ${chapter}`)];
 if(section)parts.push(t(`小节：${section}`,`Section: ${section}`));
 parts.push(progress===undefined
  ?t('进度：正在计算','Progress: calculating')
  :t(`进度：约 ${Math.round(Math.max(0,Math.min(1,progress))*100)}%`,`Progress: about ${Math.round(Math.max(0,Math.min(1,progress))*100)}%`));
 announceLive(parts.join(' · '));
}
// epub.js reports `relocated` on its own throttle, and a jump from the very end back to the top
// can land inside that window and never produce a location. After a user scroll settles we
// re-read the viewport ourselves so progress always matches what the reader sees.
let scrollSettleTimer:ReturnType<typeof setTimeout>|undefined;
function scheduleScrollSettleCapture(){
 if(scrollSettleTimer!==undefined)clearTimeout(scrollSettleTimer);
 scrollSettleTimer=setTimeout(()=>{
  scrollSettleTimer=undefined;
  void captureLocation().catch(()=>{});
 },320);
}
function hideEcho(){
 if(selectionTimer!==undefined){clearTimeout(selectionTimer);selectionTimer=undefined;}
 closeFootnoteCard();
 closeSelectionPill();
 echo.hidden=true;
 selectedText='';
 selectedCfi='';
 activeDictEntry=null;
 activeSelectionDoc=null;
 activeSelectionContent=null;
}
// Native-side operations move the WebView's own rectangle (sidebar, drawers), take focus away or
// hide the surface. A bar anchored to a selection the reader can no longer see is worse than no
// bar, so it goes down for those too. Event-driven only: nothing is polled and no frame is
// requested (DESIGN §6.3 静止态严格 0 FPS). The iframe selection itself is left alone, exactly
// like the in-WebView scroll collapse.
function collapseInkBar(){
 if(!isManualPopoverOpen(pill)&&!isManualPopoverOpen(footnoteCard))return;
 hideEcho();
}
// After a TOC / search / bookmark / postcard jump the reader may want to return to the exact
// line they were on. A temporary bar offers that for 15 seconds and then leaves, so the
// reading surface never gains a permanent control (Readest's pattern, kept deliberately quiet).
// A time limit must stay adjustable (WCAG 2.2 SC 2.2.1): the countdown pauses while the pointer
// or keyboard focus is on the bar, and the reader can pin it open. A reduced-motion preference
// starts pinned, because that reader asked for less that moves on its own.
let jumpBackRemaining=JUMP_BACK_MS;
let jumpBackStartedAt=0;
let jumpBackPaused=false;
let jumpBackHover=false;
let jumpBackFocus=false;
let jumpBackPinned=false;
let jumpBackPinChoice:boolean|null=null;
function jumpBackDefaultPinned(){
 return Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches||theme?.reduced_motion);
}
function syncJumpBackPin(){
 jumpBackPinned=jumpBackPinChoice??jumpBackDefaultPinned();
 if(jumpBackPin){
  jumpBackPin.setAttribute('aria-pressed',jumpBackPinned?'true':'false');
  jumpBackPin.textContent=t('不再自动消失','Keep open');
 }
}
function scheduleJumpBackTimer(){
 if(jumpBackTimer!==undefined){clearTimeout(jumpBackTimer);jumpBackTimer=undefined;}
 if(jumpBackPinned||jumpBackPaused)return;
 jumpBackStartedAt=performance.now();
 jumpBackTimer=setTimeout(hideJumpBack,Math.max(1000,jumpBackRemaining));
}
function syncJumpBackTimer(){
 const shouldPause=jumpBackHover||jumpBackFocus;
 if(shouldPause===jumpBackPaused)return;
 if(shouldPause){
  if(jumpBackTimer!==undefined){
   clearTimeout(jumpBackTimer);
   jumpBackTimer=undefined;
   jumpBackRemaining=Math.max(1000,jumpBackRemaining-(performance.now()-jumpBackStartedAt));
  }
  jumpBackPaused=true;
  return;
 }
 jumpBackPaused=false;
 scheduleJumpBackTimer();
}
function hideJumpBack(){
 if(jumpBackTimer!==undefined){clearTimeout(jumpBackTimer);jumpBackTimer=undefined;}
 jumpBackOrigin=null;
 jumpBackRemaining=JUMP_BACK_MS;
 jumpBackPaused=false;
 jumpBackHover=false;
 jumpBackFocus=false;
 jumpBackBar.classList.remove('is-visible');
 jumpBackBar.hidden=true;
}
function showJumpBack(origin:{cfi:string;chapter:string}){
 jumpBackOrigin=origin;
 const label=origin.chapter
  ?t(`回到「${origin.chapter}」`,`Back to “${origin.chapter}”`)
  :t('回到原处','Back to where I was');
 jumpBackGo.textContent=label;
 jumpBackGo.setAttribute('aria-label',label);
 jumpBackBar.hidden=false;
 requestAnimationFrame(()=>jumpBackBar.classList.add('is-visible'));
 jumpBackRemaining=JUMP_BACK_MS;
 jumpBackPaused=false;
 syncJumpBackPin();
 scheduleJumpBackTimer();
 announceLive(jumpBackPinned
  ?t('已跳转，回退条保持显示，可回到原处','Jumped. The jump back bar stays open so you can return to where you were.')
  :t('已跳转，15 秒内可回到原处','Jumped. You can return to where you were for 15 seconds.'));
}
async function returnToJumpOrigin(){
 const origin=jumpBackOrigin;
 hideJumpBack();
 if(!origin||!rendition)return;
 triggerPageTransition();
 relocating=true;
 try{
  await displayChapter(origin.cfi);
  syncScrolledBottomSpacer();
 }finally{
  relocating=false;
 }
 await captureLocation();
 recoverNavigation();
 announceLive(t('已回到原处','Back where you were.'));
}
jumpBackGo.addEventListener('click',()=>{void returnToJumpOrigin().catch(failure);});
jumpBackClose.addEventListener('click',hideJumpBack);
jumpBackBar.addEventListener('mouseenter',()=>{jumpBackHover=true;syncJumpBackTimer();});
jumpBackBar.addEventListener('mouseleave',()=>{jumpBackHover=false;syncJumpBackTimer();});
jumpBackBar.addEventListener('focusin',()=>{jumpBackFocus=true;syncJumpBackTimer();});
jumpBackBar.addEventListener('focusout',(event)=>{
 jumpBackFocus=Boolean((event as FocusEvent).relatedTarget&&jumpBackBar.contains((event as FocusEvent).relatedTarget as Node));
 syncJumpBackTimer();
});
jumpBackPin?.addEventListener('click',()=>{
 jumpBackPinChoice=!jumpBackPinned;
 syncJumpBackPin();
 scheduleJumpBackTimer();
 announceLive(jumpBackPinned
  ?t('回退条不再自动消失','The jump back bar will stay until you close it.')
  :t('回退条将在 15 秒后自动消失','The jump back bar will leave after 15 seconds.'));
});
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
// Built-in Glow Space muted tones (source: crates/core/src/model.rs `themes()`). The bridge does
// not carry `muted`, so the reading surface mirrors the native shell's tone for known theme ids
// and only derives one for custom themes.
const THEME_MUTED:Record<string,string>={
 forest:'#425F7D',
 paper:'#5C554D',
 night:'#9FB8AF',
 prism:'#9BA9BC',
 totoro:'#405C48',
 spirited:'#634549',
 howl:'#514B6D',
 kiki:'#634C3A',
 lantern:'#C4B09D',
};
function mutedInkColor(paperHex?:string,textHex?:string,themeId?:string){
 const paper=hexChannels(paperHex);
 const text=hexChannels(textHex);
 if(!paper||!text)return textHex||'#4a627a';
 const known=themeId?THEME_MUTED[themeId]:undefined;
 const knownRgb=hexChannels(known);
 // A known tone that no longer clears the AA floor against the actual paper (legacy state that
 // kept a built-in id but changed its colours) falls back to the derived tone.
 if(known&&knownRgb&&contrastRatio(knownRgb,paper)>=4.5)return known;
 // Choose a noticeably softer secondary tone while strictly staying >= 5.0:1 against paper (DESIGN §2)
 for(const weightPaper of [0.34,0.28,0.22,0.16,0.10,0]){
  const candidateHex=mixRgb(text,paper,weightPaper);
  const candidateRgb=hexChannels(candidateHex);
  if(candidateRgb&&contrastRatio(candidateRgb,paper)>=5.0)return candidateHex;
 }
 return textHex||'#4a627a';
}
type BoxRect={left:number;top:number;right:number;bottom:number;width:number;height:number};
function makeBox(left:number,top:number,right:number,bottom:number):BoxRect{
 return {left,top,right,bottom,width:Math.max(0,right-left),height:Math.max(0,bottom-top)};
}
function boxFromDomRect(r:DOMRect):BoxRect{
 return makeBox(r.left,r.top,r.right,r.bottom);
}
function boxIntersectionArea(a:BoxRect,b:BoxRect):number{
 const x=Math.max(0,Math.min(a.right,b.right)-Math.max(a.left,b.left));
 const y=Math.max(0,Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top));
 return x*y;
}
function viewportBounds(){
 const vv=window.visualViewport;
 const vw=Math.max(120,Math.min(innerWidth,vv?vv.width:innerWidth));
 const vh=Math.max(120,Math.min(innerHeight,vv?vv.height:innerHeight));
 return {vw,vh};
}
type SelectionGeometry={
 lines:BoxRect[];
 union:BoxRect;
 activeLine:BoxRect;
 lineAbove:BoxRect|null;
 lineBelow:BoxRect|null;
 textLines:BoxRect[];
 frameOffset:{left:number;top:number};
 clip:BoxRect;
};
// Every rendered text line inside the visible clip, merged per line. One tree walk feeds the
// micro-ink bar's neighbours (the line above, the next line) and the "cover as little text as
// possible" ranking, so the bar can never be placed without knowing what is around it.
function collectVisibleTextLines(doc:Document,frame:DOMRect,scaleX:number,scaleY:number,clip:BoxRect):BoxRect[]{
 const rects:BoxRect[]=[];
 if(!doc.body)return rects;
 const walker=doc.createTreeWalker(doc.body,NodeFilter.SHOW_TEXT);
 let node:Node|null;
 while((node=walker.nextNode())){
  if(!/\S/.test(node.nodeValue||''))continue;
  let clientRects:DOMRect[];
  try{
   const range=doc.createRange();
   range.selectNodeContents(node);
   clientRects=Array.from(range.getClientRects());
  }catch{continue;}
  for(const r of clientRects){
   if(r.width<=0.5||r.height<=0.5)continue;
   const top=frame.top+r.top*scaleY;
   const bottom=frame.top+r.bottom*scaleY;
   const left=frame.left+r.left*scaleX;
   const right=frame.left+r.right*scaleX;
   if(bottom<=clip.top||top>=clip.bottom||right<=clip.left||left>=clip.right)continue;
   const box=makeBox(Math.max(clip.left,left),Math.max(clip.top,top),Math.min(clip.right,right),Math.min(clip.bottom,bottom));
   if(box.width<=0.5||box.height<=0.5)continue;
   rects.push(box);
  }
 }
 rects.sort((a,b)=>(Math.abs(a.top-b.top)>3?a.top-b.top:a.left-b.left));
 const lines:BoxRect[]=[];
 for(const rect of rects){
  const prev=lines.at(-1);
  // Same rendered line when the two boxes overlap vertically by at least half of the smaller one
  // (inline ruby, superscripts and images make a line's boxes differ in height).
  const overlap=prev?Math.min(prev.bottom,rect.bottom)-Math.max(prev.top,rect.top):0;
  if(prev&&overlap>0&&overlap>=Math.min(prev.height,rect.height)*0.5){
   lines[lines.length-1]=makeBox(
    Math.min(prev.left,rect.left),
    Math.min(prev.top,rect.top),
    Math.max(prev.right,rect.right),
    Math.max(prev.bottom,rect.bottom),
   );
  }else{
   lines.push(rect);
  }
 }
 return lines;
}
function getVisibleSelectionGeometry(doc:Document|null,content:any):SelectionGeometry|null{
 if(!doc||!content)return null;
 const sel=doc.getSelection?.();
 if(!sel||sel.isCollapsed||!sel.rangeCount)return null;
 const frameEl=content?.window?.frameElement as HTMLElement|null;
 if(!frameEl)return null;
 const frame=frameEl.getBoundingClientRect();
 if(frame.width<=0||frame.height<=0)return null;
 const scaleX=frameEl.offsetWidth>0?frame.width/frameEl.offsetWidth:1;
 const scaleY=frameEl.offsetHeight>0?frame.height/frameEl.offsetHeight:1;
 const {vw,vh}=viewportBounds();
 const readerRect=reader.getBoundingClientRect();
 const clip=makeBox(
  Math.max(0,readerRect.left,frame.left),
  Math.max(0,readerRect.top,frame.top),
  Math.min(vw,readerRect.right,frame.right),
  Math.min(vh,readerRect.bottom,frame.bottom),
 );
 const range=sel.getRangeAt(0);
 const rawRects=Array.from(range.getClientRects()).filter(r=>r.width>0.5&&r.height>0.5);
 const fallbackRect=range.getBoundingClientRect();
 const sourceRects=rawRects.length?rawRects:((fallbackRect.width>0.5||fallbackRect.height>0.5)?[fallbackRect]:[]);
 const clipped:BoxRect[]=[];
 const mappedAll:BoxRect[]=[];
 for(const r of sourceRects){
  const ml=frame.left+r.left*scaleX;
  const mt=frame.top+r.top*scaleY;
  const mri=frame.left+r.right*scaleX;
  const mb=frame.top+r.bottom*scaleY;
  if(mri-ml>0.5&&mb-mt>0.5)mappedAll.push(makeBox(ml,mt,mri,mb));
  const l=Math.max(clip.left,ml);
  const t=Math.max(clip.top,mt);
  const ri=Math.min(clip.right,mri);
  const b=Math.min(clip.bottom,mb);
  if(ri-l>0.5&&b-t>0.5)clipped.push(makeBox(l,t,ri,b));
 }
 const effectiveRects=clipped.length?clipped:mappedAll;
 if(!effectiveRects.length)return null;
 effectiveRects.sort((a,b)=>(Math.abs(a.top-b.top)>3?a.top-b.top:a.left-b.left));
 const lines:BoxRect[]=[];
 for(const rect of effectiveRects){
  const prev=lines.at(-1);
  if(prev&&Math.abs(rect.top-prev.top)<=3&&Math.abs(rect.bottom-prev.bottom)<=3){
   lines[lines.length-1]=makeBox(
    Math.min(prev.left,rect.left),
    Math.min(prev.top,rect.top),
    Math.max(prev.right,rect.right),
    Math.max(prev.bottom,rect.bottom),
   );
  }else{
   lines.push(rect);
  }
 }
 let uL=Infinity,uT=Infinity,uR=-Infinity,uB=-Infinity;
 for(const l of lines){
  if(l.left<uL)uL=l.left;
  if(l.top<uT)uT=l.top;
  if(l.right>uR)uR=l.right;
  if(l.bottom>uB)uB=l.bottom;
 }
 const union=makeBox(uL,uT,uR,uB);
 let activeLine=activeSelectionReversed?lines[0]:lines[lines.length-1];
 if(sel.focusNode){
  const fp=getFocusPointRect(doc,sel.focusNode,sel.focusOffset);
  if(fp&&(fp.width>0||fp.height>0)){
   const fl=Math.max(clip.left,frame.left+fp.left*scaleX);
   const ft=Math.max(clip.top,frame.top+fp.top*scaleY);
   const fr=Math.min(clip.right,frame.left+fp.right*scaleX);
   const fb=Math.min(clip.bottom,frame.top+fp.bottom*scaleY);
   if(fb>ft){
    const matched=lines.find(l=>l.bottom>=ft-2&&l.top<=fb+2);
    activeLine=matched||makeBox(fl,ft,Math.max(fl+1,fr),fb);
   }
  }
 }
 const textLines=collectVisibleTextLines(doc,frame,scaleX,scaleY,clip);
 // The nearest rendered text lines strictly above and strictly below the selection. The micro-ink
 // bar avoids both just like the selected lines, so it can never cover the previous line and never
 // lands on the text of the next one (visual audit A3 / round-4 §3).
 let lineAbove:BoxRect|null=null;
 let lineBelow:BoxRect|null=null;
 for(const line of textLines){
  if(line.bottom<=union.top-1){
   if(!lineAbove||line.bottom>lineAbove.bottom)lineAbove=line;
  }else if(line.top>=union.bottom+1){
   if(!lineBelow||line.top<lineBelow.top)lineBelow=line;
  }
 }
 return {lines,union,activeLine,lineAbove,lineBelow,textLines,frameOffset:{left:frame.left,top:frame.top},clip};
}
function nudgeScrolledContainerForOverlay(deltaScrollY:number):boolean{
 if(mode!=='scrolled'||!rendition?.manager?.container||Math.abs(deltaScrollY)<1)return false;
 const container=rendition.manager.container as HTMLElement;
 const prevTop=container.scrollTop;
 const maxTop=Math.max(0,container.scrollHeight-container.clientHeight);
 const nextTop=Math.max(0,Math.min(maxTop,prevTop+deltaScrollY));
 if(Math.abs(nextTop-prevTop)<1)return false;
 const prevPin=anchorPinActive;
 anchorPinActive=true;
 try{
  rendition.manager.ignore=true;
  container.scrollTop=nextTop;
  rendition.manager.scrollTop=container.scrollTop;
  lastProgrammaticScroll={top:container.scrollTop,left:container.scrollLeft,at:performance.now()};
 }finally{
  anchorPinActive=prevPin;
 }
 return Math.abs(container.scrollTop-prevTop)>=1;
}
// Micro-ink bar geometry (DESIGN §4.1 v2.5 ③, round-4 visual audit §3). Six constants, one place:
// the gap to the selection, the safe edge to all four viewport sides, the clearance kept from the
// selection handle when the bar sits under the selection, the flip threshold (how close the bar may
// come to a neighbouring text line before that slot is rejected), the flip order, and the width
// ceiling. PILL_WRAP (the bar wraps as a whole instead of clipping a button) and PILL_EXIT_MS (the
// 100ms fade-out) are CSS-side and mirrored in reader.css.
const PILL_GAP_PX=10;
const PILL_SAFE_PX=8;
const PILL_HANDLE_PX=24;
const PILL_FLIP_CLEARANCE_PX=2;
// Above the selected sentence first; when that cannot be clean, the whitespace between the
// selection's own line and the next one; then under the next text line (never on it); then beside
// the selection. A slot is "clean" when it stays inside the safe viewport and touches neither the
// selected lines, nor the line above, nor the next line.
const PILL_FLIP_STRATEGY=['above','gap','below','right','left'] as const;
type PillSlot=(typeof PILL_FLIP_STRATEGY)[number];
const PILL_MAX_WIDTH_PX=520;
const PILL_MAX_WIDTH_VW=0.92;
function positionSelectionPill(geom:SelectionGeometry,allowScrollNudge=true):SelectionGeometry{
 const margin=PILL_SAFE_PX,gap=PILL_GAP_PX;
 const place=(g:SelectionGeometry)=>{
  const {vw,vh}=viewportBounds();
  const maxW=Math.min(vw*PILL_MAX_WIDTH_VW,PILL_MAX_WIDTH_PX);
  const pillW=Math.min(pill.offsetWidth||280,maxW);
  const pillH=pill.offsetHeight||44;
  const centerX=Math.max(margin,Math.min(vw-pillW-margin,(g.union.left+g.union.right)/2-pillW/2));
  const keyLines=[...g.lines,...(g.lineAbove?[g.lineAbove]:[]),...(g.lineBelow?[g.lineBelow]:[])];
  const inView=(b:BoxRect)=>
   b.left>=margin-0.5&&b.top>=margin-0.5&&b.right<=vw-margin+0.5&&b.bottom<=vh-margin+0.5;
  const touches=(b:BoxRect,o:BoxRect)=>boxIntersectionArea(b,makeBox(
   o.left-PILL_FLIP_CLEARANCE_PX,
   o.top-PILL_FLIP_CLEARANCE_PX,
   o.right+PILL_FLIP_CLEARANCE_PX,
   o.bottom+PILL_FLIP_CLEARANCE_PX,
  ))>0.01;
  const isClean=(b:BoxRect)=>inView(b)&&keyLines.every(o=>!touches(b,o));
  const coveredText=(b:BoxRect)=>g.textLines.reduce((sum,line)=>sum+boxIntersectionArea(b,line),0);
  const coversSelection=(b:BoxRect)=>g.lines.some(line=>boxIntersectionArea(b,line)>0.01);
  const box=(left:number,top:number)=>makeBox(left,top,left+pillW,top+pillH);
  // Beside the selection the bar stays on the selection's own line band, between the previous and
  // the next text line, so it reaches neither of them.
  const beside=(left:number):BoxRect|null=>{
   if(left<margin||left+pillW>vw-margin)return null;
   const lowest=g.lineAbove?g.lineAbove.bottom+PILL_FLIP_CLEARANCE_PX:margin;
   const highest=g.lineBelow?g.lineBelow.top-PILL_FLIP_CLEARANCE_PX-pillH:vh-margin-pillH;
   if(highest<lowest)return null;
   return box(left,Math.max(lowest,Math.min(highest,g.activeLine.top)));
  };
  const slots:Record<PillSlot,BoxRect|null>={
   above:box(centerX,g.union.top-gap-pillH),
   gap:box(centerX,g.union.bottom+gap+PILL_HANDLE_PX),
   below:g.lineBelow?box(centerX,g.lineBelow.bottom+PILL_FLIP_CLEARANCE_PX):null,
   right:beside(g.union.right+gap),
   left:beside(g.union.left-gap-pillW),
  };
  const ranked=PILL_FLIP_STRATEGY
   .map((slot,index)=>({slot,index,box:slots[slot]}))
   .filter((entry):entry is {slot:PillSlot;index:number;box:BoxRect}=>entry.box!==null);
  // Clean slots are ordered by the text they still cover, then by the flip order, so a slot that
  // covers nothing (above, a real line gap, the page margin) always wins.
  const clean=ranked
   .filter(entry=>isClean(entry.box))
   .sort((a,b)=>coveredText(a.box)-coveredText(b.box)||a.index-b.index)[0];
  if(clean)return {clean:clean.box as BoxRect|null,fallback:null as BoxRect|null};
  // Nothing is clean: stay inside the viewport, keep off the selected lines, cover as little text
  // as possible.
  const fallback=ranked
   .filter(entry=>inView(entry.box))
   .sort((a,b)=>Number(coversSelection(a.box))-Number(coversSelection(b.box))||coveredText(a.box)-coveredText(b.box)||a.index-b.index)[0];
  return {clean:null as BoxRect|null,fallback:fallback?.box??null};
 };
 let currentGeom=geom;
 let placed=place(currentGeom);
 let chosen=placed.clean;
 if(!chosen&&allowScrollNudge&&mode==='scrolled'){
  const {vh}=viewportBounds();
  const pillH=pill.offsetHeight||44;
  const neededAbove=(pillH+gap+margin)-currentGeom.union.top;
  const belowTop=currentGeom.lineBelow
   ?currentGeom.lineBelow.bottom+PILL_FLIP_CLEARANCE_PX
   :currentGeom.union.bottom+gap+PILL_HANDLE_PX;
  const neededBelow=(belowTop+pillH+margin)-vh;
  const delta=neededAbove>0&&neededAbove<=neededBelow?-neededAbove:(neededBelow>0?neededBelow:0);
  if(delta&&nudgeScrolledContainerForOverlay(delta)){
   const refreshed=getVisibleSelectionGeometry(activeSelectionDoc,activeSelectionContent);
   if(refreshed){
    currentGeom=refreshed;
    placed=place(currentGeom);
    chosen=placed.clean;
   }
  }
 }
 if(!chosen)chosen=placed.fallback;
 if(!chosen){
  const {vw,vh}=viewportBounds();
  const maxW=Math.min(vw*PILL_MAX_WIDTH_VW,PILL_MAX_WIDTH_PX);
  const pillW=Math.min(pill.offsetWidth||280,maxW);
  const pillH=pill.offsetHeight||44;
  const centerX=Math.max(margin,Math.min(vw-pillW-margin,(currentGeom.union.left+currentGeom.union.right)/2-pillW/2));
  const aboveSpace=currentGeom.union.top-margin;
  const belowSpace=(vh-margin)-currentGeom.union.bottom;
  const fallbackY=belowSpace>=aboveSpace
   ?Math.max(margin,Math.min(vh-pillH-margin,currentGeom.union.bottom+gap+PILL_HANDLE_PX))
   :Math.max(margin,Math.min(vh-pillH-margin,currentGeom.union.top-pillH-gap));
  chosen=makeBox(centerX,fallbackY,centerX+pillW,fallbackY+pillH);
 }
 pill.style.left=`${Math.round(chosen.left*100)/100}px`;
 pill.style.top=`${Math.round(chosen.top*100)/100}px`;
 return currentGeom;
}
function positionFootnoteCard(allowScrollNudge=true){
 const margin=10,gap=8;
 footnoteCard.style.maxHeight='';
 const {vw,vh}=viewportBounds();
 const cardW=Math.min(footnoteCard.offsetWidth||300,Math.max(160,vw-margin*2));
 const naturalH=Math.min(footnoteCard.offsetHeight||152,Math.max(96,Math.floor(vh*0.45)));
 const liveGeom=getVisibleSelectionGeometry(activeSelectionDoc,activeSelectionContent);
 const lines=liveGeom?liveGeom.lines:[];
 const pillBox=boxFromDomRect(pill.getBoundingClientRect());
 const obstacles:BoxRect[]=[pillBox,...lines];
 const union=liveGeom?liveGeom.union:pillBox;
 const bandTop=Math.min(pillBox.top,union.top);
 const bandBottom=Math.max(pillBox.bottom,union.bottom);
 const bandLeft=Math.min(pillBox.left,union.left);
 const bandRight=Math.max(pillBox.right,union.right);
 const preferredX=Math.max(margin,Math.min(vw-cardW-margin,(pillBox.left+pillBox.right)/2-cardW/2));
 const inView=(b:BoxRect)=>
  b.left>=margin-0.5&&b.top>=margin-0.5&&b.right<=vw-margin+0.5&&b.bottom<=vh-margin+0.5;
 const disjoint=(b:BoxRect)=>obstacles.every(o=>boxIntersectionArea(b,o)<=0.01);
 const tryBox=(left:number,top:number,height:number):BoxRect|null=>{
  const clampedL=Math.max(margin,Math.min(vw-cardW-margin,left));
  const box=makeBox(clampedL,top,clampedL+cardW,top+height);
  return inView(box)&&disjoint(box)?box:null;
 };
 const tryAtY=(top:number,height:number):BoxRect|null=>{
  for(const x of [preferredX,margin,vw-cardW-margin]){
   const hit=tryBox(x,top,height);
   if(hit)return hit;
  }
  return null;
 };
 // 1. Below both selection lines and pill (fixes P1-02 middle-line occlusion while keeping first-line behavior)
 let placed=tryAtY(bandBottom+gap,naturalH);
 // 2. Flip above both selection lines and pill (last-line / lower viewport selection)
 if(!placed)placed=tryAtY(bandTop-gap-naturalH,naturalH);
 // 3. Beside selection + pill when vertical room is tight on wide viewports
 if(!placed){
  const sideTop=Math.max(margin,Math.min(vh-naturalH-margin,union.top));
  if(bandRight+gap+cardW<=vw-margin)placed=tryBox(bandRight+gap,sideTop,naturalH);
  if(!placed&&bandLeft-gap-cardW>=margin)placed=tryBox(bandLeft-gap-cardW,sideTop,naturalH);
 }
 // 4. Dock below or above with constrained scrollable max-height when full card doesn't fit
 if(!placed){
  const availBelow=Math.floor((vh-margin)-(bandBottom+gap));
  const availAbove=Math.floor((bandTop-gap)-margin);
  const minDockH=72;
  if(Math.max(availBelow,availAbove)>=minDockH){
   if(availBelow>=availAbove){
    footnoteCard.style.maxHeight=`${availBelow}px`;
    const h=Math.min(availBelow,footnoteCard.offsetHeight||availBelow);
    placed=tryAtY(bandBottom+gap,h)||tryAtY(vh-margin-h,h);
   }else{
    footnoteCard.style.maxHeight=`${availAbove}px`;
    const h=Math.min(availAbove,footnoteCard.offsetHeight||availAbove);
    placed=tryAtY(bandTop-gap-h,h)||tryAtY(margin,h);
   }
  }
 }
 // 5. In scrolled mode on cramped viewports (soft keyboard / 200% zoom / long selection),
 //    nudge scroll so active-end stays visible and card docks cleanly without covering any visible line.
 if(!placed&&allowScrollNudge&&mode==='scrolled'&&liveGeom){
  const desiredDock=Math.min(naturalH,Math.max(96,Math.floor(vh*0.36)));
  const targetBottom=vh-margin-desiredDock-gap;
  const delta=liveGeom.union.bottom-targetBottom;
  if(delta>4&&nudgeScrolledContainerForOverlay(delta)){
   const refreshed=getVisibleSelectionGeometry(activeSelectionDoc,activeSelectionContent);
   if(refreshed){
    positionSelectionPill(refreshed,false);
    positionFootnoteCard(false);
    return;
   }
  }
 }
 // 6. Final non-offscreen fallback: use the largest vertical gap inside viewport with capped height
 if(!placed){
  const availBelow=Math.max(0,Math.floor((vh-margin)-(bandBottom+gap)));
  const availAbove=Math.max(0,Math.floor((bandTop-gap)-margin));
  if(availBelow>=availAbove&&availBelow>=48){
   footnoteCard.style.maxHeight=`${availBelow}px`;
   const h=Math.min(availBelow,footnoteCard.offsetHeight||availBelow);
   placed=makeBox(preferredX,bandBottom+gap,preferredX+cardW,bandBottom+gap+h);
  }else if(availAbove>=48){
   footnoteCard.style.maxHeight=`${availAbove}px`;
   const h=Math.min(availAbove,footnoteCard.offsetHeight||availAbove);
   placed=makeBox(preferredX,Math.max(margin,bandTop-gap-h),preferredX+cardW,Math.max(margin,bandTop-gap-h)+h);
  }else{
   const dockH=Math.min(naturalH,Math.max(64,Math.floor(vh*0.35)));
   footnoteCard.style.maxHeight=`${dockH}px`;
   const top=Math.max(margin,vh-margin-dockH);
   placed=makeBox(preferredX,top,preferredX+cardW,top+dockH);
  }
 }
 footnoteCard.style.left=`${Math.round(placed.left*100)/100}px`;
 footnoteCard.style.top=`${Math.round(placed.top*100)/100}px`;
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
// Page-turn settle (DESIGN §6.3 只动位移/透明度, §7.2 逐帧无空白): no displacement, only a 6%
// dissolve held for half of the settle budget, so the whole settle stays <=120ms and <=100ms under
// reduced motion instead of the instant darkening a `transition:none` settle produced. The release
// is a timer rather than a frame callback so a frozen frame clock can never leave the surface dim.
const PAGE_SETTLE_MS=60;
const PAGE_SETTLE_REDUCED_MS=50;
let pageSettleTimer:ReturnType<typeof setTimeout>|undefined;
function triggerPageTransition(){
 const reduced=Boolean(theme?.reduced_motion)||Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches);
 if(pageSettleTimer!==undefined){clearTimeout(pageSettleTimer);pageSettleTimer=undefined;}
 reader.classList.add('page-settling');
 pageSettleTimer=setTimeout(()=>{
  pageSettleTimer=undefined;
  reader.classList.remove('page-settling');
 },reduced?PAGE_SETTLE_REDUCED_MS:PAGE_SETTLE_MS);
}
// Opt-in phase timeline for the open path (window.__glowPhases). Costs one array push per phase.
const phaseLog:{label:string;at:number}[]=[];
let phaseT0=0;
function phase(label:string){
 if(!phaseT0)phaseT0=performance.now();
 phaseLog.push({label,at:+(performance.now()-phaseT0).toFixed(1)});
}
(window as unknown as {__glowPhases?:typeof phaseLog}).__glowPhases=phaseLog;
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
  phase('display:section-loaded');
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
  phase('display:rendition-displayed');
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
// Scroll bookkeeping is split from layout work (DESIGN §6.3, R22 #3): the scroll event itself only
// records that the reader moved, and one frame callback per frame does the layout reads (margin
// markers plus the stable anchor). `anchorCapturePending` also tells manager.counter() that the
// stored anchor is older than the current scroll position.
let scrollFrameRaf=0;
let anchorCapturePending=false;
function flushScrollFrame(){
 const captureAnchor=anchorCapturePending;
 anchorCapturePending=false;
 if(markerSyncRaf){cancelAnimationFrame(markerSyncRaf);markerSyncRaf=0;}
 syncMarginMarkers();
 if(captureAnchor)captureStableAnchorFromViewport();
}
function scheduleScrollFrame(){
 if(scrollFrameRaf||disposed)return;
 scrollFrameRaf=requestAnimationFrame(()=>{
  scrollFrameRaf=0;
  flushScrollFrame();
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
function computeLastReadableSpineIndex():number{
 const items:any[]=book?.spine?.spineItems||[];
 for(let i=items.length-1;i>=0;i--){
  if(items[i]&&items[i].linear!=='no')return i;
 }
 return items.length-1;
}
function isLastReadableContentVisible():boolean{
 if(!rendition||!book||isReaderHidden()||!currentCfi)return false;
 if(lastReadableSpineIdx<0)lastReadableSpineIdx=computeLastReadableSpineIndex();
 if(lastReadableSpineIdx<0)return false;
 const currentIdx=book.spine?.get?.(currentCfi)?.index;
 if(currentIdx!==lastReadableSpineIdx)return false;
 const views:any[]=rendition.manager?.views?.displayed?.()||[];
 const lastView=views.find((v:any)=>v?.section?.index===lastReadableSpineIdx);
 const doc:Document|undefined=lastView?.contents?.document;
 const frameEl=lastView?.iframe as HTMLElement|undefined;
 if(!doc?.body||!frameEl)return false;
 const frameRect=frameEl.getBoundingClientRect();
 if(frameRect.width<=0||frameRect.height<=0)return false;
 const containerRect=reader.getBoundingClientRect();
 if(containerRect.width<=0||containerRect.height<=0)return false;
 // Find last readable text character or image in the last readable spine chapter
 const walker=doc.createTreeWalker(doc.body,NodeFilter.SHOW_TEXT);
 let lastTextNode:Text|null=null;
 let node:Node|null;
 while((node=walker.nextNode())){
  const val=node.nodeValue||'';
  if(/\S/.test(val))lastTextNode=node as Text;
 }
 let lineRect:DOMRect|null=null;
 if(lastTextNode){
  const val=lastTextNode.nodeValue||'';
  let idx=val.length-1;
  while(idx>0&&/\s/.test(val[idx]))idx--;
  try{
   const range=doc.createRange();
   range.setStart(lastTextNode,idx);
   range.setEnd(lastTextNode,Math.min(val.length,idx+1));
   const rects=Array.from(range.getClientRects()).filter(r=>r.width>0||r.height>0);
   lineRect=rects.at(-1)||range.getBoundingClientRect();
  }catch{}
 }
 if(!lineRect||(lineRect.width===0&&lineRect.height===0)){
  const imgs=Array.from(doc.body.querySelectorAll('img')).filter(img=>{
   const r=img.getBoundingClientRect();
   return r.width>0&&r.height>0;
  });
  const lastImg=imgs.at(-1);
  if(lastImg)lineRect=lastImg.getBoundingClientRect();
 }
 if(!lineRect||(lineRect.width===0&&lineRect.height===0))return false;
 const top=frameRect.top+lineRect.top;
 const bottom=frameRect.top+lineRect.bottom;
 const left=frameRect.left+lineRect.left;
 const right=frameRect.left+lineRect.right;
 const vertVisible=bottom>containerRect.top+1&&top<containerRect.bottom-1&&bottom<=containerRect.bottom+8;
 const horizVisible=right>containerRect.left+1&&left<containerRect.right-1&&right<=containerRect.right+8;
 return vertVisible&&horizVisible;
}
function progressFor(cfi:string){
 if(!locationsReady||!book?.locations)return undefined;
 try{
  const value=book.locations.percentageFromCfi(cfi);
  if(!Number.isFinite(value))return undefined;
  const clamped=Math.max(0,Math.min(1,value));
  if(isLastReadableContentVisible())return 1;
  return Math.min(0.99,clamped);
 }catch{return undefined;}
}
function updateProgressBar(progress?:number){
 if(progress===undefined)return;
 const pctNumber=Math.max(0,Math.min(100,progress*100));
 const displayPct=progress>=0.9999?100:Math.min(99,Math.round(pctNumber));
 const pct=`${displayPct}%`;
 document.documentElement.style.setProperty('--progress',`${pctNumber.toFixed(2)}%`);
 // The whole-book percentage lives in exactly one place: the host footer. The reading surface only
 // mirrors it into the edge-invoked focus bar (DESIGN §1.2 / §5.2: no second progress indicator).
 if(zenPct)zenPct.textContent=pct;
}
const CJK_CHARS_PER_MINUTE=300;
const LATIN_WORDS_PER_MINUTE=220;
function estimateReadingMinutes(text:string){
 const cjkRe=/[\u2E80-\u9FFF\uF900-\uFAFF\uFE30-\uFE4F\uFF00-\uFFEF\u3000-\u303F]/g;
 const wordRe=/[A-Za-z0-9\u00C0-\u024F]+(?:['\u2019-][A-Za-z0-9\u00C0-\u024F]+)*/g;
 const cjk=(text.match(cjkRe)||[]).length;
 const words=(text.replace(cjkRe,' ').match(wordRe)||[]).length;
 return cjk/CJK_CHARS_PER_MINUTE+words/LATIN_WORDS_PER_MINUTE;
}
function remainingChapterText():string{
 if(!rendition||!currentCfi)return '';
 const sectionIdx=book?.spine?.get?.(currentCfi)?.index;
 const contents:any[]=rendition.getContents?.()||[];
 const ordered=typeof sectionIdx==='number'
  ?[...contents.filter(item=>item?.sectionIndex===sectionIdx),...contents]
  :contents;
 for(const content of ordered){
  const doc:Document|undefined=content?.document;
  if(!doc?.body)continue;
  const {text}=textNodes(doc);
  if(!text)continue;
  let consumed=0;
  try{
   const pos=content.range(currentCfi);
   if(pos){
    const head=doc.createRange();
    head.selectNodeContents(doc.body);
    head.setEnd(pos.startContainer,pos.startOffset);
    consumed=Math.max(0,Math.min(text.length,head.toString().length));
   }
  }catch{}
  return text.slice(consumed);
 }
 return '';
}
// Chapter remaining time is an on-demand readout inside the edge-invoked focus bottom bar;
// outside focus mode it is emptied and hidden so the reading surface gains no resident item.
function updateChapterRemaining(){
 if(!zenRemaining)return;
 const text=theme?.focus_mode&&rendition&&!isReaderHidden()?remainingChapterText():'';
 if(!text){
  zenRemaining.textContent='';
  zenRemaining.hidden=true;
  return;
 }
 const minutes=estimateReadingMinutes(text);
 zenRemaining.textContent=minutes<1
  ?t('不到 1 分钟','Under 1 min left')
  :t(`本章约 ${Math.round(minutes)} 分钟`,`About ${Math.round(minutes)} min left`);
 zenRemaining.hidden=false;
}
function sendLocation(){
 if(!currentCfi)return;
 locationSeq++;
 const progress=progressFor(currentCfi);
 const chapter=chapterForHref(currentHref);
 updateProgressBar(progress);
 if(zenChapter)zenChapter.textContent=chapter;
 updateChapterRemaining();
 if(rendition){
  for(const content of rendition.getContents())syncFrameTitle(content);
 }
 scheduleMarginMarkersSync();
 send({kind:'location',cfi:currentCfi,chapter,...(progress===undefined?{}:{progress})});
}
function syncIframeCssVars(doc:Document){
 if(!theme)return;
 const dark=isDarkTheme();
 const root=doc.documentElement;
 root.style.colorScheme=dark?'dark':'light';
 root.style.setProperty('--glow-paper',theme.paper);
 root.style.setProperty('--glow-ink',theme.text);
 root.style.setProperty('--glow-accent',theme.accent);
 root.style.setProperty('--glow-font',bodyFontStack());
 root.style.setProperty('--glow-font-size',`${theme.font_size}px`);
 root.style.setProperty('--glow-line-height',`${theme.line_height}`);
 root.style.setProperty('--glow-width',`${theme.width}px`);
 root.dataset.reducedMotion=theme.reduced_motion?'yes':'no';
 root.dataset.bookStyle=theme.book_style?'yes':'no';
 // The chapter's own copy of the paper-grain tile (reader.css owns the only definition) and of the
 // on/off switch, so a theme change can turn the layer off without re-injecting the stylesheet.
 const tile=hostGrainTile();
 if(tile)root.style.setProperty('--glow-grain',tile);
 root.dataset.grain=grainWanted()?'yes':'no';
}
// --- Paper grain (R06 #1 / DESIGN §2.2 v2.6) -------------------------------------------------
// One tile, one place: reader.css owns `:root{--glow-grain}` (a mask, not a colour). The chapter
// iframe gets the same token value copied in, so the host layer and the chapter layer cannot drift.
function hostGrainTile():string{
 try{return getComputedStyle(document.documentElement).getPropertyValue('--glow-grain').trim();}catch{return '';}
}
// 「去材质总开关」同口径（DESIGN §2.2 v2.5）：主题「减少动效」、系统减动、GLOW_EINK、强制颜色，任一
// 为真即整层不画。GLOW_EINK 是宿主环境变量，页面拿不到，这里读它随 WebView 地址带过来的 `?eink=1`
// （桌面壳需在 crates/desktop/src/platform.rs 的地址上追加），并把单色屏 `(monochrome)` 视作同一条开关。
function einkRequested():boolean{
 try{
  const query=new URLSearchParams(location.search);
  for(const key of ['eink','GLOW_EINK']){
   const raw=(query.get(key)||'').trim().toLowerCase();
   if(raw==='1'||raw==='true'||raw==='yes')return true;
  }
 }catch{}
 return Boolean(window.matchMedia?.('(monochrome)').matches);
}
function grainWanted():boolean{
 if(theme?.reduced_motion)return false;
 if(einkRequested())return false;
 if(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)return false;
 if(window.matchMedia?.('(forced-colors: active)').matches)return false;
 // Without a tile the layer would degrade into a flat ink wash over the whole page, so it only
 // switches on when the tile really resolved.
 return hostGrainTile()!=='';
}
function syncGrainAttributes(){
 const root=document.documentElement;
 root.dataset.eink=einkRequested()?'yes':'no';
 root.dataset.grain=grainWanted()?'yes':'no';
}
function syncGrainEverywhere(){
 syncGrainAttributes();
 if(!rendition)return;
 for(const content of rendition.getContents?.()||[]){
  const doc:Document|undefined=content?.document;
  if(doc)syncIframeCssVars(doc);
 }
}
// The grain layer owns `body::before`; a publisher that already decorates it keeps its own
// decoration and simply gets no grain in that chapter (a silent override would drop book art).
function markGrainLayerState(doc:Document){
 const root=doc?.documentElement;
 if(!root||!doc.body)return;
 let taken=false;
 try{
  const content=getComputedStyle(doc.body,'::before').content;
  taken=Boolean(content)&&content!=='none'&&content!=='normal';
 }catch{}
 root.dataset.grainBody=taken?'taken':'free';
}
function styles(){
 const value:Record<string,Record<string,string>>={
  'html':{'background':'var(--glow-paper) !important','scrollbar-color':'color-mix(in oklab, var(--glow-ink) 22%, transparent) var(--glow-paper)','scrollbar-width':'thin'},
  'body':{'color':'var(--glow-ink) !important','background':'var(--glow-paper) !important','font-family':'var(--glow-font) !important','font-size':'var(--glow-font-size) !important','line-height':'var(--glow-line-height) !important','padding':'28px 36px !important','max-width':'min(var(--glow-width), 44em)','margin':'0 auto !important','overflow-wrap':'break-word','text-wrap':'pretty',
   // Typographic discipline (R08): strict line-breaking rules, no punctuation squeezing, no
   // synthetic bold / italic, real kerning. "chws" is switched off explicitly because Chromium
   // applies the font's default chws and LXGW WenKai v1.53x has an out-of-bounds chws bug (#192).
   'line-break':'strict','text-spacing-trim':'space-all','font-synthesis':'none','font-kerning':'normal','font-feature-settings':'"chws" 0'},
  'body *:not(pre):not(code):not(blockquote)':{'color':'var(--glow-ink) !important','background-color':'transparent !important','font-family':'inherit !important'},
  'p':{'line-height':'var(--glow-line-height) !important','margin-bottom':'0.95em !important'},
  'h1':{'font-size':'1.35em !important','font-weight':'500','margin':'1.6em 0 !important'},
  'h2':{'font-size':'1.2em !important'},
  'img':{'max-width':'100% !important','height':'auto !important','break-inside':'avoid'},
  // Element spec pack (R06 #3). One-way override: these declarations beat the publisher's normal
  // rules, while a publisher `!important` on geometry still wins, so nothing here fights the book.
  // Colours and font families keep the existing `!important` level.
  'figure':{'margin-block':'1.6em','break-inside':'avoid'},
  'figcaption':{'font-size':'.82em','line-height':'1.5','margin-block-start':'.5em','margin-inline':'auto','max-inline-size':'34em','text-align':'center','text-wrap':'balance'},
  'a':{'color':'var(--glow-accent) !important'},
  'a:any-link:where(:not(:hover))':{'text-decoration':'none'},
  'code, pre, kbd, samp':{'font-family':'Consolas, "Courier New", monospace !important','color':'var(--glow-ink) !important'},
  // Inline code is the one 4px radius on the reading surface (the 6-8px rule is for paper and
  // containers); block code keeps 6px and scrolls instead of stretching the column.
  'code':{'font-size':'.9em','padding':'0 .2em','border-radius':'4px'},
  'pre':{'overflow-x':'auto','padding':'12px 14px','border-radius':'6px','font-size':'.86em','line-height':'1.55','tab-size':'2','margin-block':'1.2em'},
  'pre code':{'font-size':'inherit','padding':'0','border-radius':'0'},
  'blockquote':{'color':'var(--glow-ink) !important','border-inline-start':'1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent)','padding-inline-start':'2em','margin-block':'1.2em'},
  // Tables keep only 1px / 12% horizontal structure lines. `display:block` turns the table itself
  // into the horizontal scroll container for a wide table (a DOM wrapper would shift CFI node
  // indices); `break-word` is deliberate, `anywhere` collapses the narrowest column to one glyph.
  'table':{'display':'block','max-width':'100%','overflow-x':'auto','border-collapse':'collapse','border':'0','margin-block':'1.4em'},
  'th, td':{'padding':'6px 10px','border':'0','border-block-end':'1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent)','overflow-wrap':'break-word'},
  'sup':{'font-size':'.72em','line-height':'0','vertical-align':'baseline','position':'relative','top':'-.45em','font-weight':'500'},
  'hr':{'border':'0','border-block-start':'1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent)','margin-block':'2em'},
  'ruby':{'ruby-position':'over'},
  'rt':{'font-size':'.5em'},
  '::selection':{'background':'color-mix(in oklab, var(--glow-ink) 12%, transparent)'},
  'html[data-reduced-motion="yes"] *':{'animation':'none !important','transition':'none !important'},
  // Book body style (DESIGN §2.3 / clreq): 2em first-line indent, justified, zero paragraph gap.
  // Every paragraph is indented, the opening one and the one after a heading included, so a
  // section never mixes two indent conventions. Headings, centred paragraphs, block quotes and
  // list items stay flush.
  'html[data-book-style="yes"] p':{'margin':'0 !important','text-indent':'2em','text-align':'justify','text-justify':'inter-character'},
  'html[data-book-style="yes"] :is(h1,h2,h3,h4,h5,h6,li,dt,dd,blockquote,figcaption,td,th,caption,pre)':{'text-indent':'0'},
  'html[data-book-style="yes"] :is(blockquote,li,dd,td,th) p':{'text-indent':'0'},
  'html[data-book-style="yes"] p[data-glow-align="center"]':{'text-indent':'0','text-align':'center'},
  'html[data-book-style="yes"] p[data-glow-align="end"]':{'text-indent':'0','text-align':'end'},
  // Paper grain (R06 #1): the tile is painted on `body::before` with `z-index:-1` inside the
  // isolation context `body` creates for exactly this purpose, so it sits above the chapter's own
  // opaque paper background and below every glyph. `body` itself keeps its paper colour (the
  // chapter's layout and computed styles are untouched); no animation and no transition, so a
  // resting reader paints no frame for the layer (DESIGN §6.3 静止态严格 0 FPS).
  'html[data-grain="yes"] body':{'isolation':'isolate'},
  'html[data-grain="yes"][data-grain-body="free"] body::before':{'content':'""','position':'fixed','inset':'0','z-index':'-1','pointer-events':'none','background-color':'var(--glow-ink)','opacity':'.035','-webkit-mask-image':'var(--glow-grain)','mask-image':'var(--glow-grain)','-webkit-mask-size':'180px 180px','mask-size':'180px 180px','-webkit-mask-repeat':'repeat','mask-repeat':'repeat'},
 };
 return value;
}
function styleText(){
 const base=Object.entries(styles()).map(([selector,declarations])=>`${selector}{${Object.entries(declarations).map(([name,value])=>`${name}:${value}`).join(';')}}`).join('\n');
 const extra=[
  `@supports not (scrollbar-color:auto){html{scrollbar-width:auto}::-webkit-scrollbar{width:10px;height:10px;background:var(--glow-paper) !important}::-webkit-scrollbar-thumb{background:color-mix(in oklab, var(--glow-ink) 22%, transparent) !important;border-radius:999px;border:2px solid var(--glow-paper)}::-webkit-scrollbar-button{display:none;width:0;height:0}}`,
  `@media (prefers-contrast:more){html{scrollbar-width:auto;scrollbar-color:auto}}`,
  // The two media-query halves of the 「去材质总开关」, same specificity as the switch-on rule and
  // later in source order, so they win without an override flag.
  `@media (prefers-reduced-motion:reduce){html[data-grain="yes"][data-grain-body="free"] body::before{display:none}}`,
  `@media (forced-colors:active){html[data-grain="yes"][data-grain-body="free"] body::before{display:none}}`,
  `@media (forced-colors:active){html,body{background:Canvas !important;color:CanvasText !important;scrollbar-width:auto;scrollbar-color:auto}body *:not(pre):not(code):not(blockquote){color:CanvasText !important;background-color:transparent !important}a{color:LinkText !important}}`,
  // Locate pulse: a one-shot ink mark painted through the CSS Custom Highlight API. The alpha is a
  // registered custom property so the mark can step down without touching text or layout; it is
  // never animated per frame (see PULSE_STEP_ALPHAS).
  `@property --glow-pulse-alpha{syntax:'<number>';inherits:true;initial-value:0}`,
  `html[data-glow-pulse="fade"],html[data-glow-pulse="static"]{--glow-pulse-alpha:1}`,
  ...PULSE_STEP_ALPHAS.map((alpha,index)=>`html[data-glow-pulse="fade"][data-glow-pulse-step="${index+1}"]{--glow-pulse-alpha:${alpha}}`),
  `::highlight(${PULSE_HIGHLIGHT}){background-color:color-mix(in oklab,var(--glow-accent) calc(var(--glow-pulse-alpha)*32%),transparent)}`,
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
function readerRegionLabel(){return t('电子书正文','Book content');}
// epub.js' scroll container is neither focusable nor named, so keyboard users could not scroll
// the body text (WCAG 2.1.1 scrollable-region-focusable). The region keeps a stable localized
// name; the per-chapter title stays on the iframe via syncFrameTitle.
function syncReaderContainerA11y(){
 const container=rendition?.manager?.container as HTMLElement|undefined;
 if(!container)return;
 if(container.getAttribute('role')!=='region')container.setAttribute('role','region');
 if(container.getAttribute('tabindex')!=='0')container.setAttribute('tabindex','0');
 const label=readerRegionLabel();
 if(container.getAttribute('aria-label')!==label)container.setAttribute('aria-label',label);
}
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
  footnoteBtn.removeAttribute('aria-describedby');
  if(footnoteMissDesc)footnoteMissDesc.textContent='';
 }else{
  const label=en?'Footnote (not in offline 112-entry glossary)':'注脚（离线词典未收录）';
  const desc=en
   ?'Not in the 112-entry offline glossary. Activate for details, or open Echo to request a footnote after scope confirmation.'
   :'离线 112 条文学词典未收录此词，未联网外发。点击或按回车查看说明，或在页边回响中确认范围后主动请求。';
  footnoteBtn.title=desc;
  footnoteBtn.setAttribute('aria-label',label);
  if(footnoteMissDesc){
   footnoteMissDesc.textContent=desc;
   footnoteBtn.setAttribute('aria-describedby','footnote-miss-desc');
  }
 }
}
function syncSelectionFromDoc(doc:Document,content:any,explicit=false){
 if(draggingSelection)return;
 const selection=doc.getSelection();
 if(explicit||!isDismissedSelection(doc,selection))dismissedSelection=null;
 else return;
 if(!selection?.rangeCount||selection.isCollapsed){activeEndSelectionCfi='';activeSelectionReversed=false;hideEcho();return;}
 const range=selection.getRangeAt(0);
 const text=selection.toString().trim();
 if(!text||text.length>4000){activeEndSelectionCfi='';activeSelectionReversed=false;hideEcho();return;}
 const selMeta=extractSelectionActiveEnd(doc,content,selection);
 activeEndSelectionCfi=selMeta.activeEndCfi||'';
 activeSelectionReversed=selMeta.reversed;
 const geom=getVisibleSelectionGeometry(doc,content);
 if(!geom){activeEndSelectionCfi='';activeSelectionReversed=false;hideEcho();return;}
 selectedText=text;
 selectedCfi=content.cfiFromRange(range);
 if(!activeEndSelectionCfi)activeEndSelectionCfi=selectedCfi;
 activeSelectionDoc=doc;
 activeSelectionContent=content;
 rememberSelectionAnchor();
 activeDictEntry=lookupOfflineFootnote(selectedText);
 updateFootnoteButtonState();
 closeFootnoteCard();
 echo.hidden=false;
 // Set before the bar is measured, so the placement geometry already includes the label width.
 const targets=highlightTargets();
 syncPillScope(targets.length>1&&targets.every(target=>target.cfi)?targets.length:0);
 openSelectionPill();
 positionSelectionPill(geom,true);
 updateStableAnchor(currentCfi,captureLiveSelection());
 send({kind:'selection',text:selectedText,cfi:selectedCfi});
}
function openOfflineFootnoteCard(){
 if(!activeDictEntry)return;
 footnoteCard.dataset.state='hit';
 fnHeadword.textContent=activeDictEntry.headword;
 fnReading.textContent=activeDictEntry.reading;
 fnBrief.textContent=activeDictEntry.brief;
 fnNote.textContent=activeDictEntry.literaryNote;
 showManualPopover(footnoteCard);
 footnoteBtn.setAttribute('aria-expanded','true');
 positionFootnoteCard(true);
}
function openFootnoteMissCard(){
 const en=isEnglish();
 const cleaned=cleanSelection(selectedText).slice(0,24)||selectedText.slice(0,24);
 footnoteCard.dataset.state='miss';
 fnHeadword.textContent=cleaned||(en?'Unindexed term':'未收录词条');
 fnReading.textContent=en?'Not in offline glossary':'离线词典未收录';
 fnBrief.textContent=en
  ?'Not found in the 112-entry offline glossary. Nothing was sent online.'
  :'离线 112 条文学词典未收录此词，未联网外发。';
 fnNote.textContent=en
  ?'Open Echo to request a spoiler-safe footnote after confirming the reading scope.'
  :'如需进一步释义，可点「回响」打开页边纸条，在确认已读范围后主动请求。';
 showManualPopover(footnoteCard);
 footnoteBtn.setAttribute('aria-expanded','true');
 positionFootnoteCard(true);
 announceLive(
  en
   ?`${cleaned||'Selection'} is not in the offline 112-entry glossary. Nothing was sent online; open Echo to request after scope confirmation.`
   :`「${cleaned||'所选词句'}」离线 112 条词典未收录，未联网外发；可在页边回响中确认范围后主动请求。`,
 );
}
function applyLocale(){
 const en=isEnglish();
 document.documentElement.lang=en?'en-US':'zh-CN';
 document.title=en?'Glow · Reader':'微光 · 阅读';
 reader.setAttribute('aria-label',en?'Book content':'电子书正文');
 marginMarkers.setAttribute('aria-label',en?'Highlight margin marks':'页边色标');
 zenBar.setAttribute('aria-label',en?'Focus mode toolbar':'专注模式工具栏');
 zenBottomBar.setAttribute('aria-label',en?'Focus navigation bar':'专注翻页栏');
 pill.setAttribute('aria-label',en?'Selection ink toolbar':'选区微墨条');
 jumpBackBar.setAttribute('aria-label',en?'Jump back':'跳转回退');
 // The visible glyph is "×", so the accessible name has to contain it (WCAG 2.5.3 / axe
 // label-content-name-mismatch, which axe-core 4.14 runs by default with CJK segmentation).
 jumpBackClose.setAttribute('aria-label',en?'× Close jump back bar':'× 关闭回退条');
 jumpBackClose.title=en?'Close jump back bar':'关闭回退条';
 syncJumpBackPin();
 syncReaderContainerA11y();
 hlPalette?.setAttribute('aria-label',en?'Highlight ink colors':'选择划线墨色');
 footnoteCard.setAttribute('aria-label',en?'Offline paper-margin footnote':'离线纸边注脚');
 fnClose.setAttribute('aria-label',en?'× Close footnote':'× 收起注脚');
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
 syncInkPressed();
 const setLabel=(btn:HTMLButtonElement,zh:string,enText:string,zhAria:string,enAria:string)=>{
  const span=btn.querySelector('span');
  if(span)span.textContent=en?enText:zh;
  btn.setAttribute('aria-label',en?enAria:zhAria);
 };
 setLabel(footnoteBtn,'注脚','Footnote','离线纸边注脚','Offline footnote');
 setLabel(echo,'回响','Echo','打开页边回响纸条','Open margin echo slip');
 setLabel(excerptBtn,'摘录','Excerpt','摘录这句为引文','Copy this passage as a quote');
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
 syncTtsBarLabels();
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
 syncGrainAttributes();
 syncModeAttribute();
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
 updateChapterRemaining();
 const mutedInk=mutedInkColor(theme.paper,theme.text,theme.id);
 document.documentElement.style.setProperty('--paper',theme.paper);
 document.documentElement.style.setProperty('--ink',theme.text);
 document.documentElement.style.setProperty('--muted-ink',mutedInk);
 document.documentElement.style.setProperty('--accent',theme.accent);
 document.documentElement.style.setProperty('--font',bodyFontStack());
 document.documentElement.style.setProperty('--size',`${theme.font_size}px`);
 document.documentElement.style.setProperty('--leading',`${theme.line_height}`);
 document.documentElement.style.setProperty('--width',`${theme.width}px`);
 document.documentElement.style.setProperty('--glow-width',`${theme.width}px`);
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
function markBookStyleAlignment(doc:Document){
 const view=doc?.defaultView;
 if(!doc?.body||!view)return;
 for(const el of Array.from(doc.body.querySelectorAll('p'))){
  let align='';
  try{align=view.getComputedStyle(el).textAlign;}catch{}
  const next=align==='center'?'center':(align==='right'||align==='end'?'end':'');
  if(next)el.setAttribute('data-glow-align',next);
  else el.removeAttribute('data-glow-align');
 }
}
// Embedded reading fonts (assets/fonts, served at /fonts/<file> by the desktop shell). They are
// declared under the family names the stacks already use, so a stack that only names
// "LXGW WenKai" still gets Newsreader for Latin. General Punctuation (U+2000-206F) stays with the
// CJK face on purpose: Chinese books need the full-width “” —— … forms.
const EMBEDDED_LATIN_RANGE='U+0000-024F,U+1E00-1EFF';
const EMBEDDED_CJK_RANGE='U+2000-27BF,U+2E00-2EFF,U+3000-30FF,U+3100-312F,U+3200-4DBF,U+4E00-9FFF,U+F900-FAFF,U+FE30-FE4F,U+FF00-FFEF,U+20000-2A6DF';
const EMBEDDED_FONT_FILES=[
 {file:'LXGWWenKaiLite-Regular.ttf',weight:400,latin:false},
 {file:'LXGWWenKaiLite-Medium.ttf',weight:500,latin:false},
 {file:'Newsreader16pt-Regular.ttf',weight:400,latin:true},
 {file:'Newsreader16pt-Medium.ttf',weight:500,latin:true},
] as const;
const EMBEDDED_KAI_FAMILY='LXGW WenKai';
const EMBEDDED_LATIN_FAMILY='Newsreader';
function plainFamily(stack:string|undefined):string{
 return (stack||'').split(',')[0].trim().replace(/^["']|["']$/g,'').toLowerCase();
}
// A font the reader imported (theme.font_url) keeps its own name; if that name collides with the
// embedded family we must not shadow it with our faces.
function embeddedKaiAllowed():boolean{
 return !(theme?.font_url&&plainFamily(theme.font)===EMBEDDED_KAI_FAMILY.toLowerCase());
}
function embeddedFontCss():string{
 const base=document.baseURI;
 const rules:string[]=[];
 for(const f of EMBEDDED_FONT_FILES){
  const url=new URL(`fonts/${f.file}`,base).href;
  const range=f.latin?EMBEDDED_LATIN_RANGE:EMBEDDED_CJK_RANGE;
  const face=(family:string)=>`@font-face{font-family:"${family}";src:url("${url}") format("truetype");font-weight:${f.weight};font-display:swap;unicode-range:${range}}`;
  if(embeddedKaiAllowed())rules.push(face(EMBEDDED_KAI_FAMILY));
  if(f.latin)rules.push(face(EMBEDDED_LATIN_FAMILY));
 }
 return rules.join('\n');
}
function fontFormat(url:string):string{
 return /\.woff2?($|\?)/i.test(url)?'woff2':(/\.otf($|\?)/i.test(url)?'opentype':'truetype');
}
// Body stack: the embedded Newsreader (Latin) + 霞鹜文楷 (CJK) lead, then whatever the host sent.
// A font the reader imported (theme.font_url) stays first, exactly as before.
function bodyFontStack():string{
 const base=theme?.font||'serif';
 if(theme?.font_url)return base;
 return `"${EMBEDDED_LATIN_FAMILY}","${EMBEDDED_KAI_FAMILY}",${base}`;
}
async function syncIframeFont(doc:Document){
 const rules=[embeddedFontCss()];
 if(theme?.font_url){
  rules.push(`@font-face{font-family:"${theme.font}";src:url("${theme.font_url}") format("${fontFormat(theme.font_url)}");font-display:swap}`);
 }
 const css=rules.join('\n');
 let style=doc.querySelector<HTMLStyleElement>('#glow-font');
 if(!style){style=doc.createElement('style');style.id='glow-font';doc.head.append(style);}
 if(style.textContent===css)return;
 style.textContent=css;
 if(!doc.fonts)return;
 // Sample text spans both unicode ranges so both faces of the composite family are fetched.
 const families=[EMBEDDED_LATIN_FAMILY,EMBEDDED_KAI_FAMILY,...(theme?.font_url?[theme.font]:[])];
 const fontLoad=Promise.all(families.map(family=>doc.fonts.load(`${theme?.font_size??19}px "${family}"`,'微光阅读 Glow')));
 try{
  await withTimeout(fontLoad,2500,t('字体','Font'));
 }catch{
  // A font that arrives late (or never) must never block the page: keep the fallback rendering
  // and only re-stabilise the layout if it does show up.
  fontLoad.then(()=>{
   if(!disposed&&rendition&&!relocating&&!isReaderHidden()){
    const c=(rendition.getContents?.()||[]).find((item:any)=>item?.document===doc);
    if(c)stabilizeAfterLateAsset(c);
   }
  }).catch(()=>{});
 }
}
// EPUB ARIA: DPUB roles for `epub:type` (R23 #4). `endnote` is deprecated and stays unmapped, and
// so do the landmark types (bodymatter, frontmatter, backmatter, titlepage, cover), which only
// work with an author-supplied label. An author role is never replaced, and no element is created
// or moved, so CFIs stay exactly as they were.
const EPUB_TYPE_ATTRIBUTE='epub:type';
const EPUB_TYPE_NAMESPACE='http://www.idpf.org/2007/ops';
const DPUB_ROLE_BY_EPUB_TYPE:Record<string,string>={
 abstract:'doc-abstract',
 acknowledgments:'doc-acknowledgments',
 afterword:'doc-afterword',
 appendix:'doc-appendix',
 backlink:'doc-backlink',
 biblioentry:'doc-biblioentry',
 bibliography:'doc-bibliography',
 biblioref:'doc-biblioref',
 chapter:'doc-chapter',
 colophon:'doc-colophon',
 conclusion:'doc-conclusion',
 credit:'doc-credit',
 credits:'doc-credits',
 dedication:'doc-dedication',
 epigraph:'doc-epigraph',
 epilogue:'doc-epilogue',
 errata:'doc-errata',
 example:'doc-example',
 footnote:'doc-footnote',
 foreword:'doc-foreword',
 glossary:'doc-glossary',
 glossref:'doc-glossref',
 index:'doc-index',
 introduction:'doc-introduction',
 noteref:'doc-noteref',
 notice:'doc-notice',
 pagebreak:'doc-pagebreak',
 pagelist:'doc-pagelist',
 part:'doc-part',
 preface:'doc-preface',
 prologue:'doc-prologue',
 pullquote:'doc-pullquote',
 qna:'doc-qna',
 subtitle:'doc-subtitle',
 tip:'doc-tip',
 toc:'doc-toc',
};
function syncContentDocumentA11y(doc:Document){
 const root=doc.documentElement;
 if(!root)return;
 // WCAG 2.2 SC 3.1.1: a chapter without the publisher's own language gets one - the book's declared
 // language, else the reading surface's. An existing lang / xml:lang is never overwritten.
 if(!root.getAttribute('lang')&&!root.getAttribute('xml:lang')){
  const bookLanguage=String(book?.packaging?.metadata?.language||'').trim();
  root.setAttribute('lang',bookLanguage||document.documentElement.lang||'zh-CN');
 }
 if(!doc.body)return;
 for(const el of Array.from(doc.body.querySelectorAll('*'))){
  const raw=el.getAttribute(EPUB_TYPE_ATTRIBUTE)??el.getAttributeNS(EPUB_TYPE_NAMESPACE,'type');
  if(!raw)continue;
  const types=raw.split(/\s+/).filter(Boolean).map(type=>type.toLowerCase());
  if(!el.hasAttribute('role')){
   const role=types.map(type=>DPUB_ROLE_BY_EPUB_TYPE[type]).find(Boolean);
   if(role)el.setAttribute('role',role);
  }
  if(types.includes('pagebreak')&&!el.hasAttribute('aria-label')){
   // The page number is the accessible name. The element keeps its own tag: a page break is never
   // turned into a link.
   const label=(el.textContent||'').replace(/\s+/g,' ').trim()||(el.getAttribute('title')||'').trim();
   if(label)el.setAttribute('aria-label',label.slice(0,64));
  }
 }
}
async function prepareContent(content:any){
 const doc:Document=content.document;
 phase('content:start');
 syncIframeCssVars(doc);
 syncFrameTitle(content);
 syncContentDocumentA11y(doc);
 // Inject CSS-variable stylesheet once per iframe document; subsequent theme/typography updates mutate CSS vars in-place.
 if(doc.documentElement.dataset.glowStyled!=='yes'){
  // Read the publisher's own alignment before our stylesheet exists, so book style can keep
  // centred / right-aligned paragraphs flush instead of forcing them into justified body text.
  markBookStyleAlignment(doc);
  markGrainLayerState(doc);
  content.addStylesheetCss(styleText(),'glow-theme');
  doc.documentElement.dataset.glowStyled='yes';
 }
 await syncIframeFont(doc);
 if(doc.fonts&&!doc.documentElement.dataset.glowFontsReady){
  doc.documentElement.dataset.glowFontsReady='yes';
  doc.fonts.ready.then(()=>{
   if(!disposed&&rendition&&!relocating&&!isReaderHidden())stabilizeAfterLateAsset(content);
  }).catch(()=>{});
  if(typeof doc.fonts.addEventListener==='function'){
   doc.fonts.addEventListener('loadingdone',()=>{
    if(!disposed&&rendition&&!relocating&&!isReaderHidden())stabilizeAfterLateAsset(content);
   });
  }
  try{await withTimeout(doc.fonts.ready,2500,t('字体','Font'));}catch{}
  phase('content:fonts-ready');
 }
 if(doc.documentElement.dataset.glowBound)return;
 doc.documentElement.dataset.glowBound='yes';
 phase('content:bound');
 if(!content.__glowTextHeightPatched&&typeof content.textHeight==='function'){
  content.__glowTextHeightPatched=true;
  const origTextHeight=content.textHeight.bind(content);
  content.textHeight=function(){
   const base=origTextHeight();
   if(mode!=='scrolled')return base;
   const d=this.document;
   const bodyH=Math.max(d?.body?.scrollHeight||0,d?.body?.offsetHeight||0);
   return Math.max(base,bodyH);
  };
 }
 doc.addEventListener('load',(ev)=>{
  const el=ev.target as Element|null;
  if(el&&el.tagName==='IMG'&&!disposed&&rendition&&!relocating&&!isReaderHidden()){
   stabilizeAfterLateAsset(content);
  }
 },true);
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
  if(!relocating&&!anchorPinActive)hideEcho();
  scheduleMarginMarkersSync();
 },{passive:true});
 doc.addEventListener('mouseup',()=>{
  draggingSelection=false;
  scheduleSelection(16);
 });
 doc.addEventListener('touchend',()=>{
  draggingSelection=false;
  scheduleSelection(16);
 },{passive:true});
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
 // "Where am I" must win over the plain Ctrl+K palette shortcut (Thorium's Shift+Ctrl+K).
 if((e.ctrlKey||e.metaKey)&&e.shiftKey&&(e.key.toLowerCase()==='k'||e.code==='KeyK')){e.preventDefault();announceWhereAmI();return;}
 if(e.key==='Escape'){
  // 「正在读」条可见时 Esc 关闭它（停止朗读），不叠加宿主 escape。
  if(ttsBarVisible){
   e.preventDefault();
   sendTtsControl('close');
   hideTtsBar();
   return;
  }
  if(isManualPopoverOpen(footnoteCard)){
   e.preventDefault();
   closeFootnoteCard();
   footnoteBtn.focus();
   return;
  }
  const pillWasOpen=isManualPopoverOpen(pill);
  dismissSelectionForKeyboard();
  hideEcho();
  hideJumpBack();
  send({kind:'escape'});
  if(pillWasOpen)returnFocusToSelection();
  return;
 }
 // Keyboard entry into the micro-ink bar (APG: a documented shortcut from the context).
 if(!e.ctrlKey&&!e.metaKey&&((e.altKey&&!e.shiftKey&&e.key.toLowerCase()==='m')||(e.shiftKey&&!e.altKey&&e.key==='F10'))){
  if(focusSelectionPill()){
   e.preventDefault();
  }
  return;
 }
 // Explicit selection keys: Alt+Shift+arrows, word by word or line by line. Bare arrows are left
 // alone so paginated paging and screen-reader browse mode keep working.
 if(e.altKey&&e.shiftKey&&!e.ctrlKey&&!e.metaKey&&['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(e.key)){
  const direction=(e.key==='ArrowRight'||e.key==='ArrowDown')?1:-1;
  const unit=(e.key==='ArrowLeft'||e.key==='ArrowRight')?'word':'line';
  const eventDoc=(e.target as Node|null)?.ownerDocument||document;
  const target=eventDoc===document?activeContentDoc():{doc:eventDoc,content:contentForDoc(eventDoc)};
  if(target?.doc&&extendSelectionByUnit(target.doc,direction as 1|-1,unit)){
   e.preventDefault();
   dismissedSelection=null;
  }
  return;
 }
 if((e.ctrlKey||e.metaKey)&&(e.key.toLowerCase()==='k'||e.code==='KeyK')){e.preventDefault();hideEcho();send({kind:'palette'});return;}
 if((e.ctrlKey||e.metaKey)&&(e.key.toLowerCase()==='f'||e.code==='KeyF')){e.preventDefault();hideEcho();send({kind:'zen_action',action:'search'});return;}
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
function requestEcho(){
 if(selectedText&&selectedCfi){
  send({kind:'echo',text:selectedText,cfi:selectedCfi});
  dismissSelectionForKeyboard();
  hideEcho();
  returnFocusToSelection();
 }
}
// Formatted quotation for the host's existing `copy` event. Chinese uses 「」 plus 《书名》,
// English uses curly quotes plus a bare title; an unknown book title simply drops the source.
function formatExcerpt(text:string){
 const body=text.trim();
 if(!body)return '';
 const title=theme?.book_title?.trim();
 if(isEnglish())return title?`\u201C${body}\u201D \u2014 ${title}`:`\u201C${body}\u201D`;
 return title?`\u300C${body}\u300D\u2014\u2014 \u300A${title}\u300B`:`\u300C${body}\u300D`;
}
// Context sentences for the excerpt (R25 #10): the quote a reader copies carries the sentence before
// and the sentence after, both taken from the selection's own block so a heading or another paragraph
// is never pulled in. A sentence that would push the quote past the cap is left out instead of being
// cut, and the selection itself is never truncated. The formatting rules above are untouched.
const EXCERPT_MAX_CHARS=300;
const SENTENCE_TERMINATORS=new Set(Array.from('。！？；…!?;'));
const SENTENCE_CLOSERS=new Set(Array.from('”’」』）)"\''));
function sentenceEndAt(text:string,index:number):number{
 const ch=text[index];
 if(!SENTENCE_TERMINATORS.has(ch))return -1;
 // A Latin full stop only ends a sentence before whitespace, a closing mark or the end of the text,
 // so "3.14" does not split a sentence.
 if(ch==='.'&&index+1<text.length&&!/\s/.test(text[index+1])&&!SENTENCE_CLOSERS.has(text[index+1]))return -1;
 let end=index+1;
 while(end<text.length&&SENTENCE_CLOSERS.has(text[end]))end++;
 return end;
}
// The last complete sentence before the selection, with the whitespace that separated it from the
// selection. A fragment of the selection's own sentence is never prepended.
function previousSentenceText(before:string):string{
 let lastEnd=-1;
 let start=0;
 for(let i=0;i<before.length;i++){
  const end=sentenceEndAt(before,i);
  if(end<0)continue;
  start=lastEnd<0?0:lastEnd;
  lastEnd=end;
 }
 if(lastEnd<0)return before;
 const tail=before.slice(lastEnd);
 return before.slice(start,lastEnd)+(/^\s*$/.test(tail)?tail:'');
}
// The first sentence that ends after the selection, whitespace included.
function followingSentenceText(after:string):string{
 for(let i=0;i<after.length;i++){
  const end=sentenceEndAt(after,i);
  if(end>=0)return after.slice(0,end);
 }
 return after;
}
function blockOf(node:Node|null):Element|null{
 const el=node?(node.nodeType===Node.ELEMENT_NODE?(node as Element):node.parentElement):null;
 return el?.closest('p,li,dd,dt,blockquote,td,th,figcaption,h1,h2,h3,h4,h5,h6,div')||null;
}
function excerptBody():string{
 const doc=activeSelectionDoc;
 const selection=doc?.getSelection?.();
 if(!doc||!selection||selection.isCollapsed||!selection.rangeCount)return selectedText;
 const range=selection.getRangeAt(0);
 // `selection.toString()` (not `range.toString()`) is the text the reader sees selected: only it
 // keeps the line break between two paragraphs, so a quote copied across a paragraph boundary
 // still reads as paragraphs instead of one glued run of sentences.
 const raw=selection.toString();
 const selected=raw.trim();
 if(!selected)return '';
 let before='';
 let after='';
 try{
  const startBlock=blockOf(range.startContainer);
  const endBlock=blockOf(range.endContainer);
  if(startBlock){
   const pre=doc.createRange();
   pre.selectNodeContents(startBlock);
   pre.setEnd(range.startContainer,range.startOffset);
   before=pre.toString();
  }
  if(endBlock){
   const post=doc.createRange();
   post.selectNodeContents(endBlock);
   post.setStart(range.endContainer,range.endOffset);
   after=post.toString();
  }
 }catch{
  return selected;
 }
 const room=EXCERPT_MAX_CHARS-selected.length;
 if(room<=0)return selected;
 const previous=previousSentenceText(before);
 const next=followingSentenceText(after);
 let body=raw;
 let used=0;
 if(previous.trim()&&used+previous.trim().length<=room){
  body=previous+body;
  used+=previous.trim().length;
 }
 if(next.trim()&&used+next.trim().length<=room)body=body+next;
 return body;
}
function requestExcerpt(){
 const quote=formatExcerpt(excerptBody());
 if(!quote)return;
 send({kind:'copy',text:quote,...(selectedCfi?{cfi:selectedCfi}:{})});
 announceLive(t('已摘录这句','Excerpt copied'));
 clearIframeSelections();
 hideEcho();
 returnFocusToSelection();
}
// The entries one highlight stroke writes: one per chapter that still holds a live selection,
// deduplicated by range CFI exactly the way requestHighlight() writes them, so the number shown on
// the bar before the click is the number of highlight events that will actually be sent.
function highlightTargets():{text:string;cfi:string}[]{
 const live=collectLiveSelections('all');
 const raw=live.length?live.map(part=>({text:part.text,cfi:part.fullCfi})):[{text:selectedText,cfi:selectedCfi}];
 const seen=new Set<string>();
 const targets:{text:string;cfi:string}[]=[];
 for(const target of raw){
  if(seen.has(target.cfi))continue;
  seen.add(target.cfi);
  targets.push(target);
 }
 return targets;
}
// 「跨 N 章」标签（本地显示）：N 是这一笔实际写出的条数。桥接不新增字段，宿主仍按 range CFI 幂等。
function syncPillScope(count:number){
 if(!pillScope)return;
 if(count>1){
  pillScope.textContent=t(`跨 ${count} 章`,`Across ${count} chapters`);
  pillScope.hidden=false;
  return;
 }
 pillScope.textContent='';
 pillScope.hidden=true;
}
function requestHighlight(color:string|null,openNote:boolean){
 if(!selectedText||!selectedCfi)return;
 // One highlight per chapter that holds a selection. The bridge has no cross-chapter field, so the
 // parts travel as separate highlight events; the write side is idempotent by range CFI (§7.2).
 // Every rendered chapter counts here, not only the ones on screen: a chapter whose selection has
 // been scrolled out of view is still part of the reader's selection, and dropping it would leave
 // only the first chapter highlighted without saying so.
 const targets=highlightTargets();
 // A part without a CFI cannot be written at all: refuse the whole request and say so, never drop
 // it silently and never write a wrong range (DESIGN §4.1).
 if(targets.some(target=>!target.cfi)){
  syncPillScope(0);
  announceLive(t(
   '跨章选区无法整段划线。分章选中后再划线。',
   'This selection crosses chapters and cannot be highlighted at once. Select one chapter at a time.',
  ));
  return;
 }
 const existingIdx=bookHighlights.findIndex(h=>h.cfi===selectedCfi);
 const resolvedColor=color||(existingIdx>=0&&bookHighlights[existingIdx].color)||'amber';
 let written=0;
 for(const target of targets){
  const targetIdx=bookHighlights.findIndex(h=>h.cfi===target.cfi);
  const item:Highlight={id:`local-${Date.now()}-${written}`,cfi:target.cfi,text:target.text,color:resolvedColor};
  if(targetIdx>=0)bookHighlights[targetIdx]={...bookHighlights[targetIdx],color:resolvedColor,text:target.text};
  else bookHighlights.push(item);
  addHighlight(item);
  send({kind:'highlight',text:target.text,cfi:target.cfi,color:resolvedColor,open_note:openNote});
  written++;
 }
 // The label keeps the count this stroke really wrote (the bar closes, the next selection
 // recomputes it), so the local display can never disagree with the events that were sent.
 syncPillScope(written);
 if(color)rememberInk(color);
 if(!openNote){
  announceLive(written>1
   ?t(`已跨 ${written} 章留下划线`,`Highlight saved across ${written} chapters`)
   :t('已留下划线','Highlight saved'));
 }
 clearIframeSelections();
 hideEcho();
 returnFocusToSelection();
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
  // Only bare arrows / Home / End rove; Alt+Shift+arrows belong to text selection.
  if(event.altKey||event.ctrlKey||event.metaKey||event.shiftKey)return;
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
excerptBtn.addEventListener('click',requestExcerpt);
footnoteBtn.addEventListener('click',()=>{
 if(isManualPopoverOpen(footnoteCard)){
  closeFootnoteCard();
  return;
 }
 if(activeDictEntry)openOfflineFootnoteCard();
 else openFootnoteMissCard();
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

function nextFrame(){
 return new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
}
function extractSelectionActiveEnd(doc:Document,content:any,selection:Selection){
 let reversed=false;
 let activeEndCfi='';
 try{
  if(selection.anchorNode&&selection.focusNode){
   if(selection.anchorNode===selection.focusNode){
    reversed=selection.focusOffset<selection.anchorOffset;
   }else{
    const pos=selection.anchorNode.compareDocumentPosition(selection.focusNode);
    reversed=Boolean(pos&Node.DOCUMENT_POSITION_PRECEDING);
   }
   const focusRange=doc.createRange();
   focusRange.setStart(selection.focusNode,selection.focusOffset);
   focusRange.setEnd(selection.focusNode,selection.focusOffset);
   activeEndCfi=content.cfiFromRange(focusRange)||'';
  }
 }catch{}
 return {reversed,activeEndCfi};
}
// Every chapter that currently holds a live selection, in reading order. A browser selection
// cannot span two iframe documents, so a reader who keeps selecting across a chapter boundary ends
// up with one selection per chapter; returning only the first one silently dropped the rest (R07 #1).
// The scope says which of those selections count: `viewport` (the ink bar follows what the reader
// can see), `section` (only the chapter being read, used when a reflow has to restore a selection)
// and `all` (every rendered chapter, used when a highlight is written so that no chapter is dropped
// just because it is scrolled out of view).
type LiveSelectionScope='viewport'|'section'|'all';
function collectLiveSelections(scope:LiveSelectionScope='viewport'):SavedSelection[]{
 if(!rendition)return [];
 const containerRect=reader.getBoundingClientRect();
 const hasViewport=containerRect.width>0&&containerRect.height>0;
 const currentSectionIdx=currentCfi?book?.spine?.get?.(currentCfi)?.index:undefined;
 const parts:SavedSelection[]=[];
 for(const content of rendition.getContents()){
  try{
   const doc:Document=content.document;
   const sel=doc?.getSelection?.();
   if(!sel||sel.isCollapsed||!sel.rangeCount)continue;
   const text=sel.toString().trim();
   if(!text)continue;
   const range=sel.getRangeAt(0);
   if(scope==='section'){
    if(typeof currentSectionIdx==='number'&&content.sectionIndex!==currentSectionIdx)continue;
   }else if(scope==='viewport'&&hasViewport){
    const frameEl=content?.window?.frameElement as HTMLElement|null;
    const frameRect=frameEl?.getBoundingClientRect();
    const focusRect=(sel.focusNode?getFocusPointRect(doc,sel.focusNode,sel.focusOffset):null)||range.getBoundingClientRect();
    if(!frameRect||!focusRect)continue;
    const top=frameRect.top+focusRect.top;
    const bottom=frameRect.top+focusRect.bottom;
    const left=frameRect.left+focusRect.left;
    const right=frameRect.left+focusRect.right;
    if(bottom<=containerRect.top+1||top>=containerRect.bottom-1||right<=containerRect.left+1||left>=containerRect.right-1){
     continue;
    }
   }else if(scope==='viewport'&&typeof currentSectionIdx==='number'&&content.sectionIndex!==currentSectionIdx){
    continue;
   }
   const fullCfi=content.cfiFromRange(range)||'';
   const {reversed,activeEndCfi}=extractSelectionActiveEnd(doc,content,sel);
   parts.push({
    doc,
    content,
    anchorNode:sel.anchorNode!,
    anchorOffset:sel.anchorOffset,
    focusNode:sel.focusNode!,
    focusOffset:sel.focusOffset,
    reversed,
    fullCfi,
    activeEndCfi:activeEndCfi||fullCfi,
    text,
   });
  }catch{}
 }
 parts.sort((a,b)=>(a.content?.sectionIndex??0)-(b.content?.sectionIndex??0));
 return parts;
}
// The selection the reading surface acts on: the chapter the reader touched last while it still
// holds a live selection, otherwise the first one in reading order.
function captureLiveSelection(allowOutOfViewport=false):SavedSelection|null{
 const parts=collectLiveSelections(allowOutOfViewport?'section':'viewport');
 if(!parts.length)return null;
 return (activeSelectionDoc?parts.find(part=>part.doc===activeSelectionDoc):undefined)??parts[0];
}
function restoreLiveSelection(savedSel:SavedSelection|null,repositionPill:boolean,repositionFootnote=false){
 if(!savedSel||!savedSel.anchorNode.isConnected||!savedSel.focusNode.isConnected)return false;
 try{
  const sel=savedSel.doc.getSelection();
  if(!sel)return false;
  if(sel.isCollapsed||sel.anchorNode!==savedSel.anchorNode||sel.focusNode!==savedSel.focusNode||sel.anchorOffset!==savedSel.anchorOffset||sel.focusOffset!==savedSel.focusOffset){
   if(typeof sel.setBaseAndExtent==='function'){
    sel.setBaseAndExtent(savedSel.anchorNode,savedSel.anchorOffset,savedSel.focusNode,savedSel.focusOffset);
   }else{
    const range=savedSel.doc.createRange();
    if(savedSel.reversed){
     range.setStart(savedSel.focusNode,savedSel.focusOffset);
     range.setEnd(savedSel.anchorNode,savedSel.anchorOffset);
    }else{
     range.setStart(savedSel.anchorNode,savedSel.anchorOffset);
     range.setEnd(savedSel.focusNode,savedSel.focusOffset);
    }
    sel.removeAllRanges();
    sel.addRange(range);
   }
  }
  selectedText=savedSel.text;
  selectedCfi=savedSel.fullCfi;
  activeEndSelectionCfi=savedSel.activeEndCfi;
  activeSelectionReversed=savedSel.reversed;
  activeSelectionDoc=savedSel.doc;
  activeSelectionContent=savedSel.content;
  if(repositionPill&&sel.rangeCount>0){
   const geom=getVisibleSelectionGeometry(savedSel.doc,savedSel.content);
   if(geom){
    echo.hidden=false;
    openSelectionPill();
    positionSelectionPill(geom,false);
    if(repositionFootnote&&isManualPopoverOpen(footnoteCard)){
     positionFootnoteCard(false);
    }
   }
  }
  return true;
 }catch{
  return false;
 }
}
function resetBodyLayoutInlineStyles(body:HTMLElement|null|undefined){
 if(!body)return;
 for(const prop of [
  'width','height','overflow-y','overflow-x','margin',
  'padding','padding-top','padding-bottom','padding-left','padding-right',
  'max-width','box-sizing',
  'column-axis','-webkit-column-axis',
  'column-fill','-webkit-column-fill',
  'column-gap','-webkit-column-gap',
  'column-width','-webkit-column-width',
  '-webkit-line-box-contain',
 ]){
  body.style.removeProperty(prop);
 }
}
function expandViewVerticallyIfNeeded(v:any){
 if(!v)return;
 v.expand();
 if(mode==='scrolled'&&v.contents?.document&&v.iframe&&v.element){
  const docH=Math.max(
   v.contents.document.body?.scrollHeight||0,
   v.contents.document.body?.offsetHeight||0,
   v.contents.document.documentElement?.scrollHeight||0
  );
  if(docH>0&&docH>(v._height||0)){
   v.reframe(v._width,docH);
  }
 }
}
function syncScrolledBottomSpacer(){
 const manager=rendition?.manager;
 const container=manager?.container as HTMLElement|undefined;
 if(!manager||!container)return;
 const views:any[]=manager.views?.all?.()||[];
 if(mode!=='scrolled'){
  for(const v of views){
   if(v?.element?.style?.marginBottom)v.element.style.marginBottom='';
  }
  return;
 }
 if(lastReadableSpineIdx<0)lastReadableSpineIdx=computeLastReadableSpineIndex();
 for(const v of views){
  if(!v?.element)continue;
  if(v?.section?.index===lastReadableSpineIdx&&v.displayed){
   const viewH=v.element.getBoundingClientRect?.().height||0;
   const pad=viewH>0?Math.max(0,Math.floor(container.clientHeight-viewH)):0;
   const nextMargin=pad>0?`${pad}px`:'';
   if(v.element.style.marginBottom!==nextMargin){
    v.element.style.marginBottom=nextMargin;
   }
  }else if(v.element.style.marginBottom){
   v.element.style.marginBottom='';
  }
 }
}
function findViewForSection(sectionIndex:number):any{
 const views:any[]=rendition?.manager?.views?.all?.()||[];
 return views.find((v:any)=>v?.displayed&&v?.section?.index===sectionIndex)||views.find((v:any)=>v?.displayed)||null;
}
function getFocusPointRect(doc:Document,node:Node,offset:number):DOMRect|null{
 try{
  const r=doc.createRange();
  if(node.nodeType===Node.TEXT_NODE){
   const len=(node.nodeValue||'').length;
   const start=Math.max(0,Math.min(offset,Math.max(0,len-1)));
   const end=Math.min(len,start+1);
   r.setStart(node,start);
   r.setEnd(node,end);
  }else{
   r.selectNode(node);
  }
  const rects=Array.from(r.getClientRects()).filter(rc=>rc.width>0||rc.height>0);
  return rects[0]||r.getBoundingClientRect();
 }catch{
  return null;
 }
}
function firstVisibleTextAnchorInView(view:any,containerRect:DOMRect):AnchorSnapshot|null{
 const doc:Document|undefined=view?.contents?.document;
 const frameEl=view?.iframe as HTMLElement|undefined;
 if(!doc?.body||!frameEl)return null;
 const frameRect=frameEl.getBoundingClientRect();
 const candidates=doc.body.querySelectorAll('p,h1,h2,h3,h4,blockquote,li');
 for(const el of Array.from(candidates)){
  const txt=(el.textContent||'').trim();
  if(!txt)continue;
  const r=el.getBoundingClientRect();
  if(r.width===0&&r.height===0)continue;
  const relTop=frameRect.top+r.top-containerRect.top;
  const relBottom=frameRect.top+r.bottom-containerRect.top;
  const relLeft=frameRect.left+r.left-containerRect.left;
  const relRight=frameRect.left+r.right-containerRect.left;
  if(relBottom>2&&relTop<containerRect.height-2&&relRight>2&&relLeft<containerRect.width-2){
   // Refine to the first visible character inside tall paragraphs
   let cfi='';
   let pinTop=relTop;
   let pinLeft=relLeft;
   try{
    const walker=doc.createTreeWalker(el,NodeFilter.SHOW_TEXT);
    let tn:Node|null;
    while((tn=walker.nextNode())){
     const v=tn.nodeValue||'';
     if(!/\S/.test(v))continue;
     const tr=doc.createRange();
     tr.selectNodeContents(tn);
     const trRect=tr.getBoundingClientRect();
     const tBottom=frameRect.top+trRect.bottom-containerRect.top;
     const tRight=frameRect.left+trRect.right-containerRect.left;
     if(tBottom<=2||tRight<=2)continue;
     // Binary search first visible character offset within this text node
     let lo=0, hi=v.length-1, best=0;
     while(lo<=hi){
      const mid=(lo+hi)>>1;
      const cr=doc.createRange();
      cr.setStart(tn,mid);
      cr.setEnd(tn,Math.min(v.length,mid+1));
      const rc=cr.getBoundingClientRect();
      const cTop=frameRect.top+rc.top-containerRect.top;
      const cBottom=frameRect.top+rc.bottom-containerRect.top;
      const cLeft=frameRect.left+rc.left-containerRect.left;
      const cRight=frameRect.left+rc.right-containerRect.left;
      const before=mode==='paginated'?(cRight<=2):(cBottom<=2);
      if(before){lo=mid+1;}
      else{best=mid;pinTop=cTop;pinLeft=cLeft;hi=mid-1;}
     }
     const anchorRange=doc.createRange();
     anchorRange.setStart(tn,best);
     anchorRange.setEnd(tn,best);
     cfi=view.contents.cfiFromRange(anchorRange)||'';
     break;
    }
    if(!cfi)cfi=view.contents.cfiFromNode(el)||'';
   }catch{}
   const chapterPrefix=cfi?cfi.split('!')[0]:(view.section?.cfiBase?`epubcfi(${view.section.cfiBase}`:'');
   return {
    sectionIndex:view.section.index,
    chapterPrefix,
    cfi:cfi||currentCfi,
    anchorEl:el,
    relTop:Math.max(0,Math.min(containerRect.height-24,pinTop)),
    relLeft:Math.max(0,Math.min(containerRect.width-24,pinLeft)),
    excerpt:txt.slice(0,48),
   };
  }
 }
 const firstEl=doc.body.firstElementChild||doc.body;
 const chapterPrefix=view.section?.cfiBase?`epubcfi(${view.section.cfiBase}`:'';
 return {
  sectionIndex:view.section.index,
  chapterPrefix,
  cfi:currentCfi,
  anchorEl:firstEl,
  relTop:0,
  relLeft:0,
  excerpt:(firstEl?.textContent||'').trim().slice(0,48),
 };
}
function captureAnchorSnapshot(savedCfi?:string,savedSel?:SavedSelection|null):AnchorSnapshot|null{
 if(!rendition||!book)return null;
 const container=rendition.manager?.container as HTMLElement|undefined;
 if(!container)return null;
 const containerRect=container.getBoundingClientRect();
 const sel=savedSel!==undefined?savedSel:captureLiveSelection();
 if(sel&&sel.focusNode.isConnected){
  const frameRect=(sel.content?.window?.frameElement as HTMLElement|null)?.getBoundingClientRect();
  const focusRect=getFocusPointRect(sel.doc,sel.focusNode,sel.focusOffset);
  if(frameRect&&focusRect){
   const el=sel.focusNode.nodeType===Node.ELEMENT_NODE?(sel.focusNode as Element):sel.focusNode.parentElement;
   const cfi=sel.activeEndCfi||sel.fullCfi||savedCfi||currentCfi;
   return {
    sectionIndex:sel.content.sectionIndex,
    chapterPrefix:cfi?cfi.split('!')[0]:'',
    cfi,
    activeEndCfi:sel.activeEndCfi,
    anchorEl:el,
    relTop:Math.max(0,Math.min(Math.max(0,containerRect.height-24),frameRect.top+focusRect.top-containerRect.top)),
    relLeft:Math.max(0,Math.min(Math.max(0,containerRect.width-24),frameRect.left+focusRect.left-containerRect.left)),
    excerpt:sel.text.slice(0,48),
   };
  }
 }
 const refCfi=savedCfi||currentCfi;
 const targetIdx=refCfi?book.spine?.get?.(refCfi)?.index:undefined;
 const targetView=typeof targetIdx==='number'?findViewForSection(targetIdx):findViewForSection(-1);
 if(refCfi&&targetView?.contents?.document){
  try{
   const range=targetView.contents.range(refCfi);
   const node=range?.startContainer;
   const el=node?(node.nodeType===Node.ELEMENT_NODE?(node as Element):node.parentElement):null;
   const frameRect=(targetView.iframe as HTMLElement|undefined)?.getBoundingClientRect();
   if(el&&frameRect){
    const rc=getFocusPointRect(targetView.contents.document,node,range.startOffset)||el.getBoundingClientRect();
    const relTop=frameRect.top+rc.top-containerRect.top;
    const relBottom=frameRect.top+rc.bottom-containerRect.top;
    const relLeft=frameRect.left+rc.left-containerRect.left;
    const relRight=frameRect.left+rc.right-containerRect.left;
    const visible=mode==='paginated'
     ?(relRight>2&&relLeft<containerRect.width-2)
     :(relBottom>2&&relTop<containerRect.height-2);
    if(visible){
     return {
      sectionIndex:targetView.section.index,
      chapterPrefix:refCfi.split('!')[0]||'',
      cfi:refCfi,
      anchorEl:el,
      relTop:Math.max(0,Math.min(Math.max(0,containerRect.height-24),relTop)),
      relLeft:Math.max(0,Math.min(Math.max(0,containerRect.width-24),relLeft)),
      excerpt:(el.textContent||'').trim().slice(0,48),
     };
    }
   }
  }catch{}
 }
 if(targetView){
  const vis=firstVisibleTextAnchorInView(targetView,containerRect);
  if(vis)return vis;
 }
 return null;
}
function anchorRectInView(anchor:AnchorSnapshot,view:any):DOMRect|null{
 const doc:Document|undefined=view?.contents?.document;
 if(!doc)return null;
 const probeCfi=anchor.activeEndCfi||anchor.cfi;
 if(probeCfi){
  try{
   const range=view.contents.range(probeCfi);
   if(range){
    const rc=getFocusPointRect(doc,range.startContainer,range.startOffset);
    if(rc&&(rc.width>0||rc.height>0))return rc;
   }
  }catch{}
 }
 if(anchor.anchorEl&&anchor.anchorEl.isConnected&&anchor.anchorEl.ownerDocument===doc){
  const rc=anchor.anchorEl.getBoundingClientRect();
  if(rc.width>0||rc.height>0)return rc;
 }
 if(probeCfi){
  const anchorId=[...probeCfi.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]).find(id=>/^p\d+$/.test(id))||'';
  if(anchorId){
   const el=doc.getElementById(anchorId);
   if(el){
    const rc=el.getBoundingClientRect();
    if(rc.width>0||rc.height>0)return rc;
   }
  }
 }
 const fallback=doc.body?.firstElementChild||doc.body;
 return fallback?fallback.getBoundingClientRect():null;
}
function buildCfiAnchor(refCfi:string,fallbackRelTop=0,fallbackRelLeft=0):AnchorSnapshot|null{
 if(!rendition||!book||!refCfi)return null;
 const targetIdx=book.spine?.get?.(refCfi)?.index;
 if(typeof targetIdx!=='number')return null;
 const targetView=findViewForSection(targetIdx);
 if(!targetView?.contents?.document)return null;
 let el:Element|null=null;
 try{
  const range=targetView.contents.range(refCfi);
  const node=range?.startContainer;
  el=node?(node.nodeType===Node.ELEMENT_NODE?(node as Element):node.parentElement):null;
 }catch{}
 return {
  sectionIndex:targetView.section.index,
  chapterPrefix:refCfi.split('!')[0]||'',
  cfi:refCfi,
  anchorEl:el,
  relTop:fallbackRelTop,
  relLeft:fallbackRelLeft,
  excerpt:(el?.textContent||'').trim().slice(0,48),
 };
}
function updateStableAnchor(savedCfi?:string,savedSel?:SavedSelection|null){
 if(!rendition||!book||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden())return;
 const snap=captureAnchorSnapshot(savedCfi??currentCfi,savedSel);
 if(snap)lastStableAnchor=snap;
}
function captureStableAnchorFromViewport(){
 if(!rendition||!book||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden())return;
 const container=rendition.manager?.container as HTMLElement|undefined;
 if(!container)return;
 const containerRect=container.getBoundingClientRect();
 if(containerRect.width<=0||containerRect.height<=0)return;
 const sel=captureLiveSelection();
 if(sel){
  const snap=captureAnchorSnapshot(currentCfi,sel);
  if(snap){lastStableAnchor=snap;return;}
 }
 const views:any[]=rendition.manager?.views?.displayed?.()||[];
 let visibleView:any=null;
 for(const v of views){
  const fr=(v?.iframe as HTMLElement|undefined)?.getBoundingClientRect();
  if(!fr||fr.width<=0||fr.height<=0)continue;
  if(fr.bottom>containerRect.top+2&&fr.top<containerRect.bottom-2&&fr.right>containerRect.left+2&&fr.left<containerRect.right-2){
   visibleView=v;
   break;
  }
 }
 if(visibleView){
  const vis=firstVisibleTextAnchorInView(visibleView,containerRect);
  if(vis){lastStableAnchor=vis;return;}
 }
 const snap=captureAnchorSnapshot(currentCfi,null);
 if(snap)lastStableAnchor=snap;
}
function resolvePreShiftAnchor():AnchorSnapshot|null{
 if(!rendition||!book)return null;
 const currentIdx=currentCfi?book.spine?.get?.(currentCfi)?.index:undefined;
 if(lastStableAnchor){
  const sameSection=typeof currentIdx!=='number'||lastStableAnchor.sectionIndex===currentIdx;
  const hasUsableTarget=Boolean(lastStableAnchor.cfi||lastStableAnchor.activeEndCfi||(lastStableAnchor.anchorEl&&lastStableAnchor.anchorEl.isConnected));
  if(sameSection&&hasUsableTarget)return lastStableAnchor;
 }
 if(currentCfi){
  const cfiAnchor=buildCfiAnchor(currentCfi,0,0);
  if(cfiAnchor)return cfiAnchor;
 }
 return lastStableAnchor;
}
function restoreAnchorPosition(anchor:AnchorSnapshot|null):boolean{
 if(!anchor||!rendition?.manager)return false;
 const manager=rendition.manager;
 const container=manager.container as HTMLElement|undefined;
 if(!container)return false;
 const view=findViewForSection(anchor.sectionIndex);
 if(!view||!view.iframe)return false;
 const containerRect=container.getBoundingClientRect();
 const frameRect=(view.iframe as HTMLElement).getBoundingClientRect();
 const localRect=anchorRectInView(anchor,view);
 if(!localRect)return false;
 if(mode==='paginated'){
  container.scrollTop=0;
  const delta=Math.max(1,manager.layout?.delta||containerRect.width||reader.clientWidth);
  const absLeft=container.scrollLeft+(frameRect.left-containerRect.left)+localRect.left;
  let pageLeft=Math.max(0,Math.floor(Math.max(0,absLeft)/delta)*delta);
  const maxScrollLeft=Math.max(0,container.scrollWidth-delta);
  if(pageLeft>maxScrollLeft)pageLeft=Math.max(0,Math.floor(maxScrollLeft/delta)*delta);
  const prevLeft=container.scrollLeft;
  if(Math.abs(pageLeft-prevLeft)>=1){
   manager.ignore=true;
   container.scrollLeft=pageLeft;
   if(Math.abs(container.scrollLeft-prevLeft)<0.5){
    manager.ignore=false;
   }else{
    lastProgrammaticScroll={top:container.scrollTop,left:container.scrollLeft,at:performance.now()};
   }
  }
  manager.scrollLeft=container.scrollLeft;
  return true;
 }
 container.scrollLeft=0;
 const maxRelTop=Math.max(12,containerRect.height-Math.max(48,(localRect.height||24)+24));
 const desiredRelTop=Math.max(0,Math.min(maxRelTop,anchor.relTop));
 const currentRelTop=(frameRect.top+localRect.top)-containerRect.top;
 const viewAbsTop=container.scrollTop+(frameRect.top-containerRect.top);
 let nextScrollTop=Math.max(0,container.scrollTop+(currentRelTop-desiredRelTop));
 // Clamp within the target section so a subpixel hairline of the previous chapter never hijacks visible()[0]
 if(nextScrollTop<viewAbsTop&&viewAbsTop>0){
  nextScrollTop=Math.ceil(viewAbsTop)+1;
 }else if(viewAbsTop>0&&Math.abs(nextScrollTop-viewAbsTop)<2){
  nextScrollTop=Math.ceil(viewAbsTop)+1;
 }
 const prevTop=container.scrollTop;
 if(Math.abs(nextScrollTop-prevTop)>=1){
  manager.ignore=true;
  container.scrollTop=nextScrollTop;
  if(Math.abs(container.scrollTop-prevTop)<0.5){
   manager.ignore=false;
  }else{
   lastProgrammaticScroll={top:container.scrollTop,left:container.scrollLeft,at:performance.now()};
  }
 }
 manager.scrollTop=container.scrollTop;
 return true;
}
function stabilizeAfterLateAsset(content:any){
 if(!rendition?.manager||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden())return;
 const views:any[]=rendition.manager.views?.displayed?.()||[];
 const target=views.find((v:any)=>v?.contents===content);
 if(!target)return;
 const container=rendition.manager.container as HTMLElement|undefined;
 const beforeScrollTop=container?.scrollTop||0;
 const beforeScrollLeft=container?.scrollLeft||0;
 const beforeW=target._width||0;
 const beforeH=target._height||0;
 // Preserve the pre-shift stable anchor (never re-capture after the late asset already shifted DOM layout)
 const anchor=resolvePreShiftAnchor();
 const hadOpenPill=isManualPopoverOpen(pill);
 const startUserScrollSeq=userScrollSeq;
 anchorPinActive=true;
 activePinnedAnchor=anchor;
 try{
  if(mode==='scrolled'){
   expandViewVerticallyIfNeeded(target);
  }else{
   if(target.contents?.document&&rendition.manager.layout){
    rendition.manager.layout.format(target.contents,target.section,'horizontal');
   }
   target.expand();
  }
  syncScrolledBottomSpacer();
  if(anchor)restoreAnchorPosition(anchor);
  target.pane?.render?.();
  if(hadOpenPill){
   const selAfter=captureLiveSelection();
   if(selAfter)restoreLiveSelection(selAfter,true);
   // 字体 / 图片晚到之后选区行会移位：药丸已重新定位，注释卡也要跟着重新避让，
   // 否则开着的卡片会压住已经移动过的选区行。
   if(isManualPopoverOpen(footnoteCard))positionFootnoteCard(false);
  }
 }finally{
  activePinnedAnchor=null;
  anchorPinActive=false;
 }
 scheduleMarginMarkersSync();
 const afterScrollTop=container?.scrollTop||0;
 const afterScrollLeft=container?.scrollLeft||0;
 const changed=Math.abs(afterScrollTop-beforeScrollTop)>1
  ||Math.abs(afterScrollLeft-beforeScrollLeft)>1
  ||(target._width||0)!==beforeW
  ||(target._height||0)!==beforeH;
 if(changed&&anchor&&currentCfi){
  void nextFrame().then(()=>{
   if(disposed||!rendition?.manager||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden())return;
   if(userScrollSeq!==startUserScrollSeq)return;
   anchorPinActive=true;
   activePinnedAnchor=anchor;
   try{
    if(mode==='scrolled'){
     expandViewVerticallyIfNeeded(target);
    }else{
     target.expand();
    }
    syncScrolledBottomSpacer();
    restoreAnchorPosition(anchor);
    target.pane?.render?.();
   }finally{
    activePinnedAnchor=null;
    anchorPinActive=false;
   }
   scheduleMarginMarkersSync();
   void captureLocation(true);
  });
 }
}
function recordLocationMeta(location:any){
 if(!location?.start?.cfi)return false;
 currentCfi=location.start.cfi;
 currentEndCfi=location.end?.cfi||currentCfi;
 currentHref=location.start.href||currentHref;
 displayedPage=Number(location.start?.displayed?.page||0);
 displayedTotal=Number(location.start?.displayed?.total||0);
 return true;
}
function inPlaceResizeManager(manager:any,width?:number,height?:number){
 if(!manager?.stage)return;
 const w=width||reader.clientWidth;
 const h=height||reader.clientHeight;
 if(w<=0||h<=0)return;
 const stageSize=manager.stage.size(w,h);
 manager._stageSize=stageSize;
 manager._bounds=manager.bounds();
 manager.viewSettings.width=stageSize.width;
 manager.viewSettings.height=stageSize.height;
 manager.updateLayout();
}
function patchViewManager(manager:any){
 if(!manager||manager.__glowPatched)return;
 manager.__glowPatched=true;
 const ContinuousProto=Object.getPrototypeOf(manager);
 const DefaultProto=Object.getPrototypeOf(ContinuousProto);
 if(rendition?.settings){
  rendition.settings.manager=mode==='paginated'?'default':'continuous';
 }
 manager.name=mode==='paginated'?'default':'continuous';
 manager.onResized=()=>{};
 // Horizontal scrolling is only used programmatically for paged columns. Leaving
 // overflow-x:auto on the continuous stage makes WebView2 reserve a permanent
 // horizontal scrollbar under the prose; hide it without blocking scrollLeft.
 const stageContainer=manager.container as HTMLElement|undefined;
 if(stageContainer){ stageContainer.style.overflowX='hidden'; }
 if(manager.stage?.resizeFunc){
  window.removeEventListener('resize',manager.stage.resizeFunc,false);
 }
 manager.resize=function(w:any,h:any){
  inPlaceResizeManager(this,w,h);
 };
 manager.isVisible=function(view:any,offsetPrev:number,offsetNext:number,_container:any){
  const position=view.position();
  const container=_container||this.bounds();
  if(this.settings.axis==='horizontal'){
   return position.right>container.left+2-offsetPrev&&position.left<container.right-2+offsetNext;
  }
  if(this.settings.axis==='vertical'){
   return position.bottom>container.top+2-offsetPrev&&position.top<container.bottom-2+offsetNext;
  }
  return false;
 };
 manager.counter=function(bounds:any){
  if(mode==='paginated')return;
  const container=this.container as HTMLElement|undefined;
  if(activePinnedAnchor){
   syncScrolledBottomSpacer();
   restoreAnchorPosition(activePinnedAnchor);
   return;
  }
  if(anchorPinActive||relocating)return;
  // The reader scrolled after the last anchor capture, so lastStableAnchor is older than the
  // current position: epub.js' own delta compensation keeps a prepended chapter from shifting the
  // viewport, and the pending frame callback re-captures the anchor afterwards.
  if(!pendingReflow&&!pendingModeRemount&&lastStableAnchor&&!anchorCapturePending){
   syncScrolledBottomSpacer();
   if(restoreAnchorPosition(lastStableAnchor))return;
  }
  ContinuousProto.counter.call(this,bounds);
  if(container){
   lastProgrammaticScroll={top:container.scrollTop,left:container.scrollLeft,at:performance.now()};
  }
 };
 manager.moveTo=function(offset:any,width:any){
  if(mode==='paginated'){
   DefaultProto.moveTo.call(this,offset,width);
   return;
  }
  ContinuousProto.moveTo.call(this,offset,width);
 };
 manager.trim=function(){
  return Promise.resolve();
 };
 manager.update=function(_offset?:number){
  if(mode==='paginated')return Promise.resolve();
  const container=this.bounds();
  const views=this.views.all();
  const offset=typeof _offset!=='undefined'?_offset:(this.settings.offset||500);
  const promises:Promise<unknown>[]=[];
  for(let i=0;i<views.length;i++){
   const view=views[i];
   const visible=this.isVisible(view,offset,offset,container);
   if(visible){
    if(!view.displayed){
     const p=view.display(this.request).then((v:any)=>{
      v.show();
      if(v?.contents?.document){
       syncIframeCssVars(v.contents.document);
       expandViewVerticallyIfNeeded(v);
      }
     },()=>{view.hide();});
     promises.push(p);
    }else{
     view.show();
    }
   }
  }
  return promises.length?Promise.all(promises).then(()=>undefined):Promise.resolve();
 };
 manager.check=function(offsetLeft?:number,offsetTop?:number){
  if(mode==='paginated')return Promise.resolve(false);
  this._bounds=this.bounds();
  if(!this.settings.fullsize&&this.container){
   this.scrollTop=this.container.scrollTop;
   this.scrollLeft=this.container.scrollLeft;
  }
  return ContinuousProto.check.call(this,offsetLeft,offsetTop);
 };
 manager.fill=function(full?:any){
  if(mode==='paginated')return Promise.resolve();
  return ContinuousProto.fill.call(this,full);
 };
 manager.scrolled=function(){
  if(mode==='paginated'){
   clearTimeout(this.afterScrolled);
   this.afterScrolled=setTimeout(()=>{
    this.emit('scrolled',{top:this.scrollTop,left:this.scrollLeft});
   },20);
   return;
  }
  ContinuousProto.scrolled.call(this);
 };
 // ContinuousViewManager overrides append/prepend as synchronous DOM-only helpers
 // (DefaultViewManager's versions return view.display(...) promises). Calling
 // DefaultProto.next/prev across a chapter boundary therefore hits
 // `this.append(...).then is not a function`, clears every iframe and leaves a blank
 // page. Dispatch the view lifecycle methods to the matching manager as well.
 manager.append=function(section:any,forceRight?:boolean){
  if(mode==='paginated')return DefaultProto.append.call(this,section,forceRight);
  return ContinuousProto.append.call(this,section,forceRight);
 };
 manager.prepend=function(section:any,forceRight?:boolean){
  if(mode==='paginated')return DefaultProto.prepend.call(this,section,forceRight);
  return ContinuousProto.prepend.call(this,section,forceRight);
 };
 manager.next=function(){
  if(mode==='paginated')return DefaultProto.next.call(this);
  return ContinuousProto.next.call(this);
 };
 manager.prev=function(){
  if(mode==='paginated')return DefaultProto.prev.call(this);
  return ContinuousProto.prev.call(this);
 };
 manager.display=function(section:any,target:any){
  if(mode==='paginated'){
   return DefaultProto.display.call(this,section,target);
  }
  const prevPin=anchorPinActive;
  const prevAnchor=activePinnedAnchor;
  anchorPinActive=true;
  return DefaultProto.display.call(this,section,target).then(async()=>{
   if(this.container)this.container.style.overflowAnchor='none';
   const displayedView=this.views?.find?.(section);
   if(displayedView?.contents?.document){
    await prepareContent(displayedView.contents);
    expandViewVerticallyIfNeeded(displayedView);
   }
   const targetCfi=typeof target==='string'&&target.startsWith('epubcfi(')?target:'';
   const hashIdx=typeof target==='string'?target.indexOf('#'):-1;
   const hashId=hashIdx>=0?target.slice(hashIdx+1):'';
   const hashEl=hashId?displayedView?.contents?.document?.getElementById?.(hashId):null;
   const targetAnchor:AnchorSnapshot={
    sectionIndex:section.index,
    chapterPrefix:section.cfiBase?`epubcfi(${section.cfiBase}`:'',
    cfi:targetCfi,
    anchorEl:hashEl||displayedView?.contents?.document?.body?.firstElementChild||null,
    relTop:0,
    relLeft:0,
    excerpt:'',
   };
   activePinnedAnchor=targetAnchor;
   const restoreQueue=expediteSetup(this.q);
   try{await ContinuousProto.fill.call(this);}finally{restoreQueue?.();}
   for(const v of (this.views?.displayed?.()||[])){
    if(v?.contents?.document){
     await prepareContent(v.contents);
     expandViewVerticallyIfNeeded(v);
    }
   }
   syncScrolledBottomSpacer();
   restoreAnchorPosition(targetAnchor);
   await nextFrame();
   for(const v of (this.views?.displayed?.()||[])){
    if(v?.contents?.document)expandViewVerticallyIfNeeded(v);
   }
   syncScrolledBottomSpacer();
   restoreAnchorPosition(targetAnchor);
   await nextFrame();
   syncScrolledBottomSpacer();
   restoreAnchorPosition(targetAnchor);
   lastStableAnchor=targetAnchor;
  }).finally(()=>{
   activePinnedAnchor=prevAnchor;
   anchorPinActive=prevPin;
  });
 };
}
// epub.js queues book.opened, start, attachTo and display on separate RAFs.
// Keep promise ordering, but drain setup work before the next paint. The explicit
// frame boundaries in display() still stabilize fonts, layout and the CFI.
function expediteSetup(queue:any){
 if(!queue||typeof queue.tick!=='function')return;
 const tick=queue.tick;
 queue.tick=(run:()=>void)=>queueMicrotask(run);
 return ()=>{queue.tick=tick;};
}
function mountRendition(){
 if(!book)return;
 appliedHighlights.clear();
 marginMarkers.replaceChildren();
 clearTimeout(resizeTimer);
 lastObservedW=reader.clientWidth;
 lastObservedH=reader.clientHeight;
 rendition=book.renderTo(reader,{width:'100%',height:'100%',flow:mode==='paginated'?'paginated':'scrolled-doc',manager:'continuous',spread:'none',allowScriptedContent:false});
 const mounted=rendition;
 const restoreQueue=expediteSetup(mounted.q);
 mounted.once('attached',()=>restoreQueue?.());
 rendition.hooks.content.register(prepareContent);
 rendition.on('attached',()=>{
  if(rendition?.manager){
   patchViewManager(rendition.manager);
   if(rendition.manager.stage?.resizeFunc){
    window.removeEventListener('resize',rendition.manager.stage.resizeFunc,false);
   }
  }
  syncReaderContainerA11y();
 });
 rendition.on('relocated',(location:any)=>{if(relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden())return;if(recordLocationMeta(location)){updateStableAnchor(currentCfi);sendLocation();}});
 rendition.on('rendered',()=>{
  const container=rendition?.manager?.container as HTMLElement|undefined;
  if(container&&!container.dataset.glowScrollBound){
   container.dataset.glowScrollBound='yes';
   container.style.overflowAnchor='none';
   container.addEventListener('scroll',()=>{
    if(!relocating&&!anchorPinActive){
     const isProgEcho=Boolean(
      lastProgrammaticScroll
      &&Math.abs(container.scrollTop-lastProgrammaticScroll.top)<=2
      &&Math.abs(container.scrollLeft-lastProgrammaticScroll.left)<=2
      &&(performance.now()-lastProgrammaticScroll.at)<250
     );
     if(!isProgEcho){
      lastProgrammaticScroll=null;
      userScrollSeq++;
      anchorCapturePending=true;
      if(isManualPopoverOpen(pill)||!echo.hidden)hideEcho();
     }
    }
    scheduleScrollFrame();
    scheduleScrollSettleCapture();
   },{passive:true});
  }
  scheduleMarginMarkersSync();
  syncReaderContainerA11y();
 });
 rendition.started.then(()=>{
  if(rendition?.manager)patchViewManager(rendition.manager);
 }).catch(()=>{});
 applyHighlights(bookHighlights);
}
async function open(cmd:Extract<Command,{kind:'open'}>){
 phaseLog.length=0;phaseT0=0;phase('open:start');
 readerFailed=false;pendingReflow=false;pendingModeRemount=false;pendingLocationSync=false;anchorPinActive=false;pendingResizeAfterReflow=false;queuedConfigure=null;savedHiddenAnchor=null;lastStableState=null;lastStableAnchor=null;lastProgrammaticScroll=null;userScrollSeq++;lastReadableSpineIdx=-1;activeEndSelectionCfi='';activeSelectionReversed=false;
 const own=++generation;clearOpenWatchdog();
 // Keep the surface veiled until the CFI restore has settled, so the very first frame the reader
 // sees is the restored position and never a half-cut chapter title (see reader.css data-boot).
 reader.dataset.boot='yes';
 theme=cmd.theme!;mode=cmd.mode||'scrolled';
 syncModeAttribute();
 applyLocale();
 openWatchdog=setTimeout(()=>failure(new Error(t('打开书籍超时','Book open timed out'))),75000);
 setStatus(t('正在铺开这一页…','Opening page...'));hideEcho();
 updateProgressBar(0);
 rendition?.destroy();book?.destroy();reader.replaceChildren();marginMarkers.replaceChildren();currentCfi='';currentEndCfi='';currentHref='';displayedPage=0;displayedTotal=0;selectedText='';selectedCfi='';locationsReady=false;appliedHighlights.clear();
 const response=await withTimeout(fetch(cmd.url!),15000,t('书籍文件','Book file'));if(!response.ok)throw new Error('book load');
 phase('open:fetched');
 const data=await withTimeout(response.arrayBuffer(),30000,t('书籍内容','Book content'));if(disposed||own!==generation)return;
 phase('open:bytes');
 book=ePub(data as any,{replacements:'blobUrl'});
 await withTimeout(Promise.resolve(book.ready),20000,t('书籍结构','Book structure'));if(disposed||own!==generation)return;
 phase('open:book-ready');
 lastReadableSpineIdx=computeLastReadableSpineIndex();
 let entries:{label:string;href:string}[]=[];
 try{
  const navigation=await withTimeout(Promise.resolve(book.loaded.navigation),8000,t('目录','Table of contents'));
  entries=readNavigation(navigation.toc).slice(0,2000);
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
 if(disposed||own!==generation)return;
 phase('open:nav');
 tocEntries=entries;bookHighlights=cmd.highlights??[];
 send({kind:'toc',entries});
 mountRendition();
 await rendition.started;
 if(rendition?.manager)patchViewManager(rendition.manager);
 await applyTheme();
 phase('open:mounted');
 setStatus(entries.length?t('目录已整理，正在找到你上次停留的页面…','Locating your last reading position...'):t('正在找到可阅读的正文…','Finding readable content...'));
 const firstHref=firstReadableHref(entries,book);
 const requested=cmd.cfi||firstHref;
 let displayed=false;
 if(requested){
  try{await displayChapter(requested);displayed=true;}catch(error){
   if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
  }
 }
 phase('open:displayed');
 if(!displayed){
  try{rendition?.destroy();}catch{}
  rendition=undefined;
  reader.replaceChildren();
  if(disposed||own!==generation)return;
  mountRendition();
  await rendition.started;
  if(rendition?.manager)patchViewManager(rendition.manager);
  await applyTheme();
  setStatus(t('正在换一条路线进入正文…','Trying another chapter...'));
  const fallback=entries.find(entry=>entry.href!==requested)?.href||firstHref;
  if(!fallback)throw new Error(t('没有可显示的章节','No readable chapter found'));
  await displayChapter(fallback);
 }
 await applyTheme();
 syncScrolledBottomSpacer();
 try{await withTimeout(captureLocation(),5000,t('阅读位置','Reading position'));}catch{}
 phase('open:located');
 if(disposed||own!==generation)return;
 if(currentCfi){
  lastStableState={cfi:currentCfi,endCfi:currentEndCfi,href:currentHref,theme:{...theme},mode};
 }
 setStatus('');clearOpenWatchdog();phase('open:opened');reader.dataset.boot='no';send({kind:'opened'});
 void generateLocations(own);
}
async function captureLocation(preserveStableAnchor=false){
 if(!rendition||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 await nextFrame();
 if(!rendition||relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 const raw=await rendition.manager.currentLocation();
 const location=rendition.located(raw);
 if(recordLocationMeta(location)){
  pendingLocationSync=false;
  lastStableState={cfi:currentCfi,endCfi:currentEndCfi,href:currentHref,theme:{...theme},mode};
  if(!preserveStableAnchor)updateStableAnchor(currentCfi);
  sendLocation();
 }
}
async function generateLocations(own:number){
 try{
  // epub.js sleeps 100ms between spine sections by default, which turns a 27-chapter book
  // into ~3s of dead time before the progress percentage exists. Yield just enough to keep
  // scrolling and input responsive.
  if(book?.locations&&typeof book.locations.pause==='number')book.locations.pause=8;
  await withTimeout(Promise.resolve(book.locations.generate(1600)),60000,t('阅读进度','Reading locations'));
  phase('locations:ready');
  if(disposed||own!==generation)return;
  locationsReady=true;
  if(relocating||anchorPinActive||pendingReflow||pendingModeRemount||isReaderHidden()){
   pendingLocationSync=true;
   return;
  }
  await captureLocation();
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
}
function textNodes(doc:Document,root:Node=doc.body){
 const nodes:{node:Text;start:number;end:number}[]=[];
 const walker=doc.createTreeWalker(root,NodeFilter.SHOW_TEXT);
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
function applyInPlaceViewLayout(manager:any,targetMode:Mode,activeView:any,w:number,h:number){
 const isPaginated=targetMode==='paginated';
 const axis=isPaginated?'horizontal':'vertical';
 const flow=isPaginated?'paginated':'scrolled';
 mode=targetMode;
 syncModeAttribute();
 rendition.settings.flow=isPaginated?'paginated':'scrolled-doc';
 rendition.settings.manager=isPaginated?'default':'continuous';
 manager.name=isPaginated?'default':'continuous';
 manager.isPaginated=isPaginated;
 manager.settings.flow=flow;
 manager.settings.axis=axis;
 manager.viewSettings.flow=flow;
 manager.viewSettings.axis=axis;
 if(isPaginated&&manager.views){
  // Keep the active iframe alive in-place; remove only off-chapter sibling views
  const allViews=[...manager.views.all()];
  for(const v of allViews){
   if(v!==activeView){
    try{manager.views.remove(v);}catch{}
   }
  }
 }
 if(manager.container&&isPaginated){
  manager.container.style.paddingBottom='';
 }
 manager.stage.axis(axis);
 manager.stage.overflow(isPaginated?'hidden':'auto');
 if(manager.container){
  (manager.container as HTMLElement).style.overflowX='hidden';
  (manager.container as HTMLElement).style.overflowY=isPaginated?'hidden':'auto';
 }
 const stageSize=manager.stage.size(w,h);
 manager._stageSize=stageSize;
 manager._bounds=manager.bounds();
 manager.viewSettings.width=stageSize.width;
 manager.viewSettings.height=stageSize.height;
 if(rendition._layout){
  rendition._layout._flow=flow;
  rendition._layout.props.flow=flow;
  rendition._layout.spread('none');
 }
 manager.updateLayout();
 const viewsToFormat:any[]=isPaginated?[activeView]:(manager.views?.displayed?.()||[activeView]);
 for(const v of viewsToFormat){
  if(!v?.contents?.document)continue;
  resetBodyLayoutInlineStyles(v.contents.document.body);
  syncIframeCssVars(v.contents.document);
  v.settings.axis=axis;
  v.settings.flow=flow;
  v.element.style.flex=isPaginated?'none':'initial';
  if(isPaginated){
   v.lockedWidth=undefined;
   v.lockedHeight=undefined;
  }else{
   v.lockedWidth=undefined;
   v.lockedHeight=undefined;
  }
  v.size(manager.viewSettings.width,manager.viewSettings.height);
  v.layout=manager.layout;
  manager.layout.format(v.contents,v.section,axis);
  expandViewVerticallyIfNeeded(v);
  v.pane?.render?.();
 }
}
function takeQueuedConfigure(){
 const next=queuedConfigure;
 queuedConfigure=null;
 return next;
}
async function reflow(cmd:Extract<Command,{kind:'configure'|'restore'}>){
 if(!rendition||!book)return;
 // A reflow rebuilds the views, so the sentence highlight has to be re-applied on the next
 // tts_highlight even when the host is still sending the same sentence.
 ttsLastSentence='';
 // Merge any queued configure commands so rapid slider/mode bursts coalesce cleanly
 let effectiveTheme=('theme' in cmd&&cmd.theme)||theme;
 let effectiveMode=('mode' in cmd&&cmd.mode)||mode;
 const initialQueued=takeQueuedConfigure();
 if(initialQueued){
  if(initialQueued.theme)effectiveTheme=initialQueued.theme;
  if(initialQueued.mode)effectiveMode=initialQueued.mode;
 }
 const prevTheme=theme;
 const prevMode=mode;
 const modeChanged=effectiveMode!==prevMode;
 const layoutChanged=!!prevTheme&&!!effectiveTheme&&(
  effectiveTheme.font!==prevTheme.font
  ||effectiveTheme.font_size!==prevTheme.font_size
  ||effectiveTheme.line_height!==prevTheme.line_height
  ||effectiveTheme.width!==prevTheme.width
  ||effectiveTheme.font_url!==prevTheme.font_url
 );
 const hidden=isReaderHidden();
 const needsModeSwitch=modeChanged||pendingModeRemount;
 const needsLayout=!hidden&&(cmd.kind==='restore'||needsModeSwitch||layoutChanged);
 if(effectiveTheme)theme=effectiveTheme;
 if(hidden){
  if(!savedHiddenAnchor){
   savedHiddenAnchor=captureAnchorSnapshot(currentCfi);
  }
  if(modeChanged){mode=effectiveMode;pendingModeRemount=true;syncModeAttribute();}
  pendingReflow=true;
  await applyTheme(true);
  return;
 }
 if(!needsLayout){
  await applyTheme(true);
  return;
 }
 const rollbackTheme=prevTheme?{...prevTheme}:theme;
 const rollbackMode=prevMode;
 const savedSel=captureLiveSelection(cmd.kind==='restore');
 const hadOpenPill=isManualPopoverOpen(pill);
 const hadOpenFootnote=isManualPopoverOpen(footnoteCard);
 const anchor=captureAnchorSnapshot(currentCfi,savedSel)||savedHiddenAnchor;
 savedHiddenAnchor=null;
 userScrollSeq++;
 pendingReflow=false;
 pendingModeRemount=false;
 relocating=true;
 anchorPinActive=true;
 activePinnedAnchor=anchor;
 if(!savedSel)hideEcho();
 try{
  let pass=0;
  do{
   pendingResizeAfterReflow=false;
   const mergedQueued=takeQueuedConfigure();
   if(mergedQueued){
    if(mergedQueued.theme)theme=mergedQueued.theme;
    if(mergedQueued.mode)effectiveMode=mergedQueued.mode;
   }
   const w=reader.clientWidth, h=reader.clientHeight;
   if(isReaderHidden()||w<=0||h<=0){
    savedHiddenAnchor=anchor;
    pendingReflow=true;
    if(effectiveMode!==mode){mode=effectiveMode;pendingModeRemount=true;syncModeAttribute();}
    return;
   }
   lastObservedW=w;
   lastObservedH=h;
   const manager=rendition.manager;
   patchViewManager(manager);
   const targetSectionIdx=anchor?.sectionIndex??(currentCfi?book.spine?.get?.(currentCfi)?.index:-1);
   const activeView=findViewForSection(typeof targetSectionIdx==='number'?targetSectionIdx:-1);
   if(activeView&&activeView.contents?.document){
    // TRUE IN-PLACE ZERO-BLANK-FRAME REFLOW: keep the exact live iframe & DOM intact!
    applyLocale();
    const dark=isDarkTheme();
    document.documentElement.style.colorScheme=dark?'dark':'light';
    document.documentElement.dataset.theme=theme.id||'forest';
    document.documentElement.dataset.dark=dark?'yes':'no';
    document.documentElement.dataset.reducedMotion=theme.reduced_motion?'yes':'no';
    document.documentElement.dataset.warmFilter=theme.warm_filter?'yes':'no';
    syncModeAttribute();
    const focus=Boolean(theme.focus_mode);
    document.documentElement.dataset.focus=focus?'yes':'no';
    zenBar.hidden=!focus;zenBar.inert=!focus;zenBottomBar.hidden=!focus;zenBottomBar.inert=!focus;
    if(zenTitle&&theme.book_title)zenTitle.textContent=theme.book_title;
    updateChapterRemaining();
       const mutedInk=mutedInkColor(theme.paper,theme.text,theme.id);
    document.documentElement.style.setProperty('--paper',theme.paper);
    document.documentElement.style.setProperty('--ink',theme.text);
    document.documentElement.style.setProperty('--muted-ink',mutedInk);
    document.documentElement.style.setProperty('--accent',theme.accent);
       document.documentElement.style.setProperty('--font',bodyFontStack());
    document.documentElement.style.setProperty('--size',`${theme.font_size}px`);
    document.documentElement.style.setProperty('--leading',`${theme.line_height}`);
    document.documentElement.style.setProperty('--width',`${theme.width}px`);
    document.documentElement.style.setProperty('--glow-width',`${theme.width}px`);

    applyInPlaceViewLayout(manager,effectiveMode,activeView,w,h);
    syncScrolledBottomSpacer();
    restoreAnchorPosition(anchor);
    if(savedSel)restoreLiveSelection(savedSel,hadOpenPill,hadOpenFootnote);

    // Load custom webfont if needed without destroying iframe
    await syncIframeFont(activeView.contents.document);
    syncFrameTitle(activeView.contents);
    expandViewVerticallyIfNeeded(activeView);
    syncScrolledBottomSpacer();
    restoreAnchorPosition(anchor);
    await nextFrame();

    if(mode==='scrolled'&&!isReaderHidden()){
     await manager.fill();
     for(const v of (manager.views?.displayed?.()||[])){
      if(v?.contents?.document){
       await prepareContent(v.contents);
       syncIframeCssVars(v.contents.document);
       syncFrameTitle(v.contents);
       await syncIframeFont(v.contents.document);
       expandViewVerticallyIfNeeded(v);
       v.pane?.render?.();
      }
     }
     syncScrolledBottomSpacer();
     restoreAnchorPosition(anchor);
     await nextFrame();
     // Second settle verification after sibling iframes complete resize checks
     for(const v of (manager.views?.displayed?.()||[])){
      if(v?.contents?.document)expandViewVerticallyIfNeeded(v);
     }
     syncScrolledBottomSpacer();
     restoreAnchorPosition(anchor);
    }else if(!isReaderHidden()){
     activeView.expand();
     restoreAnchorPosition(anchor);
     await nextFrame();
    }

    applyHighlights(bookHighlights);
    if(savedSel)restoreLiveSelection(savedSel,hadOpenPill,hadOpenFootnote);
    scheduleMarginMarkersSync();
   }else{
    // Fallback only if no view was ever mounted (e.g., interrupted open)
    mode=effectiveMode;
    rendition.settings.manager=mode==='paginated'?'default':'continuous';
    await applyTheme(true);
    if(currentCfi)await displayChapter(currentCfi,5000);
    syncScrolledBottomSpacer();
    applyHighlights(bookHighlights);
   }
   pass++;
  }while((pendingResizeAfterReflow||queuedConfigure)&&pass<4&&!isReaderHidden());
 }catch(error){
  if(isReaderHidden()){pendingReflow=true;return;}
  // Roll back to last stable settings & anchor on reflow failure (DESIGN §7.2 D240)
  if(rollbackTheme)theme=rollbackTheme;
  mode=rollbackMode;
  try{
   const fallbackView=findViewForSection(anchor?.sectionIndex??-1);
   if(fallbackView&&rendition?.manager){
    applyInPlaceViewLayout(rendition.manager,rollbackMode,fallbackView,reader.clientWidth,reader.clientHeight);
    syncScrolledBottomSpacer();
    restoreAnchorPosition(anchor);
   }
  }catch{}
  throw error;
 }finally{
  activePinnedAnchor=null;
  anchorPinActive=false;
  relocating=false;
 }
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
// ── 「正在读」条与逐句跟随 ────────────────────────────────────────────────
type TtsHighlightCommand=Extract<BridgeCommand,{kind:'tts_highlight'}>;
const ttsBar=document.querySelector<HTMLElement>('#tts-bar');
const ttsBarText=document.querySelector<HTMLElement>('#tts-bar-text');
const ttsBarPlay=document.querySelector<HTMLButtonElement>('#tts-bar-play');
const ttsBarPrev=document.querySelector<HTMLButtonElement>('#tts-bar-prev');
const ttsBarNext=document.querySelector<HTMLButtonElement>('#tts-bar-next');
const ttsBarRate=document.querySelector<HTMLElement>('#tts-bar-rate');
const ttsBarRateGroup=document.querySelector<HTMLElement>('.tts-bar-rate');
const ttsBarRateUp=document.querySelector<HTMLButtonElement>('#tts-bar-rate-up');
const ttsBarRateDown=document.querySelector<HTMLButtonElement>('#tts-bar-rate-down');
const ttsBarSleep=document.querySelector<HTMLElement>('#tts-bar-sleep');
const ttsBarHint=document.querySelector<HTMLElement>('#tts-bar-hint');
const ttsBarClose=document.querySelector<HTMLButtonElement>('#tts-bar-close');
let ttsBarVisible=false;
let ttsBarPlaying=true;
let ttsBarHideTimer:number|undefined;
let ttsBarShowRaf=0;
/** v2.5 exit token (--dur-exit); the bar leaves in 100ms and only then leaves the DOM. */
const TTS_BAR_EXIT_MS=100;
// 用户手动滚动 / 触摸之后，自动跟随暂停这么久（毫秒），期间只换高亮不滚动。
const TTS_FOLLOW_PAUSE_MS=4000;
let ttsFollowPausedUntil=0;
let ttsLastSentence='';
const ttsFollowDocs=new WeakSet<Document>();
function pauseTtsFollow(){ttsFollowPausedUntil=performance.now()+TTS_FOLLOW_PAUSE_MS;}
function bindTtsFollowDoc(doc:Document){
 if(!doc||ttsFollowDocs.has(doc))return;
 ttsFollowDocs.add(doc);
 doc.addEventListener('wheel',pauseTtsFollow,{passive:true});
 doc.addEventListener('touchstart',pauseTtsFollow,{passive:true});
}
// 正在选区时不滚动、不换页：朗读跟随不能打断用户正在做的选区操作。
// 正文在 iframe 里，所以要逐个内容文档看，不能只看宿主文档。
function ttsHasLiveSelection(){
 if(draggingSelection)return true;
 try{
  for(const content of rendition?.getContents?.()??[]){
   const sel=content?.document?.getSelection?.();
   if(sel&&!sel.isCollapsed)return true;
  }
  const sel=window.getSelection();
  return Boolean(sel&&!sel.isCollapsed);
 }catch{return false;}
}
function ttsAutoFollowAllowed(){
 if(performance.now()<ttsFollowPausedUntil)return false;
 return !ttsHasLiveSelection();
}
function sendTtsControl(action:TtsControlAction){send({kind:'tts_control',action});}
// Every accessible name on the bar is written from the current language only (DESIGN §2.3 / §1.4:
// no parallel bilingual labels). applyLocale() and updateTtsBar() both go through here, so a
// language switch can never be overwritten by a later state sync.
function syncTtsBarLabels(){
 if(!ttsBar)return;
 const label=(el:Element|null|undefined,text:string)=>{
  if(!el)return;
  el.setAttribute('aria-label',text);
  if(el instanceof HTMLElement)el.title=text;
 };
 ttsBar.setAttribute('aria-label',t('正在读','Now reading'));
 label(ttsBarPrev,t('上一句','Previous sentence'));
 label(ttsBarNext,t('下一句','Next sentence'));
 label(ttsBarRateDown,t('减慢语速','Slower'));
 label(ttsBarRateUp,t('加快语速','Faster'));
 label(ttsBarClose,t('停止朗读','Stop reading'));
 ttsBarRateGroup?.setAttribute('aria-label',t('语速','Reading speed'));
 ttsBarRate?.setAttribute('aria-label',t('当前语速','Current speed'));
 ttsBarSleep?.setAttribute('aria-label',t('睡眠定时余量','Sleep timer remaining'));
 label(ttsBarPlay,ttsBarPlaying?t('暂停朗读','Pause reading'):t('播放朗读','Play reading'));
}
function showTtsBar(){
 if(!ttsBar)return;
 // Idempotent: a bar that is already shown (class on, or its enter frame already queued) needs no
 // frame at all. While the sleep timer runs the host re-sends the same tts_highlight every second,
 // and requesting a frame for each one produced a steady 1 FPS at rest (DESIGN §6.3).
 if(ttsBarVisible&&!ttsBar.hidden&&(ttsBar.classList.contains('is-visible')||ttsBarShowRaf))return;
 if(ttsBarHideTimer!==undefined){clearTimeout(ttsBarHideTimer);ttsBarHideTimer=undefined;}
 ttsBar.hidden=false;
 ttsBarVisible=true;
 // The class has to land one frame after `hidden` is lifted, otherwise display:none -> flex and
 // the enter transition start in the same frame and the transition never runs (#jump-back does
 // the same).
 ttsBarShowRaf=requestAnimationFrame(()=>{
  ttsBarShowRaf=0;
  if(ttsBarVisible)ttsBar.classList.add('is-visible');
 });
}
function hideTtsBar(){
 if(!ttsBar)return;
 ttsBarVisible=false;
 if(ttsBarShowRaf){cancelAnimationFrame(ttsBarShowRaf);ttsBarShowRaf=0;}
 ttsBar.classList.remove('is-visible');
 if(ttsBarHideTimer!==undefined)clearTimeout(ttsBarHideTimer);
 ttsBarHideTimer=window.setTimeout(()=>{
  ttsBarHideTimer=undefined;
  if(!ttsBarVisible&&ttsBar)ttsBar.hidden=true;
 },TTS_BAR_EXIT_MS);
}
function formatSleepRemaining(secs:number){
 const m=Math.floor(secs/60),s=Math.floor(secs%60);
 return `${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`;
}
function updateTtsBar(cmd:TtsHighlightCommand){
 if(!ttsBar)return;
 const sentence=(cmd.text||'').trim();
 if(ttsBarText){
  const label=sentence||cmd.chapter||'';
  if(ttsBarText.textContent!==label)ttsBarText.textContent=label;
  const chapter=cmd.chapter||'';
  if(ttsBarText.title!==chapter)ttsBarText.title=chapter;
 }
 ttsBarPlaying=(cmd.state??'playing')==='playing';
 if(ttsBarPlay){
  ttsBarPlay.dataset.state=ttsBarPlaying?'playing':'paused';
  const label=ttsBarPlaying?t('暂停朗读','Pause reading'):t('播放朗读','Play reading');
  if(ttsBarPlay.getAttribute('aria-label')!==label){
   ttsBarPlay.setAttribute('aria-label',label);
   ttsBarPlay.title=label;
  }
 }
 if(ttsBarRate&&typeof cmd.rate==='number'){
  const label=`${cmd.rate.toFixed(2)}×`;
  if(ttsBarRate.textContent!==label)ttsBarRate.textContent=label;
 }
 if(ttsBarSleep){
  if(typeof cmd.sleep_remaining_secs==='number'){
   const label=formatSleepRemaining(cmd.sleep_remaining_secs);
   if(ttsBarSleep.textContent!==label)ttsBarSleep.textContent=label;
   ttsBarSleep.hidden=false;
  }else{
   ttsBarSleep.hidden=true;
  }
 }
 if(ttsBarHint){
  const hint=cmd.hint??'';
  if(ttsBarHint.textContent!==hint)ttsBarHint.textContent=hint;
 }
 showTtsBar();
}
ttsBarPlay?.addEventListener('click',()=>sendTtsControl('play_pause'));
ttsBarPrev?.addEventListener('click',()=>sendTtsControl('prev'));
ttsBarNext?.addEventListener('click',()=>sendTtsControl('next'));
ttsBarRateUp?.addEventListener('click',()=>sendTtsControl('rate_up'));
ttsBarRateDown?.addEventListener('click',()=>sendTtsControl('rate_down'));
ttsBarClose?.addEventListener('click',()=>{sendTtsControl('close');hideTtsBar();});
function applyTtsAnnotation(cfi:string, scrollRange?:Range, allowScroll=true){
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
 if(!scrollRange||!allowScroll||!ttsAutoFollowAllowed())return;
 try{
  // 正文在 iframe 里，可见区域是宿主的阅读容器：先把句子坐标折回宿主文档再判断。
  const doc=scrollRange.startContainer.ownerDocument;
  const frame=doc?.defaultView?.frameElement as HTMLElement|null|undefined;
  const rect=scrollRange.getBoundingClientRect();
  const frameRect=frame?.getBoundingClientRect();
  const top=(frameRect?.top??0)+rect.top;
  const bottom=(frameRect?.top??0)+rect.bottom;
  const containerRect=reader.getBoundingClientRect();
  const containerH=containerRect.height||reader.clientHeight||0;
  // 当前句中心距可见区域中心超过 40% 可见高度才滚动，避免每句都跳。
  if(containerH&&Math.abs((top+bottom)/2-(containerRect.top+containerRect.bottom)/2)<=containerH*0.4)return;
  const el=scrollRange.startContainer.nodeType===Node.ELEMENT_NODE
   ?(scrollRange.startContainer as Element)
   :scrollRange.startContainer.parentElement;
  el?.scrollIntoView({behavior:theme?.reduced_motion?'auto':'smooth',block:'center'});
 }catch{}
}
async function highlightTtsSentence(sentence:string, allowScroll=true){
 if(!rendition||!book||!sentence.trim()){clearTtsHighlight();return;}
 const follow=allowScroll&&ttsAutoFollowAllowed();
 for(const content of rendition.getContents()){
  try{
   bindTtsFollowDoc(content.document);
   const range=findSentenceInDocument(content.document,sentence);
   if(range){
    const cfi=content.cfiFromRange(range);
    if(cfi){
     if(mode==='paginated'&&follow){
      await displayChapter(cfi);
      await captureLocation();
     }
     applyTtsAnnotation(cfi,range,follow);
     return;
    }
   }
  }catch{}
 }
 // 用户正在选区 / 刚手动滚动过：不去别的章节翻页，只在当前内容里换高亮。
 if(!follow)return;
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
// A new sentence is real work, so it is applied inside a frame: locating it and drawing the
// annotation read layout, and a burst of sentence changes then costs one frame instead of one
// layout pass per command. The host's once-per-second re-send of the same sentence never reaches
// here (the caller skips it), so a resting reader still requests no frame at all (DESIGN §6.3).
let ttsSentenceRaf=0;
let ttsPendingSentence='';
let ttsPendingScroll=false;
function scheduleTtsSentence(sentence:string,allowScroll:boolean){
 ttsPendingSentence=sentence;
 ttsPendingScroll=allowScroll;
 if(ttsSentenceRaf)return;
 ttsSentenceRaf=requestAnimationFrame(()=>{
  ttsSentenceRaf=0;
  const pending=ttsPendingSentence;
  const scroll=ttsPendingScroll;
  ttsPendingSentence='';
  if(!pending)return;
  void highlightTtsSentence(pending,scroll).catch(()=>{});
 });
}
function cancelTtsSentence(){
 if(ttsSentenceRaf){cancelAnimationFrame(ttsSentenceRaf);ttsSentenceRaf=0;}
 ttsPendingSentence='';
}
// The DOM lib types HighlightRegistry with forEach only; the reader needs set/delete/has.
type PulseWindow=Window&{
 CSS?:{highlights?:{set:(name:string,value:unknown)=>void;delete:(name:string)=>boolean;has?:(name:string)=>boolean}};
 Highlight?:new(...ranges:AbstractRange[])=>unknown;
};
function clearLocatePulse(reason='sync'){
 if(pulseTimer!==undefined){clearTimeout(pulseTimer);pulseTimer=undefined;}
 if(pulseRaf){cancelAnimationFrame(pulseRaf);pulseRaf=0;}
 pulseStepsApplied=0;
 const doc=pulseDoc;
 pulseDoc=null;
 if(doc){
  pulseTimeline.removedAt=performance.now();
  pulseTimeline.removedAtWall=Date.now();
  pulseTimeline.reason=reason;
 }
 if(!doc)return;
 try{
  const view=doc.defaultView as unknown as PulseWindow|null;
  view?.CSS?.highlights?.delete(PULSE_HIGHLIGHT);
 }catch{}
 try{doc.documentElement?.removeAttribute('data-glow-pulse');}catch{}
 try{doc.documentElement?.removeAttribute('data-glow-pulse-step');}catch{}
}
// Last resort for a fade whose frame callbacks stopped arriving. It never releases a pulse while
// the frame clock is alive: each look either defers to the animation again or, after
// PULSE_STALL_MS of silence, clears with reason 'timeout' so the mark can not outlive the 1.6s
// contract on a hidden or frozen page.
function armPulseWatchdog(doc:Document,startedAt:number){
 pulseTimer=setTimeout(()=>{
  pulseTimer=undefined;
  if(pulseDoc!==doc)return;
  pulseTimeline.checks+=1;
  if(performance.now()-pulseLastTickAt>=PULSE_STALL_MS){
   clearLocatePulse('timeout');
   return;
  }
  armPulseWatchdog(doc,startedAt);
 },PULSE_BACKSTOP_POLL_MS);
}
function findPulseRange(doc:Document,needleRaw:string,root:Node=doc.body):Range|null{
 const clean=needleRaw.replace(/\s+/g,' ').trim();
 if(!clean)return null;
 const {nodes,text}=textNodes(doc,root);
 if(!nodes.length||!text)return null;
 const needle=clean.toLocaleLowerCase();
 const direct=text.toLocaleLowerCase().indexOf(needle);
 if(direct!==-1)return rangeAtOffsets(doc,nodes,direct,direct+needle.length)||null;
 // Case-insensitive match that may span arbitrary whitespace inside the chapter text.
 const pattern=Array.from(needle).map(ch=>ch.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')).join('\\s*');
 let match:RegExpExecArray|null=null;
 try{match=new RegExp(pattern,'i').exec(text);}catch{return null;}
 if(!match)return null;
 return rangeAtOffsets(doc,nodes,match.index,match.index+match[0].length)||null;
}
function pulseFallbackRange(doc:Document,content:any,cfi?:string):Range|null{
 let el:Element|null=null;
 if(cfi){
  try{
   const range=content.range(cfi);
   const node=range?.startContainer;
   const origin=node?(node.nodeType===Node.ELEMENT_NODE?(node as Element):node.parentElement):null;
   el=origin?.closest('p,li,dd,dt,blockquote,h1,h2,h3,h4,h5,h6,div')||null;
  }catch{}
 }
 if(!el)el=doc.body.querySelector('p')||doc.body.querySelector('li,blockquote,div,h1,h2,h3,h4,h5,h6');
 if(!el)return null;
 try{
  const range=doc.createRange();
  range.selectNodeContents(el);
  return range;
 }catch{return null;}
}
// The node and block element the locate target CFI points into. A pulse text that occurs several
// times in the chapter must mark the occurrence at the locate target, not the first one in the
// chapter (visual/code review F8).
function locatePulseScope(content:any,cfi?:string):{node:Element|null;block:Element|null}{
 if(!cfi)return {node:null,block:null};
 try{
  const range=content.range(cfi);
  const start=range?.startContainer as Node|undefined;
  const node=start?(start.nodeType===Node.ELEMENT_NODE?(start as Element):start.parentElement):null;
  if(!node)return {node:null,block:null};
  return {node,block:node.closest('p,li,dd,dt,blockquote,h1,h2,h3,h4,h5,h6,div')};
 }catch{
  return {node:null,block:null};
 }
}
function applyLocatePulse(text:string,cfi?:string){
 clearLocatePulse();
 if(!rendition||!text.trim())return;
 // Only look inside the chapter the locate command just opened; sibling views from the previous
 // chapter may still be mounted and would otherwise swallow the pulse.
 const sectionIdx=book?.spine?.get?.(currentCfi)?.index;
 const contents:any[]=rendition.getContents?.()||[];
 const scoped=typeof sectionIdx==='number'?contents.filter(item=>item?.sectionIndex===sectionIdx):contents;
 for(const content of scoped.length?scoped:contents){
  const doc:Document|undefined=content?.document;
  if(!doc?.body)continue;
  const view=doc.defaultView as unknown as PulseWindow|null;
  if(!view?.CSS?.highlights||typeof view.Highlight!=='function')return;
  const {node,block}=locatePulseScope(content,cfi);
  // 1. inside the locate target's own node, 2. the whole paragraph the target sits in,
  // 3. only then the whole chapter.
  let range:Range|null=null;
  if(node)range=findPulseRange(doc,text,node);
  if(!range&&block){
   try{
    const whole=doc.createRange();
    whole.selectNodeContents(block);
    range=whole;
   }catch{}
  }
  if(!range)range=findPulseRange(doc,text)||pulseFallbackRange(doc,content,cfi);
  if(!range)continue;
  try{
   view.CSS.highlights.set(PULSE_HIGHLIGHT,new view.Highlight(range));
  }catch{continue;}
  pulseDoc=doc;
  const reduced=Boolean(theme?.reduced_motion);
  pulseTimeline.count+=1;
  pulseTimeline.mode=reduced?'static':'fade';
  pulseTimeline.appliedAt=performance.now();
  pulseTimeline.appliedAtWall=Date.now();
  pulseTimeline.removedAt=null;
  pulseTimeline.removedAtWall=null;
  pulseTimeline.reason='';
  pulseTimeline.ticks=0;
  pulseTimeline.checks=0;
  pulseTimeline.steps=0;
  doc.documentElement.setAttribute('data-glow-pulse',reduced?'static':'fade');
  // The release follows the frame clock, never a wall-clock timer that whatever the main thread is
  // doing could delay: the frame callback below releases the highlight on the first frame at or
  // after 1500ms - that can be a frame early relative to the paint, never late - and the last 13%
  // steps the ink down instead of animating it. The wall clock only gets a say when the frame
  // clock goes silent (hidden tab, suspended frame callbacks, no animation frames at all), which
  // is what armPulseWatchdog below detects; while frames flow it can only defer and re-check.
  // A dedicated WAAPI clock element was measured and rejected: a running animation costs one
  // style recalc per frame (95 recalcs per pulse against 10 without it).
  if(reduced){
   pulseTimer=setTimeout(()=>clearLocatePulse('static-timeout'),PULSE_STATIC_MS);
  }else{
   const startedAt=pulseTimeline.appliedAt;
   pulseStepsApplied=0;
   pulseLastTickAt=startedAt;
   const tick=()=>{
    pulseRaf=0;
    if(pulseDoc!==doc)return;
    pulseTimeline.ticks+=1;
    pulseLastTickAt=performance.now();
    const elapsed=Math.max(0,pulseLastTickAt-startedAt);
    const due=Math.min(PULSE_STEP_ALPHAS.length,Math.floor((elapsed-PULSE_STEP_START_MS)/PULSE_STEP_MS));
    for(let step=pulseStepsApplied+1;step<=due;step++)applyPulseStep(doc,step);
    if(due>pulseStepsApplied){pulseStepsApplied=due;pulseTimeline.steps=due;}
    if(elapsed>=PULSE_FADE_MS){clearLocatePulse('animation-end');return;}
    pulseRaf=requestAnimationFrame(tick);
   };
   pulseRaf=requestAnimationFrame(tick);
   armPulseWatchdog(doc,startedAt);
  }
  announceLive(t('已定位到这一句','Located this line'));
  return;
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
 // Coalesce rapid configure commands (e.g. Mode + TypeSize or slider drags) into latest target
 if(cmd.kind==='configure'&&relocating){
  queuedConfigure={
   theme:cmd.theme??queuedConfigure?.theme,
   mode:cmd.mode??queuedConfigure?.mode,
  };
  return;
 }
 queue=queue.then(async()=>{
  if(disposed)return;
  failureContext=`cmd=${cmd.kind}#`+cmd.request_id;
  switch(cmd.kind){
   case 'open':cancelTtsSentence();clearTtsHighlight();ttsLastSentence='';clearLocatePulse();hideJumpBack();await open(cmd);break;
   case 'configure':await reflow(cmd);break;
   case 'locate':{
    const originCfi=currentCfi;
    const originChapter=chapterForHref(currentHref);
    hideEcho();
    clearIframeSelections();
    clearLocatePulse();
    userScrollSeq++;
    lastStableAnchor=null;
    if(rendition){
     triggerPageTransition();
     relocating=true;
     try{
      await displayChapter(cmd.cfi||cmd.href);
      syncScrolledBottomSpacer();
     }finally{
      relocating=false;
     }
     await captureLocation();
     recoverNavigation();
     if(originCfi&&originCfi!==currentCfi)showJumpBack({cfi:originCfi,chapter:originChapter});
     if(cmd.pulse)applyLocatePulse(cmd.pulse,cmd.cfi);
    }
    break;
   }
   case 'next':
    hideEcho();
    hideJumpBack();
    clearIframeSelections();
    clearLocatePulse();
    userScrollSeq++;
    lastStableAnchor=null;
    if(rendition){
     triggerPageTransition();
     relocating=true;
     try{await rendition.next();}finally{relocating=false;}
     await captureLocation();
     recoverNavigation();
    }
    break;
   case 'prev':
    hideEcho();
    hideJumpBack();
    clearIframeSelections();
    clearLocatePulse();
    userScrollSeq++;
    lastStableAnchor=null;
    if(rendition){
     triggerPageTransition();
     relocating=true;
     try{await rendition.prev();}finally{relocating=false;}
     await captureLocation();
     recoverNavigation();
    }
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
   case 'tts_highlight':{
    const sentence=cmd.text||'';
    const same=sentence===ttsLastSentence;
    ttsLastSentence=sentence;
    // 只有句子换了才允许滚动；仅状态（暂停/语速/提示）变化时不打断阅读位置。
    // 睡眠定时开着时宿主每秒重发同一条（指纹含 sleep_remaining_secs）：句子没变且高亮还在，
    // 就只刷新状态条，不重跑全文档搜句与高亮重建（视觉上高亮不再每秒闪一次）。
    // 换了句子（或高亮丢了）才排队一帧去重画高亮，状态条本身立刻更新。
    if(!(same&&ttsActiveCfi))scheduleTtsSentence(sentence,!same);
    updateTtsBar(cmd);
    break;
   }
   case 'tts_clear':
    cancelTtsSentence();
    clearTtsHighlight();
    ttsLastSentence='';
    hideTtsBar();
    break;
  }
 }).catch(reason=>{reader.dataset.boot='no';console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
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
 const sameChapter=!preChapter||currentCfi.startsWith(preChapter);
 const modeOk=mode===expectedMode&&manager===expectedManager;
 const rangeOk=Boolean(currentCfi&&currentEndCfi);
 const positionOk=!preCfi
  ||(sameChapter&&(inCfiRange||anchorVisible||adjacentPage||(!preAnchorId&&displayedPage<=2)));
 const settling=relocating||anchorPinActive||pendingReflow||pendingModeRemount;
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
  atBookEnd:isLastReadableContentVisible(),
  iframeCount:reader.querySelectorAll('iframe').length,
  hidden:document.hidden,
  readerWidth:reader.clientWidth,
  readerHeight:reader.clientHeight,
  locationSeq,
 };
}
// Read-only probes for native smoke & failure diagnostics; never part of the bridge.
(window as any).__glowDebug=()=>({cfi:currentCfi,endCfi:currentEndCfi,href:currentHref,mode,manager:String(rendition?.settings?.manager||''),displayedPage,displayedTotal,visibleAnchors:collectVisibleAnchors(),failed:readerFailed,searchGen:searchGeneration,locationSeq,hidden:document.hidden,readerWidth:reader.clientWidth,readerHeight:reader.clientHeight,pendingReflow,pendingModeRemount,atBookEnd:isLastReadableContentVisible(),iframeCount:reader.querySelectorAll('iframe').length,pulse:{...pulseTimeline},activeEndSelectionCfi,activeSelectionReversed,lastFailure:failureContext,failures:failureLog.slice(-8),status:status.textContent,offlineDictCount:OFFLINE_DICT.length,marginMarkerCount:marginMarkers.childElementCount});
(window as any).__glowCheckRestore=checkRestoreState;
(window as any).__glowLayoutProbe=()=>{
 const {vw,vh}=viewportBounds();
 const liveSel=captureLiveSelection(true);
 const geom=liveSel?getVisibleSelectionGeometry(liveSel.doc,liveSel.content):getVisibleSelectionGeometry(activeSelectionDoc,activeSelectionContent);
 const pillOpen=isManualPopoverOpen(pill);
 const cardOpen=isManualPopoverOpen(footnoteCard);
 const pillBox=pillOpen?boxFromDomRect(pill.getBoundingClientRect()):null;
 const cardBox=cardOpen?boxFromDomRect(footnoteCard.getBoundingClientRect()):null;
 const lines=geom?geom.lines:[];
 const sumOverlap=(target:BoxRect|null)=>target?lines.reduce((acc,l)=>acc+boxIntersectionArea(target,l),0):0;
 return {
  viewport:{width:vw,height:vh,innerWidth,innerHeight},
  dpr:window.devicePixelRatio||1,
  iframeOffset:geom?geom.frameOffset:null,
  selectionLines:lines,
  activeLine:geom?geom.activeLine:null,
  lineAbove:geom?geom.lineAbove:null,
  lineBelow:geom?geom.lineBelow:null,
  textLineCount:geom?geom.textLines.length:0,
  activeEndSelectionCfi,
  activeSelectionReversed,
  pillOpen,
  pillRect:pillBox,
  cardOpen,
  footnoteState:footnoteCard.dataset.state||null,
  footnoteRect:cardBox,
  overlapPillVsLines:sumOverlap(pillBox),
  overlapPillVsLineAbove:pillBox&&geom?.lineAbove?boxIntersectionArea(pillBox,geom.lineAbove):0,
  overlapPillVsLineBelow:pillBox&&geom?.lineBelow?boxIntersectionArea(pillBox,geom.lineBelow):0,
  coveredTextByPill:pillBox&&geom?geom.textLines.reduce((acc,l)=>acc+boxIntersectionArea(pillBox,l),0):0,
  overlapCardVsLines:sumOverlap(cardBox),
  overlapCardVsPill:pillBox&&cardBox?boxIntersectionArea(pillBox,cardBox):0,
 };
};
let resizeTimer:ReturnType<typeof setTimeout>;
let lastObservedW=0, lastObservedH=0;
new ResizeObserver(()=>{clearTimeout(resizeTimer);resizeTimer=setTimeout(()=>{
 const w=reader.clientWidth, h=reader.clientHeight;
 if(!rendition||document.hidden||w<=0||h<=0)return;
 const widthChanged=w!==lastObservedW;
 const heightChanged=h!==lastObservedH;
 // A native sidebar / drawer changed the WebView's own rectangle: the bar's anchor coordinates are
 // stale the moment that happens, so it goes down before anything else is recomputed.
 if(widthChanged||heightChanged)collapseInkBar();
 lastObservedW=w; lastObservedH=h;
 const hasActiveOverlayOrSel=Boolean(captureLiveSelection(true)||isManualPopoverOpen(pill)||isManualPopoverOpen(footnoteCard));
 if(!pendingReflow&&!pendingModeRemount&&!widthChanged&&(mode==='scrolled'&&!(heightChanged&&hasActiveOverlayOrSel)||!heightChanged)){
  if(pendingLocationSync){
   pendingLocationSync=false;
   queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] resize-location-sync');failure(reason);});
  }
  return;
 }
 if(relocating){
  pendingResizeAfterReflow=true;
  return;
 }
 queue=queue.then(()=>{failureContext='cmd=resize-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
},24);}).observe(reader);
document.addEventListener('visibilitychange',()=>{
 if(document.hidden){
  collapseInkBar();
  return;
 }
 if(!rendition)return;
 if(pendingReflow||pendingModeRemount){
  queue=queue.then(()=>{failureContext='cmd=visibility-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
 }else if(pendingLocationSync){
  pendingLocationSync=false;
  queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] visibility-location-sync');failure(reason);});
 }
});
window.visualViewport?.addEventListener('resize',()=>{
 if(disposed||!rendition||document.hidden)return;
 const liveSel=captureLiveSelection(true);
 if(!liveSel)return;
 const geom=getVisibleSelectionGeometry(liveSel.doc,liveSel.content);
 if(geom&&isManualPopoverOpen(pill)){
  positionSelectionPill(geom,false);
  if(isManualPopoverOpen(footnoteCard))positionFootnoteCard(false);
 }
});
window.addEventListener('blur',()=>{
 // Focus moving into a chapter iframe is the reader selecting inside that frame, not the window
 // losing focus; only a real window-level blur (host UI, another window) takes the bar down.
 const active=document.activeElement;
 if(active instanceof HTMLIFrameElement&&reader.contains(active)){
  let innerFocus=false;
  try{innerFocus=active.contentWindow?.document.hasFocus()??false;}catch{}
  if(innerFocus)return;
 }
 collapseInkBar();
});
window.addEventListener('beforeunload',()=>{disposed=true;clearTimeout(resizeTimer);if(markerSyncRaf)cancelAnimationFrame(markerSyncRaf);if(scrollFrameRaf)cancelAnimationFrame(scrollFrameRaf);rendition?.destroy();book?.destroy();});
send({kind:'ready'});
