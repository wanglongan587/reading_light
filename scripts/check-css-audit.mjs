#!/usr/bin/env node
// 零依赖 CSS/HTML 反 slop 审计：把 AGENTS.md §1 / §2 与 DESIGN.md §2.3 的「不许这么写」变成可执行断言。
//
// 背景：现有四道令牌门禁（tokens-build / check-contrast / check-token-drift / a11y）都是**令牌级或规则级**，
// 没有一道检查「web/src 里手写的颜色、曲线、时长、圆角、字体是否越界」。本脚本只读 web/src，不改任何文件。
//
// 规则（--list-rules 可列）：
//   hand-written-color   手写色值：#rgb/#rrggbb/#rrggbbaa 与 rgb()/rgba()/hsl()/hsla() 字面量（颜色必须走 var(--…) 或 color-mix）
//   hardcoded-easing     硬编码曲线：cubic-bezier(...) 不在 v2.5 令牌表三条曲线内，或用了 ease / ease-in / ease-out / ease-in-out 关键字
//   hardcoded-duration   硬编码时长：transition* / animation* 声明里的时长不是 0 / 100ms / 140ms（AGENTS §2.1 v2.5 令牌表）
//   transition-all       transition: all / transition-property: all（AGENTS §2.2 明令禁止）
//   radius-out-of-range  圆角越界：px 圆角既不是 0、也不在 6–8px、也不是整圆（≥ 999px 或 50%）（DESIGN §2.3）
//   banned-font          禁用字体：Inter / SimSun / Times New Roman / Georgia / Garamond / Palatino（AGENTS §1.5）
//   important-override   !important（AGENTS §2.2 的「禁止 transition: all」同类：靠覆盖压过规格的写法要逐条登记）
//   cream-palette        暖纸面 / 米色色值（与 impeccable 目录的 cream-palette tell 同名；本项目是**既定品牌识别**，
//                        规则保留只为让豁免表能带理由地登记这处冲突，见 design/slop-exemptions.json）
//
// 不扫描：web/src/tokens.generated.css、web/src/bridge.generated.ts（生成物）、web/src/radio/shaders/**
//（GLSL 常量不是 CSS 颜色，来源由 scripts/check-shader-origin.mjs 覆盖）。
//
// 豁免：design/slop-exemptions.json，每条 {rule, file, match?, count?, reason, deleteWhen}。
//   file = 仓库相对路径（POSIX 分隔）或 "*"；match = 命中值子串（大小写不敏感）；count = 基线条数。
//   现状条数 > count → 新增违规（FAIL）；< count 或一条都匹配不到 → 豁免腐烂（FAIL）；指向不存在的规则 → FAIL。
//   豁免表必须与现状逐条对齐：修掉违规后要同步调低 count 或删除该条。
//
// 退出码：0 = 无违规且豁免表对齐；1 = 有未被豁免的违规 / 豁免腐烂 / 豁免表非法；2 = 读取或解析失败。
//
// 用法：node scripts/check-css-audit.mjs [--root <目录>] [--exemptions <文件>] [--no-exemptions] [--json] [--quiet] [--list-rules]

import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = fileURLToPath(new URL('..', import.meta.url));
const DEFAULT_ROOT = path.join(REPO_ROOT, 'web', 'src');
const DEFAULT_EXEMPTIONS = path.join(REPO_ROOT, 'design', 'slop-exemptions.json');

const SCAN_EXTENSIONS = new Set(['.css', '.ts', '.html']);
const SKIP_FILES = new Set(['tokens.generated.css', 'bridge.generated.ts']);
const SKIP_DIRS = [path.join('radio', 'shaders')];

