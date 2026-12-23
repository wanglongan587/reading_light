#!/usr/bin/env node
// 零依赖文案门禁：把 DESIGN.md §9 第 4 / 5 条与 §2.3 的「不许这么写」变成可执行断言。
//
// 背景：现有门禁里没有一道检查**面向读者的文案**——宣称类禁用词（§9.4）、绩效化禁用词（§9.5）、
// 按钮长度与标点、中西文空格（clreq ≤ 1/4 汉字宽，且 WebView2 的 text-autospace 不可用、空格只能写在字符串里）
// 全部靠人工评审。本脚本只读，不改任何文件。
//
// 扫描面（默认）：
//   A 类「界面文案源」（跑全部规则）
//     1. web/src/shared/i18n.ts 的 `RadioCopy` 接口 / `ZH_COPY` / `EN_COPY` 三张键集合必须一致且值非空
//     2. crates/core/src/i18n.rs 的 `(Locale::ZhCn|EnUs, "key") => "值"` 匹配臂：zh / en 键集合必须一致
//     3. crates/core/src/**、crates/desktop/src/**（跳过 tests.rs 与 tests/ 目录）里的 `tr(zh, en)` /
//        `pick(locale, zh, en)` 成对字符串字面量
//   B 类「可见字符串」（只跑 banned-claim）
//     4. 上述 Rust 文件里的全部字符串字面量
//     5. web/src/**/*.ts 的字符串字面量（跳过 *.generated.ts）与 web/src/**/*.html 的文本节点
//
// 规则（--list-rules 可列）：
//   key-parity        zh / en 同 key（i18n.ts 三张表、i18n.rs 匹配臂），值不得为空
//   banned-claim      宣称类禁用词（DESIGN §9.4）：护眼 / 助眠 / 减压 / 恢复注意力 / 放松大脑 / 正念疗效 /
//                     研究表明 / 疗愈 / 脑波 / 432 Hz，及英文对应词
//   perf-word         绩效化与催促禁用词（DESIGN §9.5）：太棒了 / 恭喜 / 加油 / 坚持 / 连续 / 打卡 / 排名 / 超过了
//   cjk-spacing       中西文之间缺空格、超过一个空格（含全角空格）、字符串首尾空格（clreq：≤ 1/4 汉字宽，行首行尾不加）
//   label-punctuation 按钮与标签不加句号；按钮 / 标签末尾不加句号、冒号等收尾标点；中文文案不用感叹号
//   button-length     按钮文字最多两三个短词（ZH ≤ 6 字 / EN ≤ 3 词；阈值来自 R26 S3，DESIGN §9.5 只写「最多两三个短词」）
//
// 按钮 / 标签的判定（不猜长度，只看声明）：
//   - web/src/shared/i18n.ts：`web/src/radio/index.html` 里 `<button>` 标签上或内部的 `data-i18n-text` 键
//     （排除 preset 卡片里的 `*Desc` 副行，那是按钮内的说明文字）+ ui.ts 动态写入的 EXTRA_BUTTON_KEYS；
//     键名以 `Label` / `Title` 结尾的按标签处理。
//   - Rust：`self.button(...)` / `button_with_icon(...)` / `button_with_id(...)` / `button_with_icon_id(...)`
//     括号内第一对 `tr()` / `pick()` 算按钮文字；`render_switch_setting_row(...)` 里的第一对算标签。
//   - 其余文案（状态句、提示、错误）**不**套用「短字符串 = 按钮」的启发式：状态句本来就该有句号。
//
// 已知局限（写进 docs/lanes/copy-gate.md）：HTML 只扫文本节点、不扫属性值；`web/src/radio/ui.ts` 里
// lane 私有的 `RADIO_LOCAL_COPY` 表没有做 key-parity（不是 `ZH_COPY` / `EN_COPY` 形态）。
//
// 豁免：design/copy-exemptions.json，每条 {rule, file, match?, count?, reason, deleteWhen}。
//   file = 仓库相对路径（POSIX 分隔）或 "*"；match = 命中值子串（大小写不敏感）；count = 基线条数。
//   现状条数 > count → 新增违规（FAIL）；< count 或一条都匹配不到 → 豁免腐烂（FAIL）；指向不存在的规则 → FAIL。
//
// 退出码：0 = 无违规且豁免表对齐；1 = 有未被豁免的违规 / 豁免腐烂 / 豁免表非法；2 = 读取或解析失败。
//
// 用法：node scripts/check-copy.mjs [--exemptions <文件>] [--no-exemptions] [--target <文件>] [--json] [--quiet] [--list-rules]

import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = fileURLToPath(new URL('..', import.meta.url));
const DEFAULT_EXEMPTIONS = path.join(REPO_ROOT, 'design', 'copy-exemptions.json');

