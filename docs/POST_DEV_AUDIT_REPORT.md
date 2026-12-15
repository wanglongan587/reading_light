# 微光阅读 v2.3 改造后独立终审

**2026-12-13 · Windows · 结论为阻断发布。** 审计对象是 `main` 的 `790e1b498d54db87fe6ac2bbc4df1c039f738a1a` 加现场工作区，基线 `24d21f571e438b2e84538154a008f4174628ee0c`。v2.3 指本次设计范围，`Cargo.toml:7` 和实编日志仍标 2.1.0。未改业务实现、用例、门槛或用户索引。所有破坏性场景只用合成数据或静态推演。

共列 **14 组 P0、15 组 P1、3 组 P2**。优先处理其中三个已复现的风险。**上锁后备份仍可读手账，撤销后同步仍会删记录，零进度能取未读正文。** 另有真实的入口断链、跨章及空白帧。不能凭 83 个 UI 测试通过或补充样书冒烟成功放行。

## 证据约定

- 表中裸 `.rs` 文件名均精确相对 `crates/desktop/src/app/`。`core/` 代表 `crates/core/src/`。`G`、`T`、`D` 分别代表 `docs/GLOW_FEATURE_COVERAGE.md`、`docs/UI_TRIAGE_CONTRACT.md`、`DESIGN.md`。行号按本次工作树，合同内的历史行号不直接沿用。
- `A/` 代表本机 `target/cold-eye-1213/`，`S/` 代表 `target/smoke-check/artifacts/`。这些日志、截图和临时探针位于构建目录，清理构建目录会移除它们。下文保留可独立复核的关键输出与代码锚点。静态表示已核对分支和调用方，未声称点过真机或接通过外部服务。未注明新增的缺陷只对当前版本负责。
- P0 包含用户规定的无绑定 Action、防剧透、不可完成操作，以及隐私与不可逆数据风险。P1 包含视觉、性能、测试门禁与可复现的交互退化。P2 为不妨碍完成任务的打磨。多条路径同一成因合并计一项。

## P0 阻断

| 编号与性质 | 如何复现、实际后果 | 代码证据与修复建议 |
|---|---|---|
| 01　隐私锁无法阻断整包备份和恢复 · 静态＋实测 | 保存唯一标记手账，锁定，未设口令时从同步与备份或 Ctrl+K 导出，解包可读 `snapshot.json`。恢复也能在锁态发起。探针在锁态命中 `AUDIT_UNDO_1213`。 | `modals.rs:1156`、`features.rs:1893–1922,1960–1977,5048–5057` 未拦截，`core/diagnostics.rs:252–264` 无口令写明文，`core/sync.rs:101–107` 复制全部手账。依 D180，在动作入口和文件对话框回调均验锁，上锁取消待写出任务。已要求加密却无口令时中止。 |
| 02　已打开的回响泄露手账 · 静态 | 解锁时选文召回一条手账，保持纸条打开，Ctrl+K 切换隐私锁。抽屉和命中都保留，标题、日期、原句及批注继续可见。锁住后重新查询也先取 12 条再过滤。 | `actions.rs:353–365,394`、`modals.rs:1326,1407–1421`、`mod.rs:2123–2134`、`features.rs:1454–1460`、`mood_journal.rs:143–154`、`reader.rs:1680–1759,1773`。将锁条件下推到检索，锁定即清敏感缓存、撤销待展示结果，显示与跳转前再验。 |
| 03　撤销只在本地暂时有效 · 实测 | 删除后 5 秒内撤销，再与持有原条目的设备合并。探针输出 `undo restored=true tombstone=true merged=false`。连删两条时同库后一份快照还覆盖前一份。 | `modals.rs:576–608` 先落库，`mood_journal.rs:11–16,57–69,114–139` 仅插回原 ID，`core/store.rs:464–484` 已写删除墓碑，`core/sync.rs:409–418` 过滤两侧。按 D137 逐 ID 延后提交删除和墓碑，原子撤销，保存失败保留重试，测双端再同步。 |
| 04　零进度及冲突位置放宽已读边界 · 实测，基线已有 | 在同一双章 EPUB 上分别传无位置、0%、首章＋0%、第二章＋0%。返回摘录字符数含标题分别是 3514、814、1214、2249。最后一组 `cutoff=1 skipped=0`，已经进入第二章。 | `features.rs:2170–2196` → `core/book_context.rs:303–350,369–397`。标题优先，最小值 800/1200，缺定位取 3500，冲突取整章。按 D184 用经验证的 CFI 文本偏移，冲突取最早边界，未知或 0% 不附未来正文。补同章哨兵句和矛盾位置测试。 |
| 05　回退时伴读、重逢及海报复用未来内容 · 静态 | 后章更新分析，在请求返回前退回前章，或回退后久别续读。异步结果只按书 ID 覆盖。重逢直接读 `resume_moment` 或最后一条划线，海报可读旧缓存。同章同百分比也不能证明未越界。 | `features.rs:162–174,626–644,649–683,2199–2222,2237`、`reader.rs:520–548`。现有预览只比较整百分比和章名。请求携带书、位置和版本，回退作废，收到、展示、制海报和选回退划线时重验范围。 |
| 06　共读预览与发送范围不一致 · 静态 | 打开回响 → 问问微光。预览承诺发送已读前文，实际只把章名和百分比拼进书名，构造上下文失败仍允许发送选文与书名。返回只比较文字。AI 注脚只传词句和书名，完读润色可带当前进度之后的旧划线。 | `reader.rs:2017–2019,2037–2059,2103,2255`、`actions.rs:1391–1427,2277–2304`、`features.rs:1183–1208,1238–1260`、`core/mood.rs:82–88,154–159,201–212`。共用一份不可变的已核范围生成预览和载荷，失败禁发，迟到结果核书、CFI 和锁。D184 明令不附跨书命中，不能把未调用 `generate_passage_with_memories` 当作授权外发的理由。未实发模型请求。 |
| 07　更新同号票根可跨书误删 · 静态，新增 | 两台设备离线各完成一本首书，合并后更新其中一张同号票。新票插队首，清理用书 ID **或**引文编号**或**标题子串，另一书的票也被移除并留下同步墓碑。两次写入之间出错还会重复归档。 | `features.rs:1284–1318` 忽略第二次保存错误，`core/store.rs:804–829,839–869,468–473`。按稳定书 ID 和原条目 ID 原子更新。旧票归属不确定时保留，禁止以序号或标题子串删除。 |
| 08　票根重开失真且存在锁态旁路 · 静态 | 选非末条划线或手写寄语并归档，重开仪式。输入被清空并改选最后划线，更新会丢原句。锁定后从书卡重开仍可读 `finish_letter`、选择句子并存 PNG。手账重导自身有锁检查。 | `features.rs:95–114,1322–1345,1375–1415`、`modals.rs:2290–2342,3408`、`core/store.rs:819–829`。优先恢复关联旧票的原文、信、完成日期，锁定时关闭仪式并封住读、润色、PNG 入口与回调。 |
| 09　“查看原条目”丢失目标 · 静态 | 召回无书籍位置的旧手账，手账已筛选到票根时点击查看。只切到手账页，不传命中 ID，原条目可能不可见。 | `reader.rs:1766–1782` 与 `actions.rs:725–802`、`mood_journal.rs:1283–1316,1521,1761–1763`。传 `entry_id`，验锁并临时解除冲突筛选，滚动、展开目标，返回恢复筛选。 |
| 10　旧主题快切浮层没有启动者 · 静态 | 在三页、菜单、快捷键和命令面板找旧快切。`ToggleThemePopover` 仅见错误清理匹配和处理分支，`CloseThemePopover` 的按钮也困在该不可达子树。 | `mod.rs:444–446,2587`、`actions.rs:641–642,2222–2231`、`modals.rs:2990,3100,3160`。按指定的逐 Action 判据列 P0。九主题仍可从 `sidebar.rs:210` → `features.rs:3315–3327,3611–3613` 切换。统一实际入口和动作，或正式退役旧浮层并更新契约和用例。 |
| 11　四个调节动作脱离生产树 · 静态 | 排版与混音能拖滑块，但不能从生产界面触发 `TypeSize`、`TypeLeading`、`TypeWidth`、`AudioVolume`。`smoke.rs:310,488,574` 直接发 `TypeSize`，无法证明真实绑定。 | `mod.rs:250–255,304–305`、`actions.rs:1088–1120,2105–2116`。滑块 `reader.rs:821,842,863,1505,1535,1565`、`features.rs:3550` → `theme_meta.rs:651–723,906` 直接写值。按逐 Action 判据列 P0，调节能力仍在。由键盘步进复用动作或合并为统一滑块事件，测试改走真实控件。 |
| 12　保存后无法对该条请求回复，未选心情却提交默认值 · 静态＋截图 | 不选心情点保存，草稿清空后请求键消失，展开条目无请求动作。改为保存前点请求，直接按当前 `self.mood` 生成并写入，初始为“疲惫”，无单条范围确认。`S/prism-mood.png` 的模拟记录带该标签。 | `mod.rs:1089`、`mood_journal.rs:1145–1161,1203–1231,1787–1850`、`actions.rs:1519–1549,2327–2339`。按 T101、D184 在已存条目提供确认、请求、取消及重试，按原 ID 回填，心情未选传空。 |
| 13　删除划线直接永久提交 · 静态 | 工具 → 划线 → 删除带批注的划线，单击即删，未出现 D168 的确认，手账撤销也不覆盖它。 | `reader.rs:1418–1446` → `actions.rs:1351–1361`。进入带原文和关联批注范围的确认弹窗，确认后提交并更新 Web，验证取消、重开和同步。 |
| 14　默认样书切换阅读模式跨章 · 原生复现 | 默认冒烟旧档 step 57 由 `/6/8` 恢复到 `/6/10`。干净 1024 起步重排后转宽，step 61 同样从第四章转第五章，探针 `sameChapter=false`，失败截图出现 100% 及完读邀请。不能据此断言已永久写坏存档。 | `smoke.rs:302–332,550–575,596–619`、`actions.rs:950–959`、`web/src/reader.ts:1214–1246,1535–1549`。固定切换前活动端 CFI，合并 resize 与模式恢复，验证锚点后才采纳新位置和完读判定。保留短章、长章双样本，区分提前采样和稳定后漂移。 |