/** v2.5 令牌表（AGENTS §2.1）：进入 140ms / 退出 100ms。 */
const ALLOWED_DURATIONS_MS = new Set([0, 100, 140]);
/** 三条令牌曲线，归一化后比较（去空格、去前导零）。 */
const ALLOWED_EASINGS = new Set(['cubic-bezier(.22,1,.36,1)', 'cubic-bezier(.2,0,.38,.9)', 'cubic-bezier(.2,0,1,.9)']);
const EASE_KEYWORDS = /\b(ease|ease-in|ease-out|ease-in-out)\b/g;
const BANNED_FONTS = /\b(Inter|SimSun|Times New Roman|Georgia|Garamond|Palatino)\b/i;
/** 圆角：0、6–8px、整圆（≥ 999px / 50% / 100%）合法。 */
const RADIUS_MIN = 6;
const RADIUS_MAX = 8;
const RADIUS_FULL = 999;

const RULES = [
  { id: 'hand-written-color', summary: '手写色值（必须走 var(--…) 或 color-mix）' },
  { id: 'hardcoded-easing', summary: '硬编码缓动曲线（必须用 --ease-out / --ease-move / --ease-exit）' },
  { id: 'hardcoded-duration', summary: '硬编码时长（只允许 0 / 100ms / 140ms）' },
  { id: 'transition-all', summary: 'transition: all / transition-property: all' },
  { id: 'radius-out-of-range', summary: '圆角越界（0、6–8px、整圆之外）' },
  { id: 'banned-font', summary: '禁用字体（Inter / SimSun / Times New Roman / Georgia / Garamond / Palatino）' },
  { id: 'important-override', summary: '!important 覆盖' },
  { id: 'cream-palette', summary: '暖纸面 / 米色色值（本项目既定品牌识别，保留规则以登记冲突豁免）' },
];
const RULE_IDS = new Set(RULES.map((rule) => rule.id));

function parseArgs(argv) {
  const options = { root: DEFAULT_ROOT, exemptions: DEFAULT_EXEMPTIONS, useExemptions: true, json: false, quiet: false, listRules: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--json') options.json = true;
    else if (arg === '--quiet') options.quiet = true;
    else if (arg === '--list-rules') options.listRules = true;
    else if (arg === '--no-exemptions') options.useExemptions = false;
    else if (arg === '--root') {
      const value = argv[i + 1];
      if (!value) throw new Error('--root 需要一个目录参数');
      options.root = path.resolve(value);
      i += 1;
    } else if (arg === '--exemptions') {
      const value = argv[i + 1];
      if (!value) throw new Error('--exemptions 需要一个文件参数');
      options.exemptions = path.resolve(value);
      i += 1;
    } else {
      throw new Error(`未知参数：${arg}`);
    }
  }
  return options;
}

function toPosix(value) {
  return value.split(path.sep).join('/');
}

function collectFiles(root) {
  const files = [];
  const stack = [root];
  while (stack.length > 0) {
    const dir = stack.pop();
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      const rel = toPosix(path.relative(root, full));
      if (entry.isDirectory()) {
        if (SKIP_DIRS.some((skip) => rel === skip || rel.startsWith(`${skip}/`))) continue;
        stack.push(full);
        continue;
      }
      if (!entry.isFile()) continue;
      if (!SCAN_EXTENSIONS.has(path.extname(entry.name).toLowerCase())) continue;
      if (SKIP_FILES.has(entry.name)) continue;
      files.push({ full, rel });
    }
  }
  return files.sort((a, b) => (a.rel < b.rel ? -1 : a.rel > b.rel ? 1 : 0));
}

/** 十六进制 → HSL（0–360 / 0–1 / 0–1），只用于 cream-palette 判定。 */
function hexToHsl(hex) {
  const value = hex.replace('#', '');
  const full = value.length === 3 || value.length === 4 ? value.slice(0, 3).split('').map((c) => c + c).join('') : value.slice(0, 6);
  const r = parseInt(full.slice(0, 2), 16) / 255;
  const g = parseInt(full.slice(2, 4), 16) / 255;
  const b = parseInt(full.slice(4, 6), 16) / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return { h: 0, s: 0, l };
  const s = d / (1 - Math.abs(2 * l - 1));
  let h;
  if (max === r) h = ((g - b) / d) % 6;
  else if (max === g) h = (b - r) / d + 2;
  else h = (r - g) / d + 4;
  h *= 60;
  if (h < 0) h += 360;
  return { h, s, l };
}