const RUST_ROOTS = ['crates/core/src', 'crates/desktop/src'];
const WEB_ROOT = 'web/src';
const SKIP_RUST_FILES = new Set(['tests.rs']);
const SKIP_WEB_FILES = new Set(['bridge.generated.ts', 'tokens.generated.css']);
const SKIP_WEB_DIRS = ['radio/shaders'];

/** ui.ts 动态写入按钮文字、index.html 里没有 data-i18n-text 的键。 */
const EXTRA_BUTTON_KEYS = ['unfreezeFrame', 'dismissHint', 'dismissToast'];

const RULES = [
  { id: 'key-parity', summary: 'zh / en 同 key（i18n.ts 三张表、i18n.rs 匹配臂），值不得为空' },
  { id: 'banned-claim', summary: '宣称类禁用词（DESIGN §9.4）' },
  { id: 'perf-word', summary: '绩效化与催促禁用词（DESIGN §9.5）' },
  { id: 'cjk-spacing', summary: '中西文空格：缺空格 / 超过一个空格 / 首尾空格' },
  { id: 'label-punctuation', summary: '按钮与标签不加句号；按钮 / 标签末尾不加收尾标点；中文不用感叹号' },
  { id: 'button-length', summary: '按钮文字最多两三个短词（ZH ≤ 6 字 / EN ≤ 3 词）' },
];
const RULE_IDS = new Set(RULES.map((rule) => rule.id));

/** DESIGN §9.4 宣称类禁用词（中文侧逐字）。 */
const BANNED_ZH = [
  '护眼',
  '助眠',
  '减压',
  '恢复注意力',
  '放松大脑',
  '正念疗效',
  '研究表明',
  '疗愈',
  '脑波',
  '432 Hz',
  '432Hz',
];
/** 同一批词的英文对应（整词、大小写不敏感）。 */
const BANNED_EN = [
  'eye-care',
  'eye care',
  'eye comfort',
  'sleep aid',
  'helps you sleep',
  'fall asleep',
  'reduces stress',
  'stress relief',
  'restores focus',
  'restore your focus',
  'relax your brain',
  'mindfulness therapy',
  'studies show',
  'research shows',
  'healing',
  'therapeutic',
  'brainwave',
  'binaural',
  '432 hz',
  '432hz',
];
/** DESIGN §9.5 绩效化与催促禁用词。 */
const PERF_ZH = ['太棒了', '恭喜', '加油', '坚持', '连续', '打卡', '排名', '超过了'];
const PERF_EN = ['streak', 'streaks', 'leaderboard', 'congrats', 'congratulations', 'keep it up', 'you beat', 'ranking', 'ranked'];

const BUTTON_ZH_MAX_CHARS = 6;
const BUTTON_EN_MAX_WORDS = 3;
const TERMINAL_PUNCTUATION_RE = /[。．.！!？?：:；;]$/u;

const CJK_RE = /[\u3400-\u4DBF\u4E00-\u9FFF\uF900-\uFAFF]/;
const LATIN_RE = /[A-Za-z0-9]/;