## P1 视觉、交互与验收可靠性

| 编号 | 复现与证据 | 建议 |
|---|---|---|
| 01　窄窗回响丢掉正文 | 1024×720 → 选文 → 回响。`S/echo-panel.png` 左侧整块空纸。`mod.rs:2009–2017,2385–2396` 把 988−364 判成小于 640，隐藏 WebView。`reader.rs:396–435` 同时不挂载正文，只靠右放 300px 纸条，宽窗亦未留 16px 间隙。`tests.rs:4487–4493` 只验宽度。 | 依 D157，按实际可用宽分流。988px 足以并排，扣除 316 后仍有 672px。更窄则底部限高 40%，保住活动端 CFI。测试同时断言正文存在、选句可见和矩形无交集。 |
| 02　离线注脚完全盖住选句 | 1024×720、540×720 暗色，选章标题后的“复行数十步，豁然开朗。”→ 注脚。`A/night-foot-middle.png`、`A/narrow-foot-middle.png` 显示原句消失。选句 y=173.67–195.67，卡片 y=171.67–322.92。`web/src/reader.ts:618–634` 只避开工具条，`web/src/reader.css:68` 为固定浮层。 | 将 iframe 内选区各行换算到页面坐标，优先放在工具条外侧或选文末行下方，空间不足停靠底边，再测首行、居中和末行。 |
| 03　模式重排出现空纸帧 | `web/tests/reader.spec.ts:81–94` 翻页后切滚动并改 24px，首次 `TypeError`，单独重复 5 次有 4 次在 94 行无 iframe。失败图只有纸色与顶部进度。`web/src/reader.ts:1199–1201,1218–1233,1237–1241,1276–1280` 清节点后等下一帧。 | 保留旧帧至新内容定位完成，按请求关联 `location`，测试同时验证每帧可见文本与最终 CFI。失败证明有空窗，未证明必定永久白屏。 |
| 04　划线时间溢出右边界 | 1280×820、125% 缩放 → 工具 → 划线。`A/native-fresh/highlights.png` 时间末端约 x=1596，卡片右缘约 1575。`reader.rs:1240–1262,1284–1311` 色名胶囊、四色和完整时间同排且不换行。 | 时间单独占次行或按宽度折行，色名移至辅助描述。1024 全宽抽屉反而容得下，需覆盖临界宽度及英文。 |
| 05　手账把内部键当作标签 | `S/journal.png`、`S/prism-mood.png` 中文环境显示 `all / echo / mood / ticket`。`mood_journal.rs:1319–1328` 将键放在首位，`theme_meta.rs:591–597,630–633` 用首项显示、第二项做选择器。另有 `actions.rs:1360,2248–2258` 中文直写。 | 调换参数并使用具名选项，选择器保持稳定。两语言断言可见名称、读屏文本及删除反馈。 |
| 06　首屏仍像管理页 | 新库 `S/shelf.png` 同书试读和书列并列，四栏目、五状态、搜索与导入常驻。手账同时露出日历、呼吸、明信片、更多及筛选。`shelf.rs:49–69,376–407,847–891,931`、`mood_journal.rs:895–986,1319–1369`、`mod.rs:1139–1140,1875–1887`。对照 G90,101–104、T18–24。 | 试读和列表按真实 ID 去重，栏目收至找书，状态随搜索展开，手账辅助动作进更多。T 的菜单预算与后续常驻侧栏设计有差异，应明确版次，不能据预算差异推断功能丢失。 |
| 07　旧票号、模板和诗句经旁路复现 | 无划线且收藏票根时，明信片会取原始 `NO.0001` 标题。含旧 demo 的库里选相关词，FTS 同时索引预写回复并把它当批注。导出手账 Markdown 或 Vault 又写出原诗和模板。`core/store.rs:843,862,870`、`theme_meta.rs:293–299,1478–1489`、`mood_journal.rs:560,640–644`、`core/db.rs:360–375`、`reader.rs:1680–1759`、`core/exporter.rs:249–259`。 | 复用票根识别和来源过滤，检索、展示与可读导出统一，保留可恢复的原始字段、真实书摘和真实信件。 |
| 08　检索失败冒充首次相遇 | 在可丢弃副本让 FTS 查询返回错误，选文。`actions.rs:358–362` 用空集合吞错，`reader.rs:1785–1806` 只显示零命中状态，违反 D159。此项按分支推演。 | 分离失败、无命中和有命中，失败给离线重试，批注仍可操作。 |
| 09　主题边框及书脊漏色 | 在暗色、自定义主题看书架封面和回响分隔。`shelf.rs:171,180,585,594` 固定黑 22%、白 22/24%。`theme_meta.rs:353–365` 暗边框固定 `#e7edf5` 12/22%，`:390–395` 的白线 14/62% 由 `modals.rs:410` 使用。`shelf.rs:1523,1579` 经 `theme_meta.rs:80–86` 浅色直接使用书目色。 | 用当前纸面、墨色与强调色混合派生边框和书脊光影。命中的是半透明细线与局部色条，未观察到大块纯白或纯黑背景。 |
| 10　小宠开关无宠物，装饰帧依旧可触发 | 通用与快捷键 → 开启陪伴小宠 → 手账移鼠或完成呼吸。`themes_view.rs:685–695`、`actions.rs:2140–2147,2248–2258` 仍宣称开启，`theme_meta.rs:339–352` 的 `pet_dock` 没有生产调用。`mod.rs:2135–2143,2477–2484,2593–2595`、`actions.rs:45–48,69–72`、`crates/desktop/src/prism.rs:243–259` 仍允许火花和约 1.2s 尾帧。 | T64–65 明确移除宠物，这里按假开关与残留计，勿恢复 `PetInteract`。保留旧偏好读取，去掉入口、指针跟踪和庆祝触发，更新 `tests.rs:2589` 的旧期望。 |
| 11　未进电台即预热，静止刷新条件过宽 | 普通启动停在书房，`mod.rs:1292–1320` 900ms 创建电台 WebView 并永久每 80ms 调 `tick`。静音启动计时后回书房，`actions.rs:108–112,1623–1634` 面板关闭仍逐秒通知。重新开面板 `mod.rs:2351–2357,2377–2383` 连续请求帧。呼吸期间 `actions.rs:41–54` 即使减动也可每轮通知。后台听电台时 `radio_view.rs:208–214,1034–1053` 电平差大于 0.015 可刷新主窗。 | 首进电台才创建，改用到期事件与结果唤醒，按可见秒数刷新，呼吸和声音只驱动可见控件。80ms 轮询约 12.5 次/秒，不等于实测 12.5 FPS。`radio_view.rs:237–244` 和 `theme_meta.rs:215–222` 在测试或冒烟中跳过生产路径。 |
| 12　默认原生冒烟等待不会必然出现的事件 | 干净数据 1280 起步，普通与 `GLOW_SMOKE_DEFER_OPEN=1` 均在 step 40 超时，`loc_seq=22 target_loc_seq=22`。`smoke.rs:491–496` 已关排版，`:577–580,642–645` 又清抽屉并等更大序号。`actions.rs:1491–1513` 仅抽屉非空发 Restore。 | 直接请求一次带标识的位置同步，按实际就绪和锚点判断。保留默认样书失败回归，不能仅以长章通过替代。 |
| 13　电台视频切换用例不稳定 | 运行 `task test:web`。`web/tests/radio.spec.ts:309–335` 首轮用例超时，日志含关闭 context 超过 300000ms。第二轮等 8000ms 期望 `custom_video` 得到 `none`，失败截图背景黑。单独重跑通过。 | 记录资源响应、解码错误、首帧及引擎状态时序，校验失败回退。现有证据不足以认定所有视频不可播放。 |
| 14　Windows 同步门禁假阴性 | `Taskfile.yml:64–76,139–150` 在此索引上生成后 `git diff` 为 0，`git status --porcelain` 非空，导致两门禁和总任务提早退出。现场 `core.autocrlf=true`，另建同 HEAD 索引复跑通过。 | 固定生成物文本换行策略，分别报告规范化内容、未跟踪文件和索引状态。保留干净检出验证，不在审计中刷新或暂存用户索引。 |
| 15　书摘预览套错主题 | 静夜或自定义暗色 → 展开手账 → 书摘卡。`mood_journal.rs:1704,1842`、`crates/desktop/src/quotecard.rs:63–72` 把 night 合并至 Prism，未识别 ID 使用 Sky，`modals.rs:637–700` 是固定调色板。 | 默认预览继承活动空间，独立样式明确为主动选择，预览与 PNG 共用同一颜色来源。 |