/** 暖纸面 / 米色：色相 20–55°、饱和度 8–60%、亮度 ≥ 65%（本仓库命中的是电台暖纸面与暖灰墨色）。 */
function isCream(hex) {
  const { h, s, l } = hexToHsl(hex);
  return h >= 20 && h <= 55 && s >= 0.08 && s <= 0.6 && l >= 0.65;
}

/** 颜色命中判定：CSS 里必须处在声明值位置（冒号在最近一个 `{` 之后），TS / HTML 里必须整段带引号。 */
function isColorContext(line, index, length, isCss) {
  if (isCss) {
    const colon = line.lastIndexOf(':', index);
    const brace = line.lastIndexOf('{', index);
    return colon > brace;
  }
  const before = line[index - 1];
  const after = line[index + length];
  return (before === "'" || before === '"') && (after === "'" || after === '"');
}

function normalizeEasing(text) {
  return text.replace(/\s+/g, '').replace(/0\./g, '.');
}

function scanLine(rel, lineNumber, line, isCss, findings) {
  const push = (rule, value, snippet) => findings.push({ rule, file: rel, line: lineNumber, value, snippet: snippet.trim().slice(0, 160) });

  // 1) 手写色值 + cream-palette
  for (const match of line.matchAll(/(?<![\w$])#([0-9a-fA-F]{3,8})(?![\w])/g)) {
    const digits = match[1];
    if (![3, 4, 6, 8].includes(digits.length)) continue;
    if (!isColorContext(line, match.index, match[0].length, isCss)) continue;
    const value = `#${digits.toLowerCase()}`;
    push('hand-written-color', value, line.slice(Math.max(0, match.index - 40), match.index + 40));
    if (isCream(value)) push('cream-palette', value, line.slice(Math.max(0, match.index - 40), match.index + 40));
  }
  for (const match of line.matchAll(/\b(rgba?|hsla?)\(\s*[0-9.]/gi)) {
    push('hand-written-color', match[0].toLowerCase(), line.slice(Math.max(0, match.index - 40), match.index + 60));
  }

  // 2) transition* / animation* 声明：时长、曲线、transition: all
  for (const match of line.matchAll(/(?:^|[;{,\s])['"]?(transition|animation)(-[a-z-]+)?['"]?\s*:\s*([^;{}\n]+)/gi)) {
    const property = `${match[1]}${match[2] ?? ''}`.toLowerCase();
    const rawValue = match[3];
    const value = rawValue.replace(/var\(--[a-z0-9-]+\)/gi, '');
    if (property === 'transition' || property === 'transition-property') {
      if (/(?:^|[\s,])all(?:$|[\s,])/.test(value)) push('transition-all', property, rawValue);
    }
    for (const duration of value.matchAll(/(\d*\.?\d+)(ms|s)\b/g)) {
      const ms = duration[2] === 's' ? Number(duration[1]) * 1000 : Number(duration[1]);
      if (ALLOWED_DURATIONS_MS.has(ms)) continue;
      push('hardcoded-duration', `${duration[1]}${duration[2]}`, `${property}: ${rawValue}`);
    }
    for (const easing of value.matchAll(/cubic-bezier\([^)]*\)/g)) {
      if (!ALLOWED_EASINGS.has(normalizeEasing(easing[0]))) push('hardcoded-easing', easing[0], `${property}: ${rawValue}`);
    }
    for (const keyword of value.matchAll(EASE_KEYWORDS)) {
      push('hardcoded-easing', keyword[0], `${property}: ${rawValue}`);
    }
  }

  // 3) 圆角
  for (const match of line.matchAll(/border(?:-(?:top|bottom)-(?:left|right)|-(?:start|end)-(?:start|end))?-radius['"]?\s*:\s*([^;{}\n]+)/gi)) {
    for (const token of match[1].split(/[\s/]+/)) {
      const px = token.match(/^(\d*\.?\d+)px$/i);
      if (!px) continue;
      const value = Number(px[1]);
      if (value === 0) continue;
      if (value >= RADIUS_FULL) continue; // 整圆 / 胶囊
      if (value >= RADIUS_MIN && value <= RADIUS_MAX) continue;
      push('radius-out-of-range', token.toLowerCase(), `border-radius: ${match[1]}`);
    }
  }

  // 4) 禁用字体（只在提到 font 的行里判，避免把普通单词算进去）
  if (/font/i.test(line)) {
    const font = line.match(BANNED_FONTS);
    if (font) push('banned-font', font[0], line);
  }

  // 5) !important
  for (const match of line.matchAll(/!important/gi)) {
    push('important-override', '!important', line.slice(Math.max(0, match.index - 60), match.index + 20));
  }
}

function readExemptions(file) {
  const parsed = JSON.parse(readFileSync(file, 'utf8'));
  if (!parsed || parsed.schema !== 1 || !Array.isArray(parsed.exemptions)) {
    throw new Error(`豁免表结构不符（需要 schema=1 与 exemptions 数组）：${file}`);
  }
  return parsed.exemptions;
}

/** 校验豁免表本身；返回非法条目（直接算违规）。 */
function validateExemptions(exemptions, exemptionsRel) {
  const problems = [];
  const seen = new Set();
  exemptions.forEach((entry, index) => {
    const where = `${exemptionsRel}#${index}`;
    if (!entry || typeof entry !== 'object') {
      problems.push(`${where}：不是对象`);
      return;
    }
    if (!RULE_IDS.has(entry.rule)) {
      problems.push(`${where}：指向不存在的规则 ${JSON.stringify(entry.rule)}`);
      return;
    }
    if (typeof entry.file !== 'string' || entry.file.length === 0) problems.push(`${where}：缺 file`);
    if (typeof entry.reason !== 'string' || entry.reason.trim().length === 0) problems.push(`${where}：缺 reason`);
    if (typeof entry.deleteWhen !== 'string' || entry.deleteWhen.trim().length === 0) problems.push(`${where}：缺 deleteWhen`);
    if (entry.count !== undefined && (!Number.isInteger(entry.count) || entry.count < 0)) {
      problems.push(`${where}：count 必须是非负整数`);
    }
    const key = `${entry.rule}|${entry.file}|${entry.match ?? ''}`;
    if (seen.has(key)) problems.push(`${where}：与前面的条目重复（rule+file+match 相同）`);
    seen.add(key);
  });
  return problems;
}

function applyExemptions(findings, exemptions) {
  const violations = [];
  const exempted = [];
  const stale = [];
  const byEntry = exemptions.map((entry) => ({ entry, matched: [] }));

  for (const finding of findings) {
    const candidates = byEntry.filter(({ entry }) => {
      if (entry.rule !== finding.rule) return false;
      if (entry.file !== '*' && entry.file !== finding.file) return false;
      if (entry.match !== undefined && !finding.value.toLowerCase().includes(String(entry.match).toLowerCase())) return false;
      return true;
    });
    // 优先用带 match 的条目，其次按声明顺序。
    candidates.sort((a, b) => (b.entry.match === undefined ? 0 : 1) - (a.entry.match === undefined ? 0 : 1));
    const target = candidates[0];
    if (!target) {
      violations.push(finding);
      continue;
    }
    target.matched.push(finding);
  }

  for (const { entry, matched } of byEntry) {
    if (entry.count === undefined) {
      if (matched.length === 0) stale.push({ entry, reason: '一条都没匹配到（豁免腐烂）' });
      exempted.push(...matched);
      continue;
    }
    if (matched.length < entry.count) {
      stale.push({ entry, reason: `基线 ${entry.count} 条，现在只有 ${matched.length} 条（豁免可收紧）` });
    }
    exempted.push(...matched.slice(0, entry.count));
    violations.push(...matched.slice(entry.count));
  }

  return { violations, exempted, stale };
}

async function main() {
  const options = parseArgs(process.argv.slice(2));

  if (options.listRules) {
    for (const rule of RULES) console.log(`${rule.id}\t${rule.summary}`);
    process.exit(0);
  }

  let files;
  try {
    files = collectFiles(options.root);
  } catch (error) {
    console.error(`[check-css-audit] 读取失败：${options.root}（${error.message}）`);
    process.exit(2);
  }
  if (files.length === 0) {
    console.error(`[check-css-audit] 读取失败：${options.root} 下没有可扫描的 .css / .ts / .html`);
    process.exit(2);
  }

  const findings = [];
  for (const file of files) {
    let text;
    try {
      text = readFileSync(file.full, 'utf8');
    } catch (error) {
      console.error(`[check-css-audit] 读取失败：${file.rel}（${error.message}）`);
      process.exit(2);
    }
    const rel = toPosix(path.relative(REPO_ROOT, file.full));
    const isCss = file.rel.endsWith('.css');
    text.split(/\r?\n/).forEach((line, index) => scanLine(rel, index + 1, line, isCss, findings));
  }

  let exemptions = [];
  let exemptionProblems = [];
  const exemptionsRel = toPosix(path.relative(REPO_ROOT, options.exemptions));
  if (options.useExemptions) {
    try {
      exemptions = readExemptions(options.exemptions);
    } catch (error) {
      console.error(`[check-css-audit] 读取失败：${options.exemptions}（${error.message}）`);
      process.exit(2);
    }
    exemptionProblems = validateExemptions(exemptions, exemptionsRel);
  }

  const { violations, exempted, stale } = options.useExemptions
    ? applyExemptions(findings, exemptions)
    : { violations: findings, exempted: [], stale: [] };

  const failing = violations.length + stale.length + exemptionProblems.length;
  const out = failing > 0 ? console.error : console.log;

  if (options.json) {
    console.log(JSON.stringify({ files: files.length, findings, violations, exempted, stale, exemptionProblems }, null, 2));
  } else {
    if (!options.quiet || failing > 0) {
      for (const finding of violations) {
        out(`[check-css-audit] FAIL ${finding.file}:${finding.line} ${finding.rule} ${finding.value} — ${finding.snippet}`);
      }
      for (const item of stale) {
        out(`[check-css-audit] FAIL 豁免腐烂 ${item.entry.rule} ${item.entry.file}：${item.reason}`);
      }
      for (const problem of exemptionProblems) out(`[check-css-audit] FAIL 豁免表 ${problem}`);
    }
    if (!options.quiet) {
      for (const finding of exempted) {
        console.log(`[check-css-audit] EXEMPT ${finding.file}:${finding.line} ${finding.rule} ${finding.value}`);
      }
    }
    out(
      `[check-css-audit] 扫描 ${files.length} 个文件；命中 ${findings.length} 处；豁免 ${exempted.length} 处；违规 ${violations.length} 处；豁免腐烂 ${stale.length} 条；豁免表问题 ${exemptionProblems.length} 条。`,
    );
    if (failing > 0) {
      out(
        '[check-css-audit] 修法：把颜色改成 var(--…) / color-mix、曲线与时长改成令牌、圆角收回 6–8px；确认是既定现状就逐条登记进 design/slop-exemptions.json（带 reason 与 deleteWhen）。',
      );
    } else {
      out('[check-css-audit] OK: 无未被豁免的违规，且豁免表与现状逐条对齐。');
    }
  }

  process.exit(failing > 0 ? 1 : 0);
}

try {
  await main();
} catch (error) {
  console.error(`[check-css-audit] 读取失败：${error.message}`);
  process.exit(2);
}
