# Lane · token-drift（设计令牌漂移门禁）

分支 `lane/token-drift`，worktree `E:/wt/token-drift`。

## 做了什么

1. **新增 `scripts/check-token-drift.mjs`**（零依赖，Node ≥ 22，只读，不改任何主题代码）：
   - 复用 `scripts/tokens-build.mjs` 的 `loadTokens()` / `spaceIds()` 读同一棵令牌树，避免第二套解析。
   - 自己实现 Rust 源码 tokenizer（正确跳过行/块注释、字符串、原始字符串、字符字面量与生命周期），再按**结构**定位：struct 字面量字段、`fn` 体、`if / else if / else` 链、`match` 分支。结构与登记不符即报错退出（退出码 2），不退化成全文搜十六进制。
   - 颜色写法支持 `"#RRGGBB"` 字符串、`0xRRGGBB` 整数字面量（可带后缀与下划线）、`rgb(0xRRGGBB)` / `rgb(十进制)`；被检查的表达式里必须**恰好一个**颜色候选，0 个或多个都报错。
   - 覆盖令牌真源里**全部 65 个颜色令牌**（以真源为准，不写死清单）：九套空间 × backdrop/paper/ink/muted/accent（45）、输入边界色 3、双极性语义色 6、四色墨痕 8、电台三色 3。
   - 覆盖规则：每个颜色令牌要么被逐一比对，要么在脚本的 `EXEMPT` 里显式登记并写明原因；登记指向不存在的令牌会失败（防豁免腐烂）。
   - 退出码：0 全一致 / 1 漂移或未覆盖 / 2 解析失败。默认打印「令牌值 vs 代码值 + 文件:行」的完整对照表，`--quiet` 只打印汇总与漂移明细。

2. **锚点登记（按代码实际写法，不按任务书的猜测）**
   - 九套空间：`crates/core/src/model.rs` 的 `impl Default for Theme`（forest）与 `pub fn themes()`（其余八套，`..Theme::default()` 继承按结构解析）。Rust 字段名 `background/paper/text/muted/accent` ↔ 令牌槽位 `backdrop/paper/ink/muted/accent`。
   - 输入边界色：`crates/desktop/src/app/theme_meta.rs` 的 `input_border_hex()` 里 `let preferred = if … else if matches!(…) … else …;`。门禁不只比颜色，还比**分配关系**：每套空间按 `com.glow.polarity` / `com.glow.borderVariant` 落到哪个分支必须与令牌声明一致。
   - 语义色：同文件的 `danger_hex` / `success_hex` / `warning_hex` 的 `if self.is_dark() { 暗 } else { 亮 }`。
   - 墨痕：`highlight_color_hex`（亮）与 `highlight_color_hex_for`（暗分支的 match）；并断言后者的亮色分支**不含颜色字面量且复用** `highlight_color_hex`，防止形成双真源。
   - 电台：`crates/desktop/src/app/radio_view.rs` 的 `radio_boot_stage()` 内的内联字面量（walnut / paper-text）。

3. **`Taskfile.yml`**：新增 `check:tokens`（`node scripts/check-token-drift.mjs`），并追加到 `test:all` 末尾（只追加一行，未改任何其它 task）。

4. **`docs/DESIGN_REVIEW.md`**：补 §6「令牌漂移门禁」——什么时候跑、失败意味着什么（退出码 1 vs 2 的不同含义）、派生色的例外口径。