## P2 微交互

| 编号 | 复现与证据 | 建议 |
|---|---|---|
| 01　撤销倒数跳秒或停住 | 删除后观察 `mood_journal.rs:1380–1395`，`as_secs` 向下取整，首帧可为 4。`features.rs:155–159` 只在过期通知，中间秒数靠其他重绘。 | 显示固定“五秒内可撤销”，或仅在可见秒数变化时唤醒，保留完整 5 秒。 |
| 02　画廊首帧空卡 | `S/themes.png` 六张场景卡只有第一张有图，其他五张仅有文字和色点。`themes_view.rs:15–26`、`theme_meta.rs:123–134`、`smoke.rs:677–684` 进入后首轮即截图。不能推断资源永久缺失。 | 首帧先填该主题的纸色预览，等图片就绪再截第二帧并检查加载失败。 |
| 03　禁用注脚解释不易发现 | `A/night-pill.png` 和 `A/light-pill.png` 未命中词典时注脚很淡。`web/src/reader.css:63–64` 整组透明度 0.42，`web/src/reader.ts:575–589` 提示依赖标签。 | 提供键盘和触控都能发现的未收录说明。禁用态与正常辅助文字分开评估。 |

## 34 项能力逐条追踪

按 G47–80 与 T80–113 对齐。下表给可重走的生产路径和绑定，**入口可达只证明能触发**。外部服务、真实设备、语言和重启证据单列，未把函数名、测试直接调动作或框架选择器算成点击。

- `mod.rs:2424–2430,2557–2591` 将四个主页面、设置、侧栏和当前模态放进树。通用按钮在 `theme_meta.rs:1011–1034,1036–1054` 调 `act`，分段控件 `:591–633`，`actions.rs:678–716,2259–2268` 分派至 `perform` 和 `perform_feature`。
- Ctrl+K 经 `mod.rs:2630,2507–2509`、`actions.rs:1802–1807` 到 `modals.rs:940–1398,1778–1825,1401–1421`，点击后关闭浮层并执行。`sidebar.rs:69,146–168,210,262,294` 提供命令、导航、氛围、电台和偏好。设置用 `themes_view.rs:217–289,361–520` 分派。书卡菜单由 `shelf.rs:211,281,647,729` → `actions.rs:2232–2239` → `mod.rs:2589`。
- 阅读页 `reader.rs:244–248,295,317–390,396–450,527–531` 控制工具及抽屉，`:918–927,1101–1104,1186` 分派内容。`mood_journal.rs:799–875,1877–1897` 先区分锁态再组装抽屉、书写及时间线。电台优先走 `radio_view.rs:2288–2309` Web 舞台，`web/src/radio/ui.ts:581–633` 真实事件经 `radio_view.rs:1128–1179` 回到原生。

| 项 | 生产入口与绑定行号 | 执行证据或缺口 |
|---|---|---|
| 01 多格式导入 | `shelf.rs:931` Import，`mod.rs:2514,2526,2637` Ctrl+O / 拖放。TXT 在 `reader.rs:2656–2660` Encoding。 | `actions.rs:803,2172`、`core/library.rs:521–628,656`、`core/formats.rs:147,328`。冒烟实际导入 EPUB，未逐格式真人打开。 |
| 02 PDF | 同 01 文件选择，`core/formats.rs:1314` 自动转换。 | `:492,624,736,823,1190,1243,1266` 覆盖元数据、CMap、双栏、页眉脚与重排。无需独立 Action。 |
| 03 公版馆 | `shelf.rs:857–891,1084–1085,1476,1501,1650–1658` 分类、心情排序、收入或打开。 | `features.rs:1035–1046,1587` → `core/catalog.rs:209–332,340–372`。`A/test-core.log:24` 安装用例通过。 |
| 04 OPDS 1.2 | `shelf.rs:872,890–891,1090–1091,1711,1726–1730,1790,1848` 添加、拉取、移除、下载。 | `features.rs:1118–1166`。`opds_catalog_fetch_downloads_and_imports_epub` 通过，未实连三家服务器。 |
| 05 书目管理 | 书卡更多 `modals.rs:3382–3399` 状态、编辑、封面；`shelf.rs:1050–1069` 保存或取消。 | `features.rs:1064–1114,1818`、`shelf.rs:74–89,846–847` 状态及标签检索。 |
| 06 慢读 | `shelf.rs:867,1087–1088,1176–1186,1211–1214,1295–1311,1356–1364,1395` 剪藏、订阅、拉取、勾选、示范及小报。 | `features.rs:1590–1677`。`A/e2e-isolated.log:659–671` 剪藏与 RSS 合订测试通过。 |
| 07 九空间 | “静默氛围” → 阅读空间 `features.rs:3315–3327,3611–3613`，设置 `themes_view.rs:148,362–372`，Ctrl+K `modals.rs:964–1036`。 | `actions.rs:1812` PickTheme，九套均有色值测量。旧浮层见 P0-10。 |
| 08 DIY 与主题包 | `themes_view.rs:108–118,487–500,967,1080,1509–1583` 编辑、色样、字体、素材、预览、保存、导入导出。 | `actions.rs:1837–1859,1937–1959,1978–2046`，检查包 `features.rs:1508–1535` → `modals.rs:2714–2721` 确认或取消。 |
| 09 昼夜、暖光、减动 | 通用设置 `themes_view.rs:652–682`，排版 `reader.rs:787,1581`，命令 `modals.rs:1227,1245,1353`。 | `features.rs:1474–1506`、`actions.rs:1121,2117–2139`、`web/src/reader.ts:694`。动效例外见 P1-10/11。 |
| 10 导航、模式与位置 | `reader.rs:317–324,472–478,509,974,999,1093,1142–1178,2582–2595` 目录、搜索、翻页、书签和模式。 | `actions.rs:950–965,1041,1442–1474`、`web/src/reader.ts:482,1060,1185`。P0-14、P1-03/12。 |
| 11 划线批注 | `web/src/reader.ts:849–859` 选文，`reader.rs:1262,1378–1385,1424–1445,1826,1863,1903` 改色、编辑、返回、删除。 | `actions.rs:1148–1259,1303–1361`。附加草稿见 `:1330–1345`。删除见 P0-13。 |
| 12 词典 | `web/src/reader.ts:43,575–589,618–634` 离线卡；回响 `reader.rs:1927,1990,2255` → `features.rs:1174–1208`。 | `web/tests/reader.spec.ts:385–415` 断言 112 及边标，复跑通过。P0-06、P1-02。 |
| 13 久别重逢 | `reader.rs:4–34,520–548,606–612` 条件、伴读、收起。重新进工具 → 伴读。 | `features.rs:1169,601–620`。回退风险 P0-05。 |
| 14 图谱与段落共读 | `reader.rs:364,2034,2103,2126,2136`，`features.rs:2319,2348,2368–2389,2690` 切页、选人、更新、取消、海报。 | `actions.rs:1386–1438`、`features.rs:615–683`。P0-02/05/06/09、P1-08。 |
| 15 BYOK 与本地模型 | 偏好 → AI 共读 `themes_view.rs:509` → `features.rs:3849,3898,4046,4104–4117` 预设、发现、保存、测试。 | `features.rs:848–895`。未调用真实付费模型或用户密钥。 |
| 16 已读边界 | 伴读本地预览和更新 `features.rs:612,626–644,2170–2222` 触发。 | `core/book_context.rs:303–350`。P0-04/05/06。`A/test-core.log:7` 的未来章测试未覆盖本次反例。 |
| 17 双轨 TTS | `themes_view.rs:512`、`features.rs:4188,4341–4350` 语音设置。`reader.rs:355,2522` → `features.rs:3004–3038,3070,3142,3209,3284`。 | `TtsPauseResume` 在 `features.rs:739–749` 转 `TtsStart`，非死代码。`:335–350` → `web/src/reader.ts:1343`。`A/e2e-isolated.log:666` 缓存通过。 |
| 18 压低与熄灯 | 听书 `features.rs:3177,3188`，更多 → 计时 `reader.rs:2608`、`modals.rs:1513,1768`。 | `features.rs:332,831–847`、`actions.rs:77–106` 最后 60s 按剩余秒数缩放，归零停止。未实听音量曲线。 |
| 19 六轨混音 | `sidebar.rs:210` → `mod.rs:2581–2583` → `features.rs:3356,3385–3391,3417,3453,3550,3570`。 | `features.rs:556–582`、`theme_meta.rs:695–723`。Rain、Fireplace、Breeze、Cosmos、Train、Piano 也见 `modals.rs:1066–1111`。P0-11。 |
| 20 电台 | `sidebar.rs:262`，Web 入口见上。`radio_view.rs:781,2683,3123,3150,3837,4082,4163,4212,4396` 调频、定时、夜话、收藏、主播和搜索。 | `radio_view.rs:1280–1575,1859–1882`。`S/stdout.log` 有 `radio_ok`。原生冒烟用模拟音频与 GPUI 降级舞台。P1-13。 |
| 21 本地音乐与流 | 电台 → 探索 `web/src/radio/ui.ts:625–628` → `radio_view.rs:1145,3892,3932,4114,4455,4531`。 | `radio_view.rs:1733,1805,1812` 自定义流、移除、选目录。未连接真实第三方流。 |
| 22 随笔手账 | `mood_journal.rs:1065,1157,1167,1172–1238,1283–1357,1425,1795,1849`，回响保存 `reader.rs:1884`。 | `actions.rs:1363,1514–1552,1691–1716`、`modals.rs:576–608`。P0-03/12、P1-05。 |
| 23 4-7-8 | `mood_journal.rs:935,1877–1878,373–409,533`，命令 `modals.rs:1200,1263`。 | `actions.rs:1553–1579,41–54` 起停和 60s 到期。P1-10/11。 |
| 24 静读月历 | `mood_journal.rs:905–921,1879–1880` → `:184–357` 月度日历和近期情绪。 | 直接闭包切换 `__journal_drawer_calendar`，无独立 Action。 |
| 25 明信片 | `mood_journal.rs:953–969,1881–1882,557–626` 换一封或回到书中。 | `theme_meta.rs:293–304`、`actions.rs:832,1713`。P1-07。 |
| 26 完读与 PNG | `modals.rs:3408`、`reader.rs:699,2636` → `modals.rs:2326,2338,2353`，手账重导 `mood_journal.rs:1833`。 | `features.rs:1218–1451`。旧信及书摘可读路径存在，更新与锁态见 P0-07/08。 |
| 27 手账锁 | 更多、锁屏、命令 `mood_journal.rs:706,860`、`modals.rs:1326` → `features.rs:1454–1472`。 | `mood_journal.rs:803–875` 锁屏提前返回。旁路 P0-01/02/08。 |
| 28 导出 | `mood_journal.rs:716,726,737,747`、`modals.rs:3417` 手账、Vault、单书、Notion。 | `actions.rs:1717–1746`、`features.rs:1720,1755,1779–1787` 分别验锁、仅书目、空手账切片。历史输出见 P1-07。 |
| 29 双语 | 通用 → 语言 `themes_view.rs:611,643` → `features.rs:1840`，`web/src/reader.ts:635`。 | `web/tests/reader.spec.ts:802` 英文场景通过，原生 P1-05。 |
| 30 E2EE | 同步 `themes_view.rs:516` → `features.rs:4430,4627,4656–4678,4745–4751,4793–4816` 模式、目录、加密、密钥、立即同步。 | `features.rs:896–987`。`A/e2e-isolated.log:651–662` 四个同步场景通过。P0-03/07。 |
| 31 数据库 | 偏好 → 同步与备份 `themes_view.rs:517` → `features.rs:5066,5074` 修复、刷新。 | `features.rs:1849–1892`，`A/test-core.log:22` 健康诊断和 FTS 修复用例通过。 |
| 32 整包与诊断 | `features.rs:5048,5057,5080` 导出、恢复、报告。 | `features.rs:1893,1960,2016`，`A/test-core.log:92` 加密备份恢复通过。锁态反例 P0-01。 |
| 33 命令、帮助、更新 | `mod.rs:2507–2514,2630–2637`，`themes_view.rs:706,712,773,793`，`modals.rs:1174,1183`。 | `features.rs:2051–2110`，`A/test-ui.log:44`。未下载或安装版本。 |
| 34 移动 C-ABI | `crates/mobile-ffi/src/lib.rs:125–177,203–220,273,321–409,455–507` 导出打开、释放、书目、进度、听书、注脚、检索、重逢、E2EE、健康接口。 | `A/test-core.log:113` 生命周期与同步测试通过，E2E 有 `ffi_progress_boundary_then_desktop_open`。不属于 GPUI；未跑 iOS、Android 真机。 |