function parseArgs(argv) {
  const options = { exemptions: DEFAULT_EXEMPTIONS, useExemptions: true, targets: [], json: false, quiet: false, listRules: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--json') options.json = true;
    else if (arg === '--quiet') options.quiet = true;
    else if (arg === '--list-rules') options.listRules = true;
    else if (arg === '--no-exemptions') options.useExemptions = false;
    else if (arg === '--exemptions' || arg === '--target') {
      const value = argv[i + 1];
      if (!value) throw new Error(`${arg} 需要一个参数`);
      if (arg === '--exemptions') options.exemptions = path.resolve(value);
      else options.targets.push(path.resolve(value));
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

function lineOf(text, index) {
  let line = 1;
  for (let i = 0; i < index && i < text.length; i += 1) {
    if (text[i] === '\n') line += 1;
  }
  return line;
}

/**
 * 走一遍源码，取出字符串字面量（含起止偏移与行号），并返回同长度的 masked 文本：
 * 字符串内容与注释内容一律替换成空格（保留换行），后面的括号配对与正则匹配因此不会误伤。
 */
function tokenize(text, lang) {
  const masked = text.split('');
  const literals = [];
  const blank = (from, to) => {
    for (let k = from; k < to && k < masked.length; k += 1) {
      if (masked[k] !== '\n') masked[k] = ' ';
    }
  };
  let line = 1;
  let i = 0;
  let prevSignificant = '';
  const n = text.length;
  while (i < n) {
    const ch = text[i];
    if (ch === '\n') {
      line += 1;
      i += 1;
      continue;
    }
    const next = text[i + 1];
    if (ch === '/' && next === '/') {
      const start = i;
      while (i < n && text[i] !== '\n') i += 1;
      blank(start, i);
      continue;
    }
    if (ch === '/' && next === '*') {
      const start = i;
      i += 2;
      while (i < n && !(text[i] === '*' && text[i + 1] === '/')) {
        if (text[i] === '\n') line += 1;
        i += 1;
      }
      i = Math.min(n, i + 2);
      blank(start, i);
      continue;
    }
    if (lang === 'ts' && ch === '/' && '([,=:[!&|?{};+-*%<>~^'.includes(prevSignificant)) {
      // 正则字面量：里面可能有引号（`/^['"]|['"]$/g`），不跳过就会把后面的代码吞成一个假字符串。
      const start = i;
      let j = i + 1;
      let inClass = false;
      while (j < n && text[j] !== '\n') {
        if (text[j] === '\\') {
          j += 2;
          continue;
        }
        if (text[j] === '[') inClass = true;
        else if (text[j] === ']') inClass = false;
        else if (text[j] === '/' && !inClass) break;
        j += 1;
      }
      i = Math.min(n, j + 1);
      blank(start, i);
      prevSignificant = '/';
      continue;
    }
    if (lang === 'rust' && ch === "'") {
      // 字符字面量或生命周期：都不是文案，整体跳过。
      if (next === '\\') {
        let j = i + 2;
        while (j < n && text[j] !== "'" && text[j] !== '\n') j += 1;
        i = j + 1;
        continue;
      }
      i += text[i + 2] === "'" ? 3 : 1;
      continue;
    }
    let quote = null;
    let rawHashes = 0;
    if (ch === '"') quote = '"';
    else if (lang === 'ts' && (ch === "'" || ch === '`')) quote = ch;
    else if (lang === 'rust' && ch === 'r' && (next === '"' || next === '#')) {
      let j = i + 1;
      while (text[j] === '#') {
        rawHashes += 1;
        j += 1;
      }
      if (text[j] === '"') {
        quote = '"';
        i = j;
      }
    }
    if (quote === null) {
      if (!/\s/.test(ch)) prevSignificant = ch;
      i += 1;
      continue;
    }
    const start = i;
    const startLine = line;
    i += 1;
    let value = '';
    if (rawHashes > 0) {
      const terminator = `"${'#'.repeat(rawHashes)}`;
      while (i < n && text.slice(i, i + terminator.length) !== terminator) {
        if (text[i] === '\n') line += 1;
        value += text[i];
        i += 1;
      }
      i = Math.min(n, i + terminator.length);
    } else {
      while (i < n && text[i] !== quote) {
        if (text[i] === '\\') {
          value += text[i] + (text[i + 1] ?? '');
          if (text[i + 1] === '\n') line += 1;
          i += 2;
          continue;
        }
        if (text[i] === '\n') line += 1;
        value += text[i];
        i += 1;
      }
      i += 1;
    }
    blank(start, i);
    literals.push({ value, line: startLine, index: start, end: i });
    prevSignificant = quote;
  }
  return { literals, masked: masked.join('') };
}

function matchingParen(masked, open) {
  let depth = 0;
  for (let i = open; i < masked.length; i += 1) {
    if (masked[i] === '(') depth += 1;
    else if (masked[i] === ')') {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return masked.length;
}

/** `tr(zh, en)` / `pick(locale, zh, en)`：取调用括号内的前两个字符串字面量当一对。 */
function extractRustCopyPairs(text) {
  const { literals, masked } = tokenize(text, 'rust');
  const pairs = [];
  const callRe = /\b(?:tr|pick)\s*\(/g;
  let match;
  while ((match = callRe.exec(masked)) !== null) {
    const open = match.index + match[0].length - 1;
    const close = matchingParen(masked, open);
    const inside = literals.filter((literal) => literal.index > open && literal.index < close).slice(0, 2);
    if (inside.length === 2) pairs.push({ zh: inside[0], en: inside[1], callIndex: open });
  }
  return { pairs, masked };
}

/** 括号内第一对 `tr()` / `pick()` 的调用下标：按钮 / 标签声明点。 */
function firstPairCallIn(masked, pairs, callRe) {
  const marked = new Set();
  let match;
  while ((match = callRe.exec(masked)) !== null) {
    const open = match.index + match[0].length - 1;
    const close = matchingParen(masked, open);
    const first = pairs.find((pair) => pair.callIndex > open && pair.callIndex < close);
    if (first) marked.add(first.callIndex);
  }
  return marked;
}

const RUST_BUTTON_CALLS = /\b(?:button|button_with_icon|button_with_id|button_with_icon_id)\s*\(/g;
const RUST_LABEL_CALLS = /\brender_switch_setting_row\s*\(/g;

/** i18n.rs 的 `(Locale::ZhCn, "key") => "值"` 匹配臂。 */
function extractRustLocaleArms(text) {
  const arms = [];
  const re = /\(\s*Locale::(ZhCn|EnUs)\s*,\s*"((?:[^"\\]|\\.)*)"\s*\)\s*=>\s*"((?:[^"\\]|\\.)*)"/g;
  let match;
  while ((match = re.exec(text)) !== null) {
    arms.push({ locale: match[1], key: match[2], value: match[3], line: lineOf(text, match.index) });
  }
  return arms;
}

/** `const NAME ... = { ... }` 的顶层 `key: value` 条目（值可以是字符串或箭头函数）。 */
function extractTsTableEntries(text, name) {
  const decl = new RegExp(`const\\s+${name}\\b[^=]*=`).exec(text);
  if (!decl) return null;
  const { masked } = tokenize(text, 'ts');
  const open = masked.indexOf('{', decl.index + decl[0].length);
  if (open < 0) return null;
  let depth = 0;
  let close = -1;
  for (let i = open; i < masked.length; i += 1) {
    if (masked[i] === '{') depth += 1;
    else if (masked[i] === '}') {
      depth -= 1;
      if (depth === 0) {
        close = i;
        break;
      }
    }
  }
  if (close < 0) return null;
  const rawLines = text.slice(open + 1, close).split(/\r?\n/);
  const maskedLines = masked.slice(open + 1, close).split(/\r?\n/);
  const baseLine = lineOf(text, open + 1);
  const entries = [];
  let current = null;
  let inner = 0;
  rawLines.forEach((rawLine, index) => {
    const key = inner === 0 ? /^\s*([A-Za-z_$][\w$]*)\s*:/.exec(maskedLines[index]) : null;
    if (key) {
      if (current) entries.push(current);
      current = { key: key[1], line: baseLine + index, text: rawLine };
    } else if (current) {
      current.text += `\n${rawLine}`;
    }
    for (const ch of maskedLines[index]) {
      if (ch === '{') inner += 1;
      else if (ch === '}') inner -= 1;
    }
  });
  if (current) entries.push(current);
  return entries.map((entry) => {
    const literals = tokenize(entry.text, 'ts').literals;
    return { key: entry.key, line: entry.line, value: literals.map((literal) => literal.value).join('') };
  });
}

/** `export interface RadioCopy { key: type; }` 的键。 */
function extractTsInterfaceKeys(text, name) {
  const decl = new RegExp(`interface\\s+${name}\\b[^{]*\\{`).exec(text);
  if (!decl) return null;
  const open = decl.index + decl[0].length - 1;
  let depth = 0;
  let close = -1;
  for (let i = open; i < text.length; i += 1) {
    if (text[i] === '{') depth += 1;
    else if (text[i] === '}') {
      depth -= 1;
      if (depth === 0) {
        close = i;
        break;
      }
    }
  }
  const body = text.slice(open + 1, close);
  const keys = [];
  for (const line of body.split(/\r?\n/)) {
    const match = /^\s*([A-Za-z_$][\w$]*)\s*[?]?:/.exec(line.replace(/\/\*.*?\*\//g, ''));
    if (match) keys.push(match[1]);
  }
  return keys;
}

/** HTML 文本节点（去掉注释、script / style 与标签）。 */
function extractHtmlTextNodes(text) {
  // 去掉注释 / script / style / 标签时保留被删片段里的换行数，文本节点的行号才能对回原文件。
  const keepLines = (chunk) => '\n'.repeat(chunk.split('\n').length - 1);
  const stripped = text
    .replace(/<!--[\s\S]*?-->/g, keepLines)
    .replace(/<script[\s\S]*?<\/script>/g, keepLines)
    .replace(/<style[\s\S]*?<\/style>/g, keepLines)
    .replace(/<[^>]+>/g, keepLines);
  const nodes = [];
  stripped.split(/\r?\n/).forEach((raw, index) => {
    const value = raw.trim();
    if (value.length > 0) nodes.push({ value, line: index + 1 });
  });
  return nodes;
}

/** index.html 里 `<button>` 标签上或内部的 `data-i18n-text` 键 = 可见按钮文字（preset 卡片里的 `*Desc` 副行不算）。 */
function collectButtonKeys(htmlPath) {
  const keys = new Set(EXTRA_BUTTON_KEYS);
  if (!existsSync(htmlPath)) return keys;
  const text = readFileSync(htmlPath, 'utf8');
  for (const match of text.matchAll(/<button\b([^>]*)>([\s\S]*?)<\/button>/g)) {
    for (const source of [match[1], match[2]]) {
      for (const inner of source.matchAll(/data-i18n-text="([A-Za-z_$][\w$]*)"/g)) {
        if (!/Desc$/.test(inner[1])) keys.add(inner[1]);
      }
    }
  }
  return keys;
}

function hasCjk(value) {
  return CJK_RE.test(value);
}

/** 去掉占位符、转义序列与地址，便于长度 / 空格判定；占位符换成中性符，避免把 `${x}` 当成中西文边界。 */
function neutralize(value) {
  return value
    .replace(/\$\{[^}]*\}/g, '\u0001')
    .replace(/\{[^{}]*\}/g, '\u0001')
    .replace(/\\[nrt0\\"']/g, '\u0001')
    .replace(/https?:\/\/\S+/g, '\u0001')
    .replace(/%[a-zA-Z]/g, '\u0001');
}

function countWords(value) {
  return value.trim().split(/\s+/).filter((token) => token.length > 0).length;
}

function visibleLength(value) {
  return [...neutralize(value).replace(/\s+/g, '')].length;
}

function matchBanned(value, list, wordBoundary) {
  const hits = [];
  for (const word of list) {
    if (!wordBoundary) {
      if (value.includes(word)) hits.push(word);
      continue;
    }
    const escaped = word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const re = new RegExp(`(?<![A-Za-z])${escaped}(?![A-Za-z])`, 'i');
    const match = re.exec(value);
    if (match) hits.push(match[0]);
  }
  return hits;
}

/** 中西文空格检查：返回违规描述数组。 */
function cjkSpacingProblems(value) {
  const problems = [];
  const text = neutralize(value);
  if (/^\s|\s$/u.test(value) || value.includes('\u3000')) problems.push({ kind: 'edge-or-fullwidth', sample: value.trim().slice(0, 24) });
  for (let i = 0; i + 1 < text.length; i += 1) {
    const a = text[i];
    const b = text[i + 1];
    if (a === '\u0001' || b === '\u0001') continue;
    const cjkThenLatin = CJK_RE.test(a) && LATIN_RE.test(b);
    const latinThenCjk = LATIN_RE.test(a) && CJK_RE.test(b);
    if (cjkThenLatin || latinThenCjk) {
      problems.push({ kind: 'missing-space', sample: text.slice(Math.max(0, i - 6), i + 8).replace(/\n/g, ' ') });
      i += 1;
      continue;
    }
    if (CJK_RE.test(a) && b === ' ') {
      let run = 0;
      while (text[i + 1 + run] === ' ') run += 1;
      const after = text[i + 1 + run];
      if (run > 1 && after && LATIN_RE.test(after)) {
        problems.push({ kind: 'too-wide-space', sample: text.slice(Math.max(0, i - 4), i + run + 6) });
        i += run;
      }
    }
  }
  return problems;
}

/** 代码形态的字面量（路径、地址、选择器、标识符）不是文案，B 类扫描里跳过。 */
function looksLikeCodeLiteral(value) {
  const text = value.trim();
  if (text.length === 0) return true;
  if (/^[\w.@~-]*\/[\w./@-]+$/.test(text)) return true;
  if (/\.(glsl|ts|tsx|js|mjs|css|json|png|jpe?g|svg|webp|woff2?|ttf|mp3|ogg|wav)$/i.test(text)) return true;
  if (/^[#.\[][^\s]*$/.test(text)) return true;
  if (/^[A-Za-z_][\w:]*$/.test(text)) return true;
  return false;
}

function pushFinding(findings, unit, rule, value, snippet) {
  findings.push({ rule, file: unit.file, line: unit.line, value, snippet: String(snippet).replace(/\s+/g, ' ').trim().slice(0, 160) });
}

/** 对一条文案跑文本级规则。`role` 为 `button` / `label` 时才查收尾标点与按钮长度。 */
function checkUnit(unit, findings, { copyRules }) {
  const value = unit.value;
  const lang = unit.lang;
  const zh = lang === 'zh';

  for (const hit of zh ? matchBanned(value, BANNED_ZH, false) : matchBanned(value, BANNED_EN, true)) {
    pushFinding(findings, unit, 'banned-claim', hit, value);
  }
  if (!copyRules) return;

  for (const hit of zh ? matchBanned(value, PERF_ZH, false) : matchBanned(value, PERF_EN, true)) {
    pushFinding(findings, unit, 'perf-word', hit, value);
  }
  if (zh) {
    for (const problem of cjkSpacingProblems(value)) {
      pushFinding(findings, unit, 'cjk-spacing', `${problem.kind}:${problem.sample}`, value);
    }
    if (value.includes('！')) pushFinding(findings, unit, 'label-punctuation', '！', value);
  }
  if ((unit.role === 'button' || unit.role === 'label') && TERMINAL_PUNCTUATION_RE.test(value.trim())) {
    pushFinding(findings, unit, 'label-punctuation', value.trim().slice(-1), value);
  }
}

function checkButton(unit, findings) {
  if (unit.lang === 'zh') {
    const length = visibleLength(unit.value);
    if (length > BUTTON_ZH_MAX_CHARS) {
      pushFinding(findings, unit, 'button-length', unit.value.trim(), `${length} 字 > ${BUTTON_ZH_MAX_CHARS}：${unit.value}`);
    }
    return;
  }
  const words = countWords(neutralize(unit.value));
  if (words > BUTTON_EN_MAX_WORDS) {
    pushFinding(findings, unit, 'button-length', unit.value.trim(), `${words} words > ${BUTTON_EN_MAX_WORDS}：${unit.value}`);
  }
}

function listRustFiles() {
  const files = [];
  for (const root of RUST_ROOTS) {
    const absolute = path.join(REPO_ROOT, root);
    if (!existsSync(absolute)) continue;
    const stack = [absolute];
    while (stack.length > 0) {
      const dir = stack.pop();
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const full = path.join(dir, entry.name);
        const rel = toPosix(path.relative(REPO_ROOT, full));
        if (entry.isDirectory()) {
          if (entry.name === 'tests') continue;
          stack.push(full);
          continue;
        }
        if (!entry.isFile() || !rel.endsWith('.rs')) continue;
        if (SKIP_RUST_FILES.has(entry.name)) continue;
        files.push({ full, rel });
      }
    }
  }
  return files.sort((a, b) => (a.rel < b.rel ? -1 : 1));
}

function listWebFiles(extensions) {
  const files = [];
  const absolute = path.join(REPO_ROOT, WEB_ROOT);
  if (!existsSync(absolute)) return files;
  const stack = [absolute];
  while (stack.length > 0) {
    const dir = stack.pop();
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      const rel = toPosix(path.relative(REPO_ROOT, full));
      if (entry.isDirectory()) {
        if (SKIP_WEB_DIRS.some((skip) => rel.endsWith(skip))) continue;
        stack.push(full);
        continue;
      }
      if (!entry.isFile()) continue;
      if (!extensions.includes(path.extname(entry.name).toLowerCase())) continue;
      if (SKIP_WEB_FILES.has(entry.name)) continue;
      files.push({ full, rel });
    }
  }
  return files.sort((a, b) => (a.rel < b.rel ? -1 : 1));
}

function readText(full) {
  return readFileSync(full, 'utf8');
}

/** 扫描一个 i18n.ts 形态的表文件（ZH_COPY / EN_COPY + 可选接口）。 */
function scanCopyTable(rel, text, buttonKeys, findings) {
  const zhEntries = extractTsTableEntries(text, 'ZH_COPY');
  const enEntries = extractTsTableEntries(text, 'EN_COPY');
  if (!zhEntries || !enEntries) {
    findings.push({ rule: 'key-parity', file: rel, line: 1, value: 'ZH_COPY/EN_COPY', snippet: '缺 ZH_COPY 或 EN_COPY 表' });
    return;
  }
  const zhMap = new Map(zhEntries.map((entry) => [entry.key, entry]));
  const enMap = new Map(enEntries.map((entry) => [entry.key, entry]));
  const interfaceKeys = extractTsInterfaceKeys(text, 'RadioCopy');
  const interfaceSet = interfaceKeys ? new Set(interfaceKeys) : null;

  for (const [key, entry] of zhMap) {
    if (!enMap.has(key)) {
      findings.push({ rule: 'key-parity', file: rel, line: entry.line, value: `zh-only:${key}`, snippet: 'EN_COPY 缺这个 key' });
    }
    if (entry.value.trim().length === 0) {
      findings.push({ rule: 'key-parity', file: rel, line: entry.line, value: `empty-zh:${key}`, snippet: 'ZH 值为空' });
    }
  }
  for (const [key, entry] of enMap) {
    if (!zhMap.has(key)) {
      findings.push({ rule: 'key-parity', file: rel, line: entry.line, value: `en-only:${key}`, snippet: 'ZH_COPY 缺这个 key' });
    }
    if (entry.value.trim().length === 0) {
      findings.push({ rule: 'key-parity', file: rel, line: entry.line, value: `empty-en:${key}`, snippet: 'EN 值为空' });
    }
  }
  if (interfaceSet) {
    for (const key of interfaceSet) {
      if (!zhMap.has(key)) findings.push({ rule: 'key-parity', file: rel, line: 1, value: `interface-only:${key}`, snippet: '接口声明了但 ZH_COPY 没有' });
      if (!enMap.has(key)) findings.push({ rule: 'key-parity', file: rel, line: 1, value: `interface-only:${key}`, snippet: '接口声明了但 EN_COPY 没有' });
    }
    for (const key of [...zhMap.keys(), ...enMap.keys()]) {
      if (!interfaceSet.has(key)) findings.push({ rule: 'key-parity', file: rel, line: 1, value: `undeclared:${key}`, snippet: '表里有但接口没声明' });
    }
  }

  const roleOf = (key) => (buttonKeys.has(key) ? 'button' : /(?:Label|Title)$/.test(key) ? 'label' : undefined);

  for (const [key, entry] of zhMap) {
    const unit = { file: rel, line: entry.line, value: entry.value, lang: 'zh', key, role: roleOf(key) };
    checkUnit(unit, findings, { copyRules: true });
    if (unit.role === 'button') checkButton(unit, findings);
  }
  for (const [key, entry] of enMap) {
    const unit = { file: rel, line: entry.line, value: entry.value, lang: 'en', key, role: roleOf(key) };
    checkUnit(unit, findings, { copyRules: true });
    if (unit.role === 'button') checkButton(unit, findings);
  }
}

function scanRustFile(rel, text, findings, { full }) {
  const arms = extractRustLocaleArms(text);
  if (arms.length > 0) {
    const zhKeys = new Map();
    const enKeys = new Map();
    for (const arm of arms) {
      const target = arm.locale === 'ZhCn' ? zhKeys : enKeys;
      if (!target.has(arm.key)) target.set(arm.key, arm);
      if (arm.value.trim().length === 0) {
        findings.push({ rule: 'key-parity', file: rel, line: arm.line, value: `empty:${arm.locale}:${arm.key}`, snippet: '匹配臂的值为空' });
      }
      if (full) {
        checkUnit({ file: rel, line: arm.line, value: arm.value, lang: arm.locale === 'ZhCn' ? 'zh' : 'en' }, findings, { copyRules: true });
      }
    }
    for (const [key, arm] of zhKeys) {
      if (!enKeys.has(key)) findings.push({ rule: 'key-parity', file: rel, line: arm.line, value: `zh-only:${key}`, snippet: 'en 侧没有同 key 的匹配臂' });
    }
    for (const [key, arm] of enKeys) {
      if (!zhKeys.has(key)) findings.push({ rule: 'key-parity', file: rel, line: arm.line, value: `en-only:${key}`, snippet: 'zh 侧没有同 key 的匹配臂' });
    }
  }

  if (full) {
    const { pairs, masked } = extractRustCopyPairs(text);
    const buttonCalls = firstPairCallIn(masked, pairs, RUST_BUTTON_CALLS);
    const labelCalls = firstPairCallIn(masked, pairs, RUST_LABEL_CALLS);
    for (const pair of pairs) {
      const role = buttonCalls.has(pair.callIndex) ? 'button' : labelCalls.has(pair.callIndex) ? 'label' : undefined;
      const zhUnit = { file: rel, line: pair.zh.line, value: pair.zh.value, lang: 'zh', role };
      const enUnit = { file: rel, line: pair.en.line, value: pair.en.value, lang: 'en', role };
      checkUnit(zhUnit, findings, { copyRules: true });
      checkUnit(enUnit, findings, { copyRules: true });
      if (role === 'button') {
        checkButton(zhUnit, findings);
        checkButton(enUnit, findings);
      }
    }
  }

  const { literals } = tokenize(text, 'rust');
  for (const literal of literals) {
    const lang = hasCjk(literal.value) ? 'zh' : 'en';
    if (lang === 'en' && looksLikeCodeLiteral(literal.value)) continue;
    checkUnit({ file: rel, line: literal.line, value: literal.value, lang }, findings, { copyRules: false });
  }
}

function scanTsFile(rel, text, buttonKeys, findings) {
  if (/const\s+ZH_COPY\b/.test(text) && /const\s+EN_COPY\b/.test(text)) {
    scanCopyTable(rel, text, buttonKeys, findings);
  }
  for (const literal of tokenize(text, 'ts').literals) {
    const lang = hasCjk(literal.value) ? 'zh' : 'en';
    if (lang === 'en' && looksLikeCodeLiteral(literal.value)) continue;
    checkUnit({ file: rel, line: literal.line, value: literal.value, lang }, findings, { copyRules: false });
  }
}

function scanHtmlFile(rel, text, findings) {
  // 只扫文本节点：HTML 属性值多为 id / class / 选择器，不是文案；可访问名称由 data-i18n-* 覆盖。
  for (const node of extractHtmlTextNodes(text)) {
    const lang = hasCjk(node.value) ? 'zh' : 'en';
    if (lang === 'en' && looksLikeCodeLiteral(node.value)) continue;
    checkUnit({ file: rel, line: node.line, value: node.value, lang }, findings, { copyRules: false });
  }
}

function readExemptions(file) {
  const parsed = JSON.parse(readFileSync(file, 'utf8'));
  if (!parsed || parsed.schema !== 1 || !Array.isArray(parsed.exemptions)) {
    throw new Error(`豁免表结构不符（需要 schema=1 与 exemptions 数组）：${file}`);
  }
  return parsed.exemptions;
}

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

function main() {
  const options = parseArgs(process.argv.slice(2));

  if (options.listRules) {
    for (const rule of RULES) console.log(`${rule.id}\t${rule.summary}`);
    process.exit(0);
  }

  const buttonKeys = collectButtonKeys(path.join(REPO_ROOT, WEB_ROOT, 'radio', 'index.html'));
  const rawFindings = [];
  let scanned = 0;

  try {
    if (options.targets.length > 0) {
      for (const target of options.targets) {
        if (!existsSync(target) || !statSync(target).isFile()) {
          console.error(`[check-copy] 读取失败：${target} 不存在或不是文件`);
          process.exit(2);
        }
        const rel = toPosix(path.relative(REPO_ROOT, target));
        const text = readText(target);
        scanned += 1;
        if (rel.endsWith('.rs')) scanRustFile(rel, text, rawFindings, { full: true });
        else if (rel.endsWith('.html')) scanHtmlFile(rel, text, rawFindings);
        else scanTsFile(rel, text, buttonKeys, rawFindings);
      }
    } else {
      for (const file of listRustFiles()) {
        scanned += 1;
        scanRustFile(file.rel, readText(file.full), rawFindings, { full: true });
      }
      for (const file of listWebFiles(['.ts'])) {
        scanned += 1;
        scanTsFile(file.rel, readText(file.full), buttonKeys, rawFindings);
      }
      for (const file of listWebFiles(['.html'])) {
        scanned += 1;
        scanHtmlFile(file.rel, readText(file.full), rawFindings);
      }
    }
  } catch (error) {
    console.error(`[check-copy] 读取失败：${error.message}`);
    process.exit(2);
  }

  // 同一条文案可能同时出现在 A 类（tr 对 / 表）与 B 类（裸字面量）扫描里，去重后再判。
  const seen = new Set();
  const findings = rawFindings.filter((finding) => {
    const key = `${finding.rule}|${finding.file}|${finding.line}|${finding.value}`;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });

  let exemptions = [];
  let exemptionProblems = [];
  const exemptionsRel = toPosix(path.relative(REPO_ROOT, options.exemptions));
  if (options.useExemptions) {
    try {
      exemptions = readExemptions(options.exemptions);
    } catch (error) {
      console.error(`[check-copy] 读取失败：${options.exemptions}（${error.message}）`);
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
    console.log(JSON.stringify({ scanned, findings, violations, exempted, stale, exemptionProblems }, null, 2));
  } else {
    if (!options.quiet || failing > 0) {
      for (const finding of violations) {
        out(`[check-copy] FAIL ${finding.file}:${finding.line} ${finding.rule} ${finding.value} — ${finding.snippet}`);
      }
      for (const item of stale) {
        out(`[check-copy] FAIL 豁免腐烂 ${item.entry.rule} ${item.entry.file}：${item.reason}`);
      }
      for (const problem of exemptionProblems) out(`[check-copy] FAIL 豁免表 ${problem}`);
    }
    if (!options.quiet) {
      for (const finding of exempted) {
        console.log(`[check-copy] EXEMPT ${finding.file}:${finding.line} ${finding.rule} ${finding.value}`);
      }
    }
    out(
      `[check-copy] 扫描 ${scanned} 个文件；命中 ${findings.length} 处；豁免 ${exempted.length} 处；违规 ${violations.length} 处；豁免腐烂 ${stale.length} 条；豁免表问题 ${exemptionProblems.length} 条。`,
    );
    if (failing > 0) {
      out('[check-copy] 修法：改文案本身；确认是既定现状就逐条登记进 design/copy-exemptions.json（带 reason 与 deleteWhen）。');
    } else {
      out('[check-copy] OK: 无未被豁免的违规，且豁免表与现状逐条对齐。');
    }
  }

  process.exit(failing > 0 ? 1 : 0);
}

try {
  main();
} catch (error) {
  console.error(`[check-copy] 读取失败：${error.message}`);
  process.exit(2);
}