5. **首跑结果：0 处漂移**（70 个槽位逐一相等），因此没有需要裁决的漂移项，也没有改动任何主题代码。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `node scripts/check-token-drift.mjs` | **通过**：70 个槽位、0 处漂移；65 个颜色令牌、1 个显式豁免、0 个未覆盖；退出码 0 |
| `task check:tokens` | 通过（`task --list` 已能看到新 task） |
| `node scripts/tokens-build.mjs --check` | 通过：生成物与真源一致 |
| `node scripts/check-contrast.mjs` | 通过：218 组合、0 不达标、65 个颜色令牌 0 未覆盖 |
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy -p glow-core --all-targets --locked -- -D warnings` | 干净（本轮无 Rust 改动） |
| `git diff --stat` | 只动 `Taskfile.yml`、`docs/DESIGN_REVIEW.md`，新增 `scripts/check-token-drift.mjs` |

门禁末行输出：

```
[check-token-drift] 70 个槽位逐一比对（9 套空间）；0 处漂移；65 个颜色令牌，1 个显式豁免，0 个未覆盖。
[check-token-drift] OK: 手写 Rust 常量与设计令牌真源逐一相等。
```

**非空转验证**（在系统临时目录里复制 `scripts/ + design/tokens/ + 三个 Rust 文件` 后改副本，仓库本身零改动）：

| 注入的故障 | 结果 |
|---|---|
| `model.rs` 的 forest `muted` 改成 `#425F7E` | 退出码 1，漂移明细指向 `color.space.forest.muted`（model.rs:1254） |
| `theme_meta.rs` 的 danger 亮色改成 `0xb43d2d` | 退出码 1，指向 `color.semantic.danger.light`（theme_meta.rs:62） |
| `radio_view.rs` 的胡桃底改成 `0x16110f` | 退出码 1，`color.radio.walnut` 报「代码 缺失」 |
| 令牌侧把 `color.border.warm` 改成 `#7b736b` | 退出码 1，三套暖调空间各报一行 |
| 令牌侧新增一个没有锚点的颜色令牌 | 退出码 1，报「既未校验也未登记豁免」 |
| 把 `let preferred` 改名（结构破坏） | 退出码 2，「解析失败：找不到 let preferred」 |

## 风险与未完成项

1. **任务书的前提与代码不符（已按实际处理）**：九套空间的配色常量不在 `crates/core/src/theme.rs`（那里只有 WCAG 工具函数与主题包校验），而在 `crates/core/src/model.rs`。门禁按实际位置登记；`docs/lanes/web-quality.md` 里「`crates/core/src/theme.rs` 的主题表」这句迁移清单同样需要更正。
2. **本门禁之外的重复副本（真实漂移面，未纳入）**：
   - `crates/desktop/src/platform.rs:579/589/594` 与 `crates/desktop/src/quotecard.rs:165-169` 各自又抄了一份 forest 五色作为 `unwrap_or` 回退；
   - `crates/desktop/src/app/themes_view.rs:85-89` 另有一份 danger 双极性副本；
   - `crates/desktop/src/app/tests.rs:9994-9996` 的墨痕数组是测试断言（会随主题代码一起失败，可不纳入）。
   这些副本若单独漂移，本门禁不会报错。
3. **电台两色是内联字面量**：只能做「函数作用域内存在性」断言——值漂移必然失败，但若同一函数里另出现一个同值字面量则可能漏报。彻底解法是给它们命名常量或接线令牌。
4. **Web 侧副本不在范围内**：`web/src/reader.css` / `reader.ts` / `radio/radio.css` 的手写值仍由 web-quality lane 的迁移清单负责。
5. **未接线令牌**：门禁只做「手写常量 == 令牌」，没有让主题代码消费 `tokens.generated.rs`（按指令避免双真源）。
6. `check:contrast` 与 `tokens-build --check` 仍未进 `test:all` / `ci`（web-quality lane 的遗留项，本轮未扩范围）。

## 需要主会话裁决的事项

1. **是否把门禁扩展到第 2 条列出的回退副本**（platform.rs / quotecard.rs / themes_view.rs）。扩展需要给 `unwrap_or(0x…)` 与嵌套 match 分支再登记两类锚点，会增加脚本复杂度；也可以改为裁决「接线令牌后删除这些回退」。
2. **`color.radio.lamp-amber` 的豁免是否接受**：Rust 侧原生舞台灯色是 `RadioLampColor::palette()` 的四档派生色，与 DESIGN §6.2 的灯琥珀不是同一个东西。是维持豁免，还是要求原生舞台也改用令牌灯琥珀（属主题代码改动，超出本 lane）。
3. **是否把 `check:tokens` 也挂进 `ci` task**（本轮按「只追加到 `test:all`」执行，`ci` 未动）。
4. **更正 `docs/lanes/web-quality.md` 的迁移清单措辞**（主题表在 `model.rs` 而非 `theme.rs`）——是否由本 lane 顺手改，还是留给 web-quality lane。