## 构建、迁移与自动化取证

### 工作区、源码和二进制

`git status` 首次输出为 `On branch main`、`up to date with 'origin/main'`、`modified: web/dist/radio.js`，无暂存。`git log 24d21f57..HEAD --oneline` 两笔为 `fac11d5`、`790e1b4`。`git diff 24d21f57 --stat` 与 `git diff 24d21f57...HEAD --shortstat` 均为 `24 files changed, 7395 insertions(+), 4016 deletions(-)`。范围含四份设计/说明文档、core 的 echo、桌面十个 app 文件和 prism/quotecard、阅读面三份源码及三份 dist、Playwright 阅读测试。初始 `radio.js` 在 status 可见，但内容 diff 为空。

| 现场命令 | 关键结果和复核 |
|---|---|
| `task check:contracts`、`task check:web-dist` | 均退出 201。两次 `git diff --exit-code` 过，末行 `test -z` 失败。`git diff --exit-code -- web/src/bridge.generated.ts web/dist` 实测 0。`A/check-contracts.log`、`A/check-web-dist.log`。 |
| 临时索引对照 | 在单独 PowerShell 进程设 `$env:GIT_INDEX_FILE=(Join-Path $PWD 'target/cold-eye-1213/check.index')`，执行 `git read-tree HEAD` 后在原工作树重跑两项，分别退出 0、0。未更改用户索引。`A/retry.txt`。 |
| `git ls-files --eol web/dist web/src/bridge.generated.ts`，生成前备份、重建后与 `git show HEAD:<路径>` 比对 | `A/before.txt`、`A/bytes.txt`。七个 dist 重建前后 **7/7 字节相同**。对 HEAD 原始字节 6/7，只有 `radio.css` 为 CRLF 对 LF。桥接重生成后等于 HEAD，现场原桥接为 CRLF，规范化后八文件全部一致。恢复桥接原字节，原 `radio.js` SHA-256 仍为 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`。 |
| 实际嵌入 | `crates/desktop/src/platform.rs:422–434,567–575` 使用编译期字节。以重建文件完整字节在两个 exe 中查找，现有 `target/debug/glow-reading.exe` 的 reader.js / CSS 偏移为 58976979 / 58961579，独立冒烟 exe 为 60221043 / 60205643。两者均含 index.html、reader.js、reader.css、radio.html、radio.js、radio.css 六份完整资源。`reader.js.LEGAL.txt` 是伴随许可文件。未检查其他发行包。 |

因此没有找到 TS 与现场两个二进制的内容漂移。原始字节与工作区检查存在上述区别，不能写成无条件 100% 通过。

### 运行结果

| 命令或证据 | 实际结果 |
|---|---|
| `task test:all` | **201**。`A/test-all.log` 显示 rustfmt、clippy `-D warnings`、`npx tsc --noEmit` 顺序完成，随后停在 `check:contracts`。按 `Taskfile.yml:139–150` 补跑余项，未删例或更改超时。 |
| `task test:core` | 0。`A/test-core.log` 为 core **88**、mobile-ffi **4**，各 0 failed / 0 ignored。PDF 双栏、CMap 与 UTF-16BE、重复页眉脚见该日志 27、29、31 行。 |
| `task test:ui` | 0。`A/test-ui.log` 为 **83 passed; 0 failed; 0 ignored**。含 `tests.rs:2589,3035,4224,4358,4626`。旧宠物测试还要求追踪指针，空闲测试仅验请求计数。 |
| `task test:e2e` | 初次 201，现有 `target/debug/glow-reading.exe` 被在运行的进程占用，Cargo 报 `os error 5`。未结束用户进程。设独立 `CARGO_TARGET_DIR` 为 `A/build`、`CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_BUILD_JOBS=8`，同命令退出 0，`A/e2e-isolated.log:627,638,649,662,671` 五组 2+5+5+4+4，**20 通过、0 忽略**。 |
| `task test:web` 两次 | `A/test-web.log` 首轮 **32/34**，阅读 `web/tests/reader.spec.ts:94` 及电台 `web/tests/radio.spec.ts:169` 失败。`A/again-test-web.log` 第二轮 **33/34**，全 29 项阅读通过，电台 `:335` 失败。两轮都退出 201。 |
| 在 `web/` 定点复测 | `npx playwright test tests/reader.spec.ts:81 --repeat-each=5` 为 **1 过 4 败**，均指向 `:94`。`npx playwright test tests/radio.spec.ts:169` 为 **1 过**。分别见 `A/reflow-retest.log`、`A/radio-retest.log`，输出目录已隔离。 |
| `task smoke:win` | 默认入口同样因锁文件退出 201。随后在上述独立目录 `cargo build -p glow-reading --features smoke-test --locked` 成功。用 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-windows.ps1 -Executable target/cold-eye-1213/build/debug/glow-reading.exe` 运行原脚本，未改 `smoke.rs`。各轮如下。 |

### 原生冒烟分轮

`crates/desktop/src/main.rs:98–117` 可选初始尺寸，`smoke.rs:208–236` 模拟声音和心情，支持额外书。除首次使用脚本默认数据外，后续每轮 `-DataDirectory` 指向各自 `A/` 子目录，`-ArtifactsDirectory target/smoke-check/artifacts`。每轮结束在下一轮覆盖截图前留副本。

| 数据、起步窗口 | 结果、存证位置 |
|---|---|
| 既有冒烟库，1280×820，36pt | 失败 step 57，`A/native-first/`。`wide_restore_probe_failed`，`sameChapter=false`。 |
| 新库默认样书，1280×820；延迟打开再跑一次 | 两次 step 40 超时。`A/native-fresh/`、`A/native-defer/` 均在位置序号 22 等待。两次进入 1024 分支后再返回宽窗。 |
| 原 `target/fixtures/book.epub`，1280×820 | step 34 超时，`A/native-fixture/`。`smoke.rs:435–444` 写死查找“孤独”，该样本没有命中。未归为搜索引擎失败。 |
| 新库默认样书，`GLOW_SMOKE_START_SIZE=1024x720` | 失败 step 61，`A/native-narrow/`。`failure-wide-secondary-restore-webview.txt` 中 `lastFailure` 记录请求 `/6/8`，实际 `cfi` 为 `/6/10`，`endCfi` 已到 `/6/12`。 |
| 新库长章，1024×720 | 只在 `A/long.epub` 测试副本把“今天有些疲惫”替换为“今天有些孤独”，`GLOW_SMOKE_IMPORT` 指向此副本。原夹具未改。退出 **0**，`S/stdout.log` 有 `external_import_ok`、`search_results=1`、`radio_ok`、`branches wide=true narrow=true`、`GLOW_SMOKE_OK`。此轮仅证明该样本可走完全程。 |

### 存档与独立反例

`git diff --exit-code 24d21f57 -- crates/core/src/model.rs crates/core/src/store.rs crates/core/src/bridge.rs` 输出为空，退出 **0**。本次三文件无新增或改型持久化字段，`core/model.rs:1151–1156` 已给昼夜、锁、小宠默认值。`core/store.rs:1260,1388,1425,1856` 的旧 JSON、旧电台设置、SQLite 迁移备份和 v1→v2 用例见 `A/test-core.log:61,64–65,72`。`A/e2e-isolated.log` 的 `v1_state_json_migrates_losslessly_to_v2_sqlite_wal_fts5_across_reopen` 也通过。上述支持已测升级路径，没有覆盖任意受损库。P0-03/07/08 属于运行时语义与历史保真问题。

另用 `A/probe.rs` 链接本次 `A/build/debug/deps` 中的 glow_core，在新库直接调用生产 API。`A/probe.log` 和实际解包结果如下。撤销探针按 UI 的插回原 ID 逻辑复现存储层，没有伪称模拟了完整鼠标点击。

```text
build_spoiler_safe_context(target/fixtures/book.epub)
ch=None    p=None      cutoff=0 tail=1200 excerpt=3514 skipped=1
ch=None    p=Some(0.0) cutoff=0 tail=800  excerpt=814  skipped=1
ch=Some(0) p=Some(0.0) cutoff=0 tail=1200 excerpt=1214 skipped=1
ch=Some(1) p=Some(0.0) cutoff=1 tail=22   excerpt=2249 skipped=0
edit_journal(delete) -> edit_journal(reinsert) -> merge_state_with_snapshot
undo restored=true tombstone=true merged=false
journal_locked=true -> export_full_backup(None) -> 搜索唯一标记
['snapshot.json']
```

### 色值、残留与静帧

全局检索范围为 `crates/` 与 `web/src/`，另以 `git diff 24d21f57` 对照改动。`A/noise.log`、`A/colors.txt`、`A/neutral.log` 保留候选。复核时排除测试、注释、资源声明和纯透明占位。

- 书房 `shelf.rs:45–90,850–891,1077–1091` 未见电台运营横幅，后台音频入口在 `sidebar.rs:20–41,210–262`。英文格式、真实电台名与操作标签未计作装饰性双语。未见书架装饰性全大写眉题或直接 `#001`，原始编号和内部英文键仍见 P1-05/07。
- `core/echo.rs:5–18,21–45` 保留语料和心情模板，选文从 `actions.rs:353–354` 进入空 `passage_echo`，本地随笔 `mood_journal.rs:1212–1223` 存空回复，`:46–54,1251,1297–1310` 隔离 demo。`reader.rs:1998,2310–2315` 限制来源。旧数据旁路见 P1-07。冒烟的模拟回复由 `smoke.rs:208–219` 注入，未算进生产模板。
- 选文划线 `web/src/reader.ts:850–859` 仅 `announceLive`。`actions.rs:418–469,1148–1224,1303–1347` 未见成功 Toast，`:482` 是复制，`:1360` 是删除。`mod.rs:2563–2569` 通用错误/通知出口仍在。`S/radio.png` 的调频通知不属于划线。
- 中性明暗硬编码见 P1-09。另有 `modals.rs:390,495,818,1559,1899,2378,2516,2883,3094,3276`、`features.rs:3707` 与 `themes_view.rs:1199` 固定半透明遮罩，建议收为一套遮罩令牌。`reader.rs:1258`、`modals.rs:1813,1819`、`features.rs:2309,2338`、`theme_meta.rs:1197` 黑色 alpha 为 0。`web/src/reader.css:1–2,14–18,68` 包含启动回退、四色、纸纹和暖滤镜，卡片背景和边框用变量，未发现可见固定纯白、纯黑、灰底或灰边。暗色冷启第一帧未拍到，无法排除启动色过渡。
- `shelf.rs`、`reader.rs`、`mood_journal.rs`、`sidebar.rs` 未查到常驻动画计时器。`mod.rs:2359–2383` 除持续状态外转场为 160/150ms。`web/src/reader.ts:283,361–369,784,962,1226,1533–1559` 是事件调度、超时及防抖，未见常驻 `setInterval`。补测关闭减动，待稳定 1.8 秒后各观察 2 秒，1024 明暗与 540 暗色的顶层 `requestAnimationFrame` 新增均为 0。仅覆盖静态夹具顶层调度，不能代替原生全进程 FPS，P1-11 仍成立。

用 `core/model.rs:988` 的 `themes()` 与 `core/theme.rs:57` 的 `contrast` 实算，顺序为正文、次要文字、强调色相对各自纸面，值为比值的前项。九套原始令牌均高于 T86 的 7、4.5、4.5。叠加透明度、实际控件边界和自定义主题不在此结论内。

| 空间 | 正文 | 辅助 | 强调 | 空间 | 正文 | 辅助 | 强调 |
|---|---:|---:|---:|---|---:|---:|---:|
| forest | 12.69 | 6.43 | 5.80 | paper | 13.75 | 7.17 | 5.48 |
| night | 13.10 | 7.25 | 7.17 | prism | 14.09 | 6.95 | 6.69 |
| totoro | 12.57 | 7.14 | 5.86 | spirited | 13.71 | 8.12 | 5.66 |
| howl | 13.83 | 7.87 | 6.53 | kiki | 13.44 | 7.86 | 5.65 |
| lantern | 14.05 | 8.06 | 6.87 | | | | |

## 逐图走查

以下按文件名合并重复场景。最终 `S/` 共有 22 张 PNG、21 份不同图像（`mood` 和 `journal` 字节相同），已逐图查看。失败轮次额外复核 21 张不同内容的原生截图。`smoke.rs:12–24` 捕获 GPUI 的 `render_to_image`，`reader.rs:397–409` 在 WebView 背后还有骨架。截图未合成 WebView2 子窗口正文，故宽窗只对原生外壳下结论。窄窗消失另有显式隐藏与卸载代码作证。125% 缩放下 1024×720 对应 1280×900 像素。

| 原生截图，省略 `.png` | 视觉结论 |
|---|---|
| `shelf`、`shelf-resume` | 首屏蓝色开读有主次，试读与列表重复。续读页进度与按钮同排，当前书已从列表移除，搜索和导入没有相压。 |
| `reader-1024`、`typography` | 顶部返回、标题、工具和底部翻页均在边界内。排版底板的三个滑条、暖光、恢复和收起可辨，没有压成两行。 |
| `echo-panel` | 左侧 x≈45–904 是空纸，右侧引用可见。宽度 375 物理像素即 300 逻辑像素。按钮未互压，原句所在上下文全部消失，见 P1-01。 |
| `search`、`highlights` | 全宽抽屉的搜索框、结果、四色、时间及四个动作能排下。`A/native-fresh/highlights.png` 的宽窗侧抽屉反而出现时间越界。 |
| `mood`、`journal`、`prism-mood` | 两幅亮色图停在相同呼吸面板与模拟回答，无法证实默认收起态。暗色正文和日期可辨，内部筛选键裸露，回答与时间线重复，见 P1-05。 |
| `themes`、`focus-timer-modal` | 画廊初帧五处空预览。计时选项、步进和启动键均在弹窗内。对比度提示写“最低要求 4.5:1”，低于 T86 官方正文目标，不能用此提示替代九套实算。 |
| `totoro-shelf`、`spirited-shelf`、`howl-shelf`、`kiki-shelf` | 绿、红、紫、棕强调色分别落到导航、续读和筛选，书列文字完整，浅色背景未压住主标题。 |
| `lantern-shelf`、`prism-shelf`、`radio-bg-shelf` | 灯夜暖色与 Prism 冷色的状态、搜索仍可辨，未见大块白底。退台后只见侧栏播放状态，无运营横幅。 |
| `radio`、`radio-drawer`、`radio-pure-glow` | 频段快捷键有站名省略，抽屉可辨完整站名，纯享聚焦光球。`radio` 调频提示悬于底部播放区，是动作反馈。此轮不覆盖真实 WebGL 画面。 |
| `A/native-first/failure-wide-restore`、`A/native-narrow/failure-wide-secondary-restore`、`A/native-fresh/failure-timeout-step-40`、`A/native-fixture/failure-timeout-step-34` | 依次可见 36pt 排版、跨章触发完读、工具已关闭仍等待、搜索空态。对照各轮 `stderr.log` 和同名 context、webview 文件。延迟开启轮复现 step 40。 |

**Playwright 图像。** 仓库 `web/playwright.config.ts:31` 只在失败时截图。`A/web-first/reader-*/test-failed-1.png` 与 `A/reflow-retest/` 四张失败图 SHA-256 前缀同为 `ED48C2E7DA67`，全是纸色空帧。`web/test-results/radio-*/test-failed-1.png` 中前景可见，背景近黑。

补拍用 `A/visual.spec.cjs`、`A/middle.spec.cjs` 走本地 `web/test-server.mjs` 和实际 `dist`，工具条选择按 `web/tests/reader.spec.ts:385–430` 的方式构造范围。首次额外探针误选未收录的“今天”，暗色两例等待禁用按钮超时，见 `A/visual.log`。改为已收录示例后 `A/visual2.log` 3/3，`A/middle.log` 2/2。探针通过只说明取图和事件成立，遮挡由截图及矩形人工复核。

| 补拍图，位于 `A/` | 观察 |
|---|---|
| `light-body.png`、`light-pill.png` | 1024 明色，标题和正文主次清楚。工具条底边 y=163.67，选句上沿 173.67，留约 10px。 |
| `night-pill.png`、`narrow-pill.png`、对应的 `-pill-middle.png` | 1024、540 暗色工具条宽 297.5px，四色和回响均完整，无横向截断。未收录注脚低对比见 P2-03。 |
| `night-foot.png`、`narrow-foot.png` | 页顶选句 y=56–78，注脚从 138 开始，保住选句但覆盖下文。释义、拼音、出处可辨。 |
| `night-foot-middle.png`、`narrow-foot-middle.png` | 换到标题下第一段即覆盖整句，见 P1-02。这是 Web 本地词典卡，与原生回响分别复现。 |

## 放行复核顺序

先让锁态、撤销再同步、同号票、0% 与回退位置反例全部通过，再用原样短章样书及长章各跑宽窄两种起步尺寸。要求选区与纸条同时可见、模式切换无空帧、跨章探针保持原位置，最后在干净 Windows 工作树复跑两门禁、总任务与原生冒烟。当前缺少真实外部服务、移动宿主、全主题逐屏及非测试原生进程长时帧率的实测，不能据静态绑定宣称这些场景验收通过。

<details>
<summary>附录 · 219 个桌面 Action 的逐项引用索引</summary>

枚举范围 `mod.rs:219–456`。排除 `tests.rs`、`smoke.rs`、仅清错的匹配及未挂载的旧子树。每项保留至多两处代表触发引用，按上文页面根和分派说明阅读。`modals.rs:940–1398` 内为命令项。`radio_view.rs` 内含降级舞台和 Web 事件，`actions.rs:140–160` 为正文事件，条件可达不等于所有状态都能执行。无生产路径的六项列在 P0-10/11。另有按 T64 明确应退役的 `PetInteract`，其假开关见 P1-10。`TtsStart` 与 `InspectThemePackage` 通过用户启动的上一动作到达。

| Action | mod.rs 声明行 | 入口或上游 | 处理分支 |
|---|---:|---|---|
| `Page` | 220 | radio_view.rs:2746, radio_view.rs:2793 | actions.rs:725 |
| `Import` | 221 | mod.rs:2514, shelf.rs:426 | actions.rs:803 |
| `Open` | 222 | modals.rs:3370, mood_journal.rs:1824 | actions.rs:831 |
| `OpenAt` | 223 | mood_journal.rs:615, reader.rs:1768 | actions.rs:832 |
| `Remove` | 224 | modals.rs:3426 | actions.rs:842 |
| `ConfirmDestructive` | 225 | modals.rs:620 | actions.rs:849 |
| `Cancel` | 226 | modals.rs:501, modals.rs:556 | actions.rs:919 |
| `DismissNotice` | 227 | modals.rs:21 | actions.rs:920 |
| `DismissError` | 228 | actions.rs:687, modals.rs:19 | actions.rs:924 |
| `ResetShelfFilter` | 229 | shelf.rs:794 | actions.rs:928 |
| `CopySyncPassphrase` | 230 | features.rs:4745 | actions.rs:933 |
| `Mode` | 231 | reader.rs:2582 | actions.rs:950 |
| `Prev` | 232 | mod.rs:2517, reader.rs:472 | actions.rs:960 |
| `Next` | 233 | mod.rs:2519, reader.rs:478 | actions.rs:965 |
| `Focus` | 234 | reader.rs:381, modals.rs:1236 | actions.rs:970 |
| `Toc` | 235 | reader.rs:317, actions.rs:154 | actions.rs:990 |
| `Search` | 236 | mod.rs:2521, reader.rs:324 | actions.rs:996 |
| `SubmitSearch` | 237 | mod.rs:738, reader.rs:999 | actions.rs:1041 |
| `Highlights` | 238 | reader.rs:342 | actions.rs:1076 |
| `Highlight` | 239 | reader.rs:1903 | actions.rs:1148 |
| `HighlightColor` | 240 | reader.rs:1826 | actions.rs:1172 |
| `RecolorHighlight` | 241 | reader.rs:1262 | actions.rs:1192 |
| `EditHighlightNote` | 242 | reader.rs:1434 | actions.rs:1209 |
| `SaveHighlightNote` | 243 | reader.rs:1378, reader.rs:1863 | actions.rs:1225 |
| `CancelHighlightNote` | 244 | reader.rs:1385 | actions.rs:1348 |
| `DeleteHighlight` | 245 | reader.rs:1445 | actions.rs:1351 |
| `SaveEchoToJournal` | 246 | reader.rs:1884 | actions.rs:1363 |
| `AskAiPassage` | 247 | reader.rs:2103 | actions.rs:1386 |
| `CancelAiPassage` | 248 | reader.rs:2034 | actions.rs:1438 |
| `Typography` | 249 | reader.rs:333, reader.rs:798 | actions.rs:1085 |
| `TypeSize` | 251 | 无，见 P0-11 | actions.rs:1088 |
| `TypeLeading` | 253 | 无，见 P0-11 | actions.rs:1099 |
| `TypeWidth` | 255 | 无，见 P0-11 | actions.rs:1110 |
| `ToggleWarmFilter` | 256 | reader.rs:787, reader.rs:1581 | actions.rs:1121 |
| `ResetTypography` | 257 | reader.rs:792, reader.rs:1597 | actions.rs:1133 |
| `Bookmarks` | 258 | reader.rs:2595 | actions.rs:1442 |
| `Bookmark` | 259 | reader.rs:509, reader.rs:1142 | actions.rs:1450 |
| `DeleteBookmark` | 260 | reader.rs:1178 | actions.rs:1467 |
| `Locate` | 261 | reader.rs:974, reader.rs:1093 | actions.rs:1474 |
| `CloseEcho` | 262 | mod.rs:2159, mod.rs:2180 | actions.rs:1491 |
| `Mood` | 263 | mood_journal.rs:1065 | actions.rs:1514 |
| `SubmitMood` | 264 | mood_journal.rs:1157 | actions.rs:1519 |
| `CancelMood` | 265 | mood_journal.rs:1167 | actions.rs:1515 |
| `OpenBreathingRoom` | 266 | modals.rs:1263 | actions.rs:1553 |
| `ToggleBreathing` | 267 | mood_journal.rs:409, mood_journal.rs:533 | actions.rs:1557 |
| `ToggleTimerPicker` | 268 | features.rs:3802, reader.rs:502 | actions.rs:1581 |
| `CloseTimerPicker` | 269 | modals.rs:1565, modals.rs:1615 | actions.rs:1588 |
| `StepCustomTimer` | 270 | modals.rs:1709, modals.rs:1710 | actions.rs:1591 |
| `StartCustomFocusTimer` | 271 | mod.rs:795, modals.rs:1768 | actions.rs:1606 |
| `ToggleTimerWithAudio` | 272 | modals.rs:1742 | actions.rs:1603 |
| `StartFocusTimer` | 273 | modals.rs:1513, modals.rs:1218 | actions.rs:1623 |
| `StopFocusTimer` | 274 | modals.rs:1758 | actions.rs:1659 |
| `Favorite` | 275 | mood_journal.rs:1795 | actions.rs:1691 |
| `DeleteEntry` | 276 | mood_journal.rs:1849 | actions.rs:1698 |
| `ClearJournal` | 277 | mood_journal.rs:755 | actions.rs:1705 |
| `ShelfFilter` | 278 | shelf.rs:847 | actions.rs:1712 |
| `NextRediscovery` | 279 | mood_journal.rs:626 | actions.rs:1713 |
| `JournalFilter` | 280 | mood_journal.rs:1328, mood_journal.rs:1357 | actions.rs:1716 |
| `ExportJournalMarkdown` | 281 | mood_journal.rs:716, modals.rs:1317 | actions.rs:1717 |
| `OpenQuoteCard` | 282 | mood_journal.rs:1842, reader.rs:1440 | actions.rs:1747 |
| `QuoteCardStyle` | 283 | modals.rs:709 | actions.rs:1750 |
| `SaveQuoteCardPng` | 284 | modals.rs:918 | actions.rs:1755 |
| `CopyQuoteCardText` | 285 | modals.rs:928 | actions.rs:1783 |
| `CloseQuoteCard` | 286 | modals.rs:824, modals.rs:873 | actions.rs:1799 |
| `TogglePalette` | 287 | mod.rs:2508, modals.rs:2979 | actions.rs:1802 |
| `ClosePalette` | 288 | modals.rs:1905, modals.rs:1977 | actions.rs:1809 |
| `PickTheme` | 289 | features.rs:3612, themes_view.rs:148 | actions.rs:1812 |
| `EditTheme` | 290 | themes_view.rs:500 | actions.rs:1837 |
| `PreviewTheme` | 291 | themes_view.rs:1564 | actions.rs:1937 |
| `SaveTheme` | 292 | themes_view.rs:1571 | actions.rs:1944 |
| `CancelTheme` | 293 | themes_view.rs:1371 | actions.rs:1959 |
| `RequestCloseThemeEditor` | 294 | mod.rs:2146, themes_view.rs:1207 | actions.rs:1861 |
| `KeepEditingTheme` | 295 | themes_view.rs:1359 | actions.rs:1868 |
| `SelectDraftFont` | 296 | themes_view.rs:1080 | actions.rs:1871 |
| `SetDraftSwatch` | 297 | themes_view.rs:967 | actions.rs:1882 |
| `ResetTheme` | 298 | themes_view.rs:1578 | actions.rs:1970 |
| `ImportTheme` | 299 | themes_view.rs:487 | actions.rs:1978 |
| `ExportTheme` | 300 | themes_view.rs:493 | actions.rs:1999 |
| `Asset` | 301 | themes_view.rs:1512, themes_view.rs:1518 | actions.rs:2046 |
| `Audio` | 302 | features.rs:3570, modals.rs:1057 | actions.rs:2072 |
| `Soundscape` | 303 | modals.rs:1066, modals.rs:1075 | actions.rs:2091 |
| `AudioVolume` | 305 | 无，见 P0-11 | actions.rs:2105 |
| `ReducedMotion` | 306 | themes_view.rs:1531 | actions.rs:2117 |
| `ToggleFlow` | 307 | themes_view.rs:682, modals.rs:1245 | actions.rs:2122 |
| `PetInteract` | 308 | 旧宠物子树未挂载，见 P1-10 | actions.rs:2140 |
| `RevealSpoiler` | 309 | reader.rs:295, reader.rs:1927 | actions.rs:2148 |
| `Privacy` | 310 | modals.rs:223, modals.rs:326 | actions.rs:2168 |
| `Encoding` | 311 | reader.rs:2656, reader.rs:2660 | actions.rs:2172 |
| `ToggleMixer` | 313 | sidebar.rs:210, modals.rs:1120 | features.rs:556 |
| `CloseMixer` | 314 | features.rs:3709, features.rs:3833 | features.rs:563 |
| `SetMixTrack` | 315 | features.rs:3417 | features.rs:566 |
| `ApplyMixRecipe` | 316 | features.rs:3356 | features.rs:582 |
| `ToggleCompanion` | 318 | reader.rs:364, reader.rs:606 | features.rs:601 |
| `CompanionTab` | 319 | features.rs:2319, features.rs:2348 | features.rs:615 |
| `SelectCharacter` | 320 | features.rs:2690 | features.rs:623 |
| `RefreshCompanion` | 321 | features.rs:2379 | features.rs:626 |
| `CancelCompanion` | 322 | features.rs:2368 | features.rs:645 |
| `OpenCompanionPoster` | 323 | features.rs:2389 | features.rs:649 |
| `ToggleTtsDrawer` | 325 | reader.rs:355, reader.rs:2522 | features.rs:694 |
| `TtsStart` | 326 | features.rs:3019 → 739–749 | features.rs:702 |
| `TtsPauseResume` | 327 | features.rs:3019 | features.rs:739 |
| `TtsStop` | 328 | features.rs:3038 | features.rs:752 |
| `TtsPrev` | 329 | features.rs:3004 | features.rs:765 |
| `TtsNext` | 330 | features.rs:3029 | features.rs:773 |
| `TtsVoice` | 331 | features.rs:3070 | features.rs:782 |
| `TtsRate` | 332 | features.rs:3142 | features.rs:823 |
| `TtsToggleDuck` | 333 | features.rs:3177 | features.rs:831 |
| `TtsToggleSleepTimer` | 334 | features.rs:3188 | features.rs:842 |
| `SelectAiPreset` | 336 | features.rs:3898 | features.rs:848 |
| `PickDiscoveredModel` | 337 | features.rs:4046 | features.rs:862 |
| `SaveAiSettings` | 338 | features.rs:4104 | features.rs:869 |
| `TestAiConnection` | 339 | features.rs:4117 | features.rs:877 |
| `SelectSyncMode` | 341 | features.rs:4430 | features.rs:896 |
| `PickSyncFolder` | 342 | features.rs:4627 | features.rs:900 |
| `ToggleSyncBooks` | 343 | features.rs:4667 | features.rs:919 |
| `ToggleSyncOnExit` | 344 | features.rs:4678 | features.rs:923 |
| `SaveSyncSettings` | 345 | features.rs:4816 | features.rs:959 |
| `TestSyncConnection` | 346 | features.rs:4807 | features.rs:970 |
| `RunSyncNow` | 347 | features.rs:4793, modals.rs:1147 | features.rs:987 |
| `RadioTogglePlay` | 349 | radio_view.rs:2585, radio_view.rs:3699 | radio_view.rs:1280 |
| `RadioTuneStation` | 350 | radio_view.rs:3198, radio_view.rs:3983 | radio_view.rs:1305 |
| `RadioTuneMhz` | 351 | radio_view.rs:781, radio_view.rs:1166 | radio_view.rs:1321 |
| `RadioPrevStation` | 352 | radio_view.rs:855, radio_view.rs:2565 | radio_view.rs:1330 |
| `RadioNextStation` | 353 | radio_view.rs:857, radio_view.rs:2605 | radio_view.rs:1356 |
| `RadioNextSegment` | 354 | radio_view.rs:3123, radio_view.rs:1131 | radio_view.rs:1378 |
| `RadioToggleFavorite` | 355 | radio_view.rs:3321, radio_view.rs:4082 | radio_view.rs:1386 |
| `RadioLampColor` | 356 | radio_view.rs:3553, radio_view.rs:1176 | radio_view.rs:1415 |
| `RadioLampMode` | 357 | radio_view.rs:3594, radio_view.rs:1179 | radio_view.rs:1432 |
| `RadioVolume` | 358 | radio_view.rs:3764, radio_view.rs:3802 | radio_view.rs:1460 |
| `RadioSetVolume` | 359 | radio_view.rs:802, radio_view.rs:1172 | radio_view.rs:1469 |
| `RadioTogglePureGlow` | 360 | radio_view.rs:2479, radio_view.rs:2495 | radio_view.rs:1477 |
| `RadioToggleImmersive` | 361 | radio_view.rs:2832, radio_view.rs:1139 | radio_view.rs:1486 |
| `RadioToggleVisualMode` | 362 | radio_view.rs:3645 | radio_view.rs:1495 |
| `RadioCycleSleepTimer` | 363 | radio_view.rs:2683, radio_view.rs:1133 | radio_view.rs:1515 |
| `RadioToggleDrawer` | 364 | radio_view.rs:3837, radio_view.rs:1145 | radio_view.rs:1558 |
| `RadioCloseDrawer` | 365 | radio_view.rs:4551, radio_view.rs:4608 | radio_view.rs:1566 |
| `RadioDrawerTab` | 366 | radio_view.rs:3932 | radio_view.rs:1569 |
| `RadioToggleFavFilter` | 367 | radio_view.rs:4212 | radio_view.rs:1572 |
| `RadioSearchSubmit` | 368 | mod.rs:923, radio_view.rs:4396 | radio_view.rs:1575 |
| `RadioSearchTag` | 369 | radio_view.rs:4265 | radio_view.rs:1603 |
| `RadioPreviewHit` | 370 | radio_view.rs:4332 | radio_view.rs:1627 |
| `RadioAddHit` | 371 | radio_view.rs:4351 | radio_view.rs:1663 |
| `RadioAddCustomStream` | 372 | mod.rs:998, radio_view.rs:4455 | radio_view.rs:1733 |
| `RadioRemoveCustomStation` | 373 | radio_view.rs:4114 | radio_view.rs:1805 |
| `RadioPickLocalFolder` | 374 | radio_view.rs:4531 | radio_view.rs:1812 |
| `RadioSetHostVoice` | 375 | radio_view.rs:4163 | radio_view.rs:1859 |
| `RadioSaveLineToJournal` | 376 | radio_view.rs:3150, radio_view.rs:1142 | radio_view.rs:1882 |
| `RadioPickCustomBackdrop` | 377 | web/src/radio/ui.ts:632 → radio_view.rs:1156 | radio_view.rs:1928 |
| `RadioClearCustomBackdrop` | 378 | web/src/radio/ui.ts:633 → radio_view.rs:1159 | radio_view.rs:2036 |
| `OnboardingStep` | 380 | modals.rs:149, modals.rs:215 | features.rs:1025 |
| `OnboardingPickCatalog` | 381 | modals.rs:246 | features.rs:1028 |
| `ShelfTab` | 382 | shelf.rs:434, shelf.rs:891 | features.rs:1035 |
| `ShelfMoodPick` | 383 | shelf.rs:1501 | features.rs:1039 |
| `InstallCatalogBook` | 384 | shelf.rs:403, shelf.rs:1650 | features.rs:1046 |
| `CycleBookStatus` | 385 | modals.rs:3382 | features.rs:1064 |
| `EditBookMeta` | 386 | modals.rs:3391 | features.rs:1084 |
| `SaveBookMeta` | 387 | shelf.rs:1050 | features.rs:1098 |
| `CancelBookMeta` | 388 | shelf.rs:1069 | features.rs:1114 |
| `OpdsAddFeed` | 389 | shelf.rs:1790 | features.rs:1118 |
| `OpdsRemoveFeed` | 390 | shelf.rs:1730 | features.rs:1128 |
| `OpdsFetchFeed` | 391 | shelf.rs:1711, shelf.rs:1726 | features.rs:1132 |
| `OpdsImportEntry` | 392 | shelf.rs:1848 | features.rs:1148 |
| `DismissReunion` | 393 | reader.rs:612 | features.rs:1169 |
| `OpenFootnote` | 394 | reader.rs:1990 | features.rs:1174 |
| `AskAiFootnote` | 395 | reader.rs:2255 | features.rs:1183 |
| `CloseFootnote` | 396 | reader.rs:2264 | features.rs:1211 |
| `OpenCompletionModal` | 397 | modals.rs:3408, reader.rs:699 | features.rs:1218 |
| `GenerateAiCompletionLetter` | 398 | modals.rs:2353 | features.rs:1223 |
| `ConfirmCompleteBook` | 399 | modals.rs:2326 | features.rs:1263 |
| `SaveCompletionTicketPng` | 400 | modals.rs:2338 | features.rs:1322 |
| `SaveJournalTicketPng` | 401 | mood_journal.rs:1833 | features.rs:1375 |
| `CloseCompletionModal` | 402 | modals.rs:2270, modals.rs:2384 | features.rs:1451 |
| `ToggleJournalLock` | 403 | mood_journal.rs:706, mood_journal.rs:860 | features.rs:1454 |
| `ToggleDaylightAuto` | 404 | features.rs:3682, themes_view.rs:660 | features.rs:1474 |
| `InspectThemePackage` | 406 | themes_view.rs:487 → actions.rs:1989 | features.rs:1508 |
| `ConfirmImportThemePackage` | 407 | modals.rs:2714 | features.rs:1519 |
| `CancelImportThemePackage` | 408 | modals.rs:2522, modals.rs:2557 | features.rs:1532 |
| `EditCustomTheme` | 409 | themes_view.rs:108 | actions.rs:1845 |
| `ExportCustomTheme` | 410 | themes_view.rs:113 | actions.rs:2022 |
| `DeleteCustomTheme` | 411 | themes_view.rs:118 | features.rs:1535 |
| `TtsProvider` | 412 | features.rs:3209, features.rs:4188 | features.rs:1542 |
| `SaveTtsSettings` | 413 | features.rs:4341 | features.rs:1555 |
| `TtsClearCache` | 414 | features.rs:3284, features.rs:4350 | features.rs:1579 |
| `CatalogCategory` | 415 | shelf.rs:1476 | features.rs:1587 |
| `ClipWebUrl` | 417 | mod.rs:976, shelf.rs:1176 | features.rs:1590 |
| `RssAddFeed` | 418 | shelf.rs:1395 | features.rs:1607 |
| `RssRemoveFeed` | 419 | shelf.rs:1214 | features.rs:1617 |
| `RssFetchFeed` | 420 | shelf.rs:1211 | features.rs:1621 |
| `RssImportItem` | 421 | shelf.rs:1304, shelf.rs:1311 | features.rs:1637 |
| `RssToggleSelect` | 422 | shelf.rs:1295 | features.rs:1658 |
| `LoadDemoSlowReadFeed` | 423 | shelf.rs:1356 | features.rs:1663 |
| `CompileWeekendDigest` | 424 | shelf.rs:1364 | features.rs:1677 |
| `ExportObsidianVault` | 425 | mood_journal.rs:726 | features.rs:1720 |
| `ExportNotionCsv` | 426 | mood_journal.rs:747 | features.rs:1755 |
| `ExportBookMarkdown` | 427 | modals.rs:3417, mood_journal.rs:737 | features.rs:1779 |
| `ReplaceBookCover` | 428 | modals.rs:3399, shelf.rs:1058 | features.rs:1818 |
| `SetLocale` | 429 | themes_view.rs:611, themes_view.rs:643 | features.rs:1840 |
| `ToggleSyncE2ee` | 431 | features.rs:4656 | features.rs:927 |
| `GenerateSyncPassphrase` | 432 | features.rs:4751 | features.rs:945 |
| `RefreshDiagnostics` | 433 | features.rs:5074 | features.rs:1849 |
| `RepairDatabase` | 434 | features.rs:5066, modals.rs:1165 | features.rs:1870 |
| `ExportFullBackup` | 435 | features.rs:5048, modals.rs:1156 | features.rs:1893 |
| `ImportFullBackup` | 436 | features.rs:5057 | features.rs:1960 |
| `ExportDiagnosticsReport` | 437 | features.rs:5080 | features.rs:2016 |
| `ToggleShortcuts` | 439 | mod.rs:2511, themes_view.rs:706 | features.rs:2051 |
| `CloseShortcuts` | 440 | modals.rs:2889, modals.rs:2941 | features.rs:2058 |
| `CheckForUpdates` | 441 | themes_view.rs:773, modals.rs:1183 | features.rs:2061 |
| `OpenUpdateDownload` | 442 | themes_view.rs:793 | features.rs:2102 |
| `ToggleThemePopover` | 445 | 无，见 P0-10 | actions.rs:2222 |
| `CloseThemePopover` | 446 | 仅死子树，见 P0-10 | actions.rs:2229 |
| `OpenBookMenu` | 447 | shelf.rs:211, shelf.rs:281 | actions.rs:2232 |
| `CloseBookMenu` | 448 | modals.rs:3282, modals.rs:3352 | actions.rs:2239 |
| `ToggleReaderTools` | 449 | reader.rs:390 | actions.rs:2242 |
| `ToggleShowCompanions` | 450 | themes_view.rs:693 | actions.rs:2248 |
| `ExitFocus` | 451 | mod.rs:2166, actions.rs:153 | actions.rs:979 |
| `SettingsTab` | 452 | themes_view.rs:289 | actions.rs:1904 |
| `OpenSettingsTab` | 453 | features.rs:2872, features.rs:3289 | actions.rs:1907 |
| `ToggleSidebar` | 454 | mod.rs:2524, sidebar.rs:113 | actions.rs:1911 |
| `AmbientPopoverTab` | 455 | features.rs:3326 | actions.rs:1934 |

</details>
