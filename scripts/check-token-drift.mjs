#!/usr/bin/env node
// 设计令牌漂移门禁：design/tokens/glow.tokens.json（唯一真源）vs 手写的 Rust 颜色常量。
//
// 背景：令牌真源已建好（scripts/tokens-build.mjs 生成 web/src/tokens.generated.css 与
// crates/core/src/tokens.generated.rs），但生成物「只生成不接线」——真正参与渲染的仍是手写常量。
// 本门禁不改任何主题代码，只断言「手写常量 == 令牌值」，防止两边悄悄漂移。
//
// 校验范围（以令牌真源为准，覆盖全部 color 令牌）：
//   - 九套内置空间的 backdrop / paper / ink / muted / accent
//     → crates/core/src/model.rs 的 `impl Default for Theme` + `pub fn themes()`（Rust 侧字段名
//       分别是 background / paper / text / muted / accent）
//   - 输入边界色 color.border.*（按空间的 com.glow.borderVariant 取用）
//     → crates/desktop/src/app/theme_meta.rs 的 `input_border_hex()` 里 `preferred` 的 if 链
//   - 双极性语义色 color.semantic.* → `danger_hex` / `success_hex` / `warning_hex`
//   - 四色墨痕 color.highlight.* → `highlight_color_hex`（亮）与 `highlight_color_hex_for`（暗）
//   - 电台三色 color.radio.* → `radio_boot_stage()` 里的内联字面量（lamp-amber 见 EXEMPT）
//
// 解析方式：不猜结构。先把 Rust 源码切成 token（正确跳过注释、字符串、原始字符串、字符字面量与
// 生命周期），再按结构定位（struct 字面量字段、fn 体、if/else 链、match 分支）。任何一处结构与
// 预期不符就报错退出（退出码 2），绝不退化成「全文搜十六进制」。颜色写法允许：
//   "#RRGGBB" 字符串、0xRRGGBB 整数字面量（可带 u32 等后缀与下划线）、rgb(0xRRGGBB) / rgb(1234567)。
// 被检查的表达式里必须恰好有一个颜色候选，多于一个就报错，避免猜错。
//
// 退出码：0 = 全部一致；1 = 存在漂移 / 未覆盖 / 豁免登记失效；2 = 解析失败（结构与预期不符）。
//
// 用法：node scripts/check-token-drift.mjs [--quiet]

import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadTokens, spaceIds } from './tokens-build.mjs';

const REPO_ROOT = fileURLToPath(new URL('..', import.meta.url));

// ---------------------------------------------------------------------------------------------
// 登记处：真源槽位 → Rust 侧锚点
// ---------------------------------------------------------------------------------------------

/** 逻辑源 → 仓库相对路径。九套空间的配色常量在 model.rs（theme.rs 只有 WCAG 与主题包校验）。 */
const RUST_SOURCES = {
  palette: 'crates/core/src/model.rs',
  meta: 'crates/desktop/src/app/theme_meta.rs',
  radio: 'crates/desktop/src/app/radio_view.rs',
};

/** 令牌色槽 → Rust `Theme` 字段名。 */
const SPACE_SLOTS = {
  backdrop: 'background',
  paper: 'paper',
  ink: 'text',
  muted: 'muted',
  accent: 'accent',
};

/** 语义色角色 → theme_meta.rs 的取值函数。 */
const SEMANTIC_FNS = {
  danger: 'danger_hex',
  success: 'success_hex',
  warning: 'warning_hex',
};

/** 墨痕亮色 / 暗色取值函数（暗色函数必须复用亮色函数，见 checkHighlight）。 */
const HIGHLIGHT_LIGHT_FN = 'highlight_color_hex';
const HIGHLIGHT_DARK_FN = 'highlight_color_hex_for';

/** 输入边界色：`input_border_hex()` 里承载令牌值的 let 绑定名。 */
const BORDER_FN = 'input_border_hex';
const BORDER_BINDING = 'preferred';

/** 电台三色在 Rust 侧的锚点函数（内联字面量，没有命名常量）。 */
const RADIO_FN = 'radio_boot_stage';

/**
 * 判断条件里的「暗色」谓词。Rust 侧用 `self.is_dark()` / 裸 `is_dark` 形参表达极性；
 * 令牌侧用 `com.glow.polarity` 表达。两者的一致性由 scripts/check-contrast.mjs 的极性检查保证
 * （声明极性必须与纸面实测亮度一致，而 `is_dark_hex` 用的是同一个亮度阈值）。
 */
const DARK_PREDICATE = 'is_dark';

/**
 * 显式登记「Rust 侧无对应常量，不校验」的槽位。每一项都必须写清原因；
 * 登记指向不存在的令牌路径会直接失败，避免豁免腐烂。
 */
const EXEMPT = new Map([
  [
    'color.radio.lamp-amber',
    'Rust 侧无对应常量：原生舞台的灯色由 crates/desktop/src/prism.rs 的 RadioLampColor::palette() 按灯色档位派生，DESIGN §6.2 的灯琥珀只用于 WebView 电台页（web/src/radio/*）。',
  ],
]);

/**
 * 派生色说明（不是令牌槽位，因此不需要豁免登记，仅供报告引用）：
 * `input_border_hex()` 在 `preferred` 不满足 ≥3:1 时会调用 `derive_functional_border()` 向 ink 混合，
 * 那是运行时派生色；本门禁只校验 `preferred` 常量与令牌一致，派生结果由 check-contrast 的
 * input-border-on-* 组合兜底。
 */

// ---------------------------------------------------------------------------------------------
// Rust 源码 → token
// ---------------------------------------------------------------------------------------------

const PUNCT3 = ['...', '..='];
const PUNCT2 = ['..', '=>', '::', '->', '==', '!=', '<=', '>=', '&&', '||', '+=', '-=', '*=', '/='];

const isIdentStart = (ch) => /[A-Za-z_]/.test(ch) || ch.charCodeAt(0) > 127;
const isIdentPart = (ch) => /[A-Za-z0-9_]/.test(ch) || ch.charCodeAt(0) > 127;
const isDigit = (ch) => ch >= '0' && ch <= '9';

function readEscape(source, index) {
  // index 指向反斜杠，返回 { text, next }
  const kind = source[index + 1];
  if (kind === undefined) throw new Error('Rust 源码在转义序列处意外结束');
  if (kind === 'x') {
    const hex = source.slice(index + 2, index + 4);
    if (!/^[0-9a-fA-F]{2}$/.test(hex)) throw new Error('无效的 \\x 转义');
    return { text: String.fromCharCode(Number.parseInt(hex, 16)), next: index + 4 };
  }
  if (kind === 'u') {
    const match = /^u\{([0-9a-fA-F]{1,6})\}/.exec(source.slice(index + 1));
    if (!match) throw new Error('无效的 \\u 转义');
    return { text: String.fromCodePoint(Number.parseInt(match[1], 16)), next: index + 1 + match[0].length };
  }
  const simple = { n: '\n', r: '\r', t: '\t', '0': '\0' };
  return { text: simple[kind] ?? kind, next: index + 2 };
}

function readQuotedString(source, index) {
  let cursor = index + 1;
  let value = '';
  while (cursor < source.length) {
    const ch = source[cursor];
    if (ch === '\\') {
      const escape = readEscape(source, cursor);
      value += escape.text;
      cursor = escape.next;
      continue;
    }
    if (ch === '"') return { value, next: cursor + 1 };
    if (ch === '\n') throw new Error('字符串字面量未闭合');
    value += ch;
    cursor += 1;
  }
  throw new Error('字符串字面量未闭合');
}

function readRawString(source, index, hashes) {
  const terminator = `"${'#'.repeat(hashes)}`;
  const end = source.indexOf(terminator, index);
  if (end < 0) throw new Error('原始字符串字面量未闭合');
  return { value: source.slice(index, end), next: end + terminator.length };
}

function readNumber(source, index) {
  const start = index;
  let cursor = index;
  let radix = 10;
  if (source[cursor] === '0' && /[xXoObB]/.test(source[cursor + 1] ?? '')) {
    radix = { x: 16, o: 8, b: 2 }[source[cursor + 1].toLowerCase()];
    cursor += 2;
    while (cursor < source.length && /[0-9a-fA-F_]/.test(source[cursor])) cursor += 1;
  } else {
    while (cursor < source.length && /[0-9_]/.test(source[cursor])) cursor += 1;
    // `1.85` 是浮点；`1..=100` 是区间；`1.max(2)` 是方法调用——只有后跟数字才并入小数部分。
    if (source[cursor] === '.' && isDigit(source[cursor + 1] ?? '')) {
      cursor += 1;
      while (cursor < source.length && /[0-9_]/.test(source[cursor])) cursor += 1;
    }
    if (/[eE]/.test(source[cursor] ?? '') && /[0-9+-]/.test(source[cursor + 1] ?? '')) {
      cursor += 2;
      while (cursor < source.length && /[0-9_]/.test(source[cursor])) cursor += 1;
    }
  }
  const digitsEnd = cursor;
  while (cursor < source.length && isIdentPart(source[cursor])) cursor += 1;
  const raw = source.slice(start, cursor);
  const digits = source.slice(start, digitsEnd).replace(/_/g, '');
  const isFloat = radix === 10 && /[.eE]/.test(digits.slice(1));
  const numeric = radix === 10 ? digits : digits.slice(2);
  const int = isFloat || numeric.length === 0 ? null : Number.parseInt(numeric, radix);
  return { raw, digits, radix, int, isFloat, next: cursor };
}

/** 把 Rust 源码切成 token（注释、字符串、字符字面量与生命周期都正确处理）。 */
function tokenizeRust(source) {
  const tokens = [];
  let index = 0;
  let line = 1;
  while (index < source.length) {
    const ch = source[index];
    if (ch === '\n') {
      line += 1;
      index += 1;
      continue;
    }
    if (/\s/.test(ch)) {
      index += 1;
      continue;
    }
    if (ch === '/' && source[index + 1] === '/') {
      while (index < source.length && source[index] !== '\n') index += 1;
      continue;
    }
    if (ch === '/' && source[index + 1] === '*') {
      let depth = 1;
      index += 2;
      while (index < source.length && depth > 0) {
        if (source[index] === '/' && source[index + 1] === '*') {
          depth += 1;
          index += 2;
        } else if (source[index] === '*' && source[index + 1] === '/') {
          depth -= 1;
          index += 2;
        } else {
          if (source[index] === '\n') line += 1;
          index += 1;
        }
      }
      continue;
    }
    const rawString = /^(?:b?r)(#*)"/.exec(source.slice(index, index + 16));
    if (rawString && (index === 0 || !isIdentPart(source[index - 1]))) {
      const { value, next } = readRawString(source, index + rawString[0].length, rawString[1].length);
      tokens.push({ type: 'string', value, raw: source.slice(index, next), line });
      index = next;
      continue;
    }
    if (ch === '"' || (ch === 'b' && source[index + 1] === '"')) {
      const { value, next } = readQuotedString(source, ch === 'b' ? index + 1 : index);
      tokens.push({ type: 'string', value, raw: source.slice(index, next), line });
      index = next;
      continue;
    }
    if (ch === "'") {
      const charLiteral = /^'(\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'/.exec(source.slice(index, index + 16));
      if (charLiteral) {
        tokens.push({ type: 'char', value: charLiteral[0], raw: charLiteral[0], line });
        index += charLiteral[0].length;
        continue;
      }
      const lifetime = /^'[A-Za-z_][A-Za-z0-9_]*/.exec(source.slice(index, index + 64));
      tokens.push({ type: 'punct', value: lifetime ? lifetime[0] : "'", line });
      index += lifetime ? lifetime[0].length : 1;
      continue;
    }
    if (isDigit(ch)) {
      const number = readNumber(source, index);
      tokens.push({ type: 'number', ...number, line });
      index = number.next;
      continue;
    }
    if (isIdentStart(ch)) {
      let cursor = index;
      while (cursor < source.length && isIdentPart(source[cursor])) cursor += 1;
      tokens.push({ type: 'ident', value: source.slice(index, cursor), line });
      index = cursor;
      continue;
    }
    const three = source.slice(index, index + 3);
    const two = source.slice(index, index + 2);
    if (PUNCT3.includes(three)) {
      tokens.push({ type: 'punct', value: three, line });
      index += 3;
    } else if (PUNCT2.includes(two)) {
      tokens.push({ type: 'punct', value: two, line });
      index += 2;
    } else {
      tokens.push({ type: 'punct', value: ch, line });
      index += 1;
    }
  }
  return tokens;
}

// ---------------------------------------------------------------------------------------------
// 结构定位
// ---------------------------------------------------------------------------------------------

const OPEN = new Set(['(', '[', '{']);
const CLOSE = new Set([')', ']', '}']);
const PAIR = { '(': ')', '[': ']', '{': '}' };

function describe(tokens) {
  return tokens
    .slice(0, 12)
    .map((token) => token.value ?? token.raw)
    .join(' ')
    .replace(/\s+/g, ' ')
    .trim();
}

function matchPair(tokens, openIndex, label) {
  const open = tokens[openIndex].value;
  const close = PAIR[open];
  let depth = 0;
  for (let index = openIndex; index < tokens.length; index += 1) {
    const token = tokens[index];
    if (token.type !== 'punct') continue;
    if (token.value === open) depth += 1;
    else if (token.value === close) {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  throw new Error(`${label}: ${open} 没有配对的 ${close}`);
}

/** 在 [start, end) 内按顶层分隔符切段（括号内不切）。 */
function splitTopLevel(tokens, start, end, separator) {
  const segments = [];
  let depth = 0;
  let current = [];
  for (let index = start; index < end; index += 1) {
    const token = tokens[index];
    if (token.type === 'punct') {
      if (OPEN.has(token.value)) depth += 1;
      else if (CLOSE.has(token.value)) depth -= 1;
      else if (depth === 0 && token.value === separator) {
        segments.push(current);
        current = [];
        continue;
      }
    }
    current.push(token);
  }
  if (current.length > 0) segments.push(current);
  return segments;
}

/** 找到 `fn <name>` 的函数体块（跳过泛型、参数与返回类型里的括号）。 */
function findFnBody(tokens, name, label) {
  for (let index = 0; index < tokens.length - 1; index += 1) {
    if (tokens[index].type !== 'ident' || tokens[index].value !== 'fn') continue;
    if (tokens[index + 1].type !== 'ident' || tokens[index + 1].value !== name) continue;
    let depth = 0;
    for (let cursor = index + 2; cursor < tokens.length; cursor += 1) {
      const token = tokens[cursor];
      if (token.type !== 'punct') continue;
      if (token.value === '(' || token.value === '[') depth += 1;
      else if (token.value === ')' || token.value === ']') depth -= 1;
      else if (depth === 0 && token.value === '{') {
        return { open: cursor, close: matchPair(tokens, cursor, `${label} fn ${name}`) };
      } else if (depth === 0 && token.value === ';') {
        break;
      }
    }
  }
  throw new Error(`${label}: 找不到 fn ${name} 的函数体`);
}

/** 找到 `impl <trait> for <type> { ... }` 的块。 */
function findImplBlock(tokens, traitName, typeName, label) {
  for (let index = 0; index < tokens.length; index += 1) {
    if (tokens[index].type !== 'ident' || tokens[index].value !== 'impl') continue;
    let depth = 0;
    for (let cursor = index + 1; cursor < tokens.length; cursor += 1) {
      const token = tokens[cursor];
      if (token.type === 'punct') {
        if (token.value === '(' || token.value === '[') depth += 1;
        else if (token.value === ')' || token.value === ']') depth -= 1;
        else if (depth === 0 && token.value === '{') {
          const header = tokens.slice(index + 1, cursor);
          const last = header[header.length - 1];
          const hasTrait = header.some((t) => t.type === 'ident' && t.value === traitName);
          if (hasTrait && last?.type === 'ident' && last.value === typeName) {
            return { open: cursor, close: matchPair(tokens, cursor, `${label} impl ${traitName} for ${typeName}`) };
          }
          break;
        } else if (depth === 0 && token.value === ';') {
          break;
        }
      }
    }
  }
  throw new Error(`${label}: 找不到 impl ${traitName} for ${typeName}`);
}

/** 解析 struct 字面量的字段：返回 `{ fields: Map<名字, 值 token>, updateBase }`。 */
function parseStructFields(tokens, open, close, label) {
  const fields = new Map();
  let updateBase = null;
  for (const segment of splitTopLevel(tokens, open + 1, close, ',')) {
    if (segment.length === 0) continue;
    if (segment[0].type === 'punct' && segment[0].value === '..') {
      updateBase = segment.slice(1);
      continue;
    }
    if (segment[0].type !== 'ident') {
      throw new Error(`${label}: 无法解析的 struct 字段「${describe(segment)}」`);
    }
    const colon = segment.findIndex((token) => token.type === 'punct' && token.value === ':');
    if (colon <= 0) {
      throw new Error(`${label}: struct 字段「${describe(segment)}」缺少字段分隔符`);
    }
    fields.set(segment[0].value, segment.slice(colon + 1));
  }
  return { fields, updateBase };
}

/** 解析 if / else if / else 链，返回分支与 else 块。 */
function parseIfChain(tokens, start, end, label) {
  const branches = [];
  let cursor = start;
  for (;;) {
    if (tokens[cursor]?.type !== 'ident' || tokens[cursor].value !== 'if') {
      throw new Error(`${label}: 期望 if 链，实际是「${describe(tokens.slice(cursor, cursor + 6))}」`);
    }
    let depth = 0;
    let blockOpen = -1;
    for (let index = cursor + 1; index < end; index += 1) {
      const token = tokens[index];
      if (token.type !== 'punct') continue;
      if (token.value === '(' || token.value === '[') depth += 1;
      else if (token.value === ')' || token.value === ']') depth -= 1;
      else if (token.value === '{' && depth === 0) {
        blockOpen = index;
        break;
      }
    }
    if (blockOpen < 0) throw new Error(`${label}: if 条件后找不到代码块`);
    const blockClose = matchPair(tokens, blockOpen, label);
    branches.push({ cond: tokens.slice(cursor + 1, blockOpen), open: blockOpen, close: blockClose });
    const after = tokens[blockClose + 1];
    if (after?.type === 'ident' && after.value === 'else') {
      const next = tokens[blockClose + 2];
      if (next?.type === 'ident' && next.value === 'if') {
        cursor = blockClose + 2;
        continue;
      }
      if (next?.type === 'punct' && next.value === '{') {
        const elseClose = matchPair(tokens, blockClose + 2, label);
        return { branches, elseBlock: { open: blockClose + 2, close: elseClose }, end: elseClose + 1 };
      }
      throw new Error(`${label}: else 之后既不是 if 也不是代码块`);
    }
    return { branches, elseBlock: null, end: blockClose + 1 };
  }
}

/** 解析范围内第一个 match 表达式的分支：[{ pattern, expr }]。 */
function parseMatchArms(tokens, start, end, label) {
  let matchIndex = -1;
  for (let index = start; index < end; index += 1) {
    if (tokens[index].type === 'ident' && tokens[index].value === 'match') {
      matchIndex = index;
      break;
    }
  }
  if (matchIndex < 0) throw new Error(`${label}: 期望 match 表达式`);
  let depth = 0;
  let open = -1;
  for (let index = matchIndex + 1; index < end; index += 1) {
    const token = tokens[index];
    if (token.type !== 'punct') continue;
    if (token.value === '(' || token.value === '[') depth += 1;
    else if (token.value === ')' || token.value === ']') depth -= 1;
    else if (token.value === '{' && depth === 0) {
      open = index;
      break;
    }
  }
  if (open < 0) throw new Error(`${label}: match 表达式缺少分支块`);
  const close = matchPair(tokens, open, label);
  const arms = [];
  for (const segment of splitTopLevel(tokens, open + 1, close, ',')) {
    if (segment.length === 0) continue;
    let arrow = -1;
    let inner = 0;
    for (let index = 0; index < segment.length; index += 1) {
      const token = segment[index];
      if (token.type !== 'punct') continue;
      if (OPEN.has(token.value)) inner += 1;
      else if (CLOSE.has(token.value)) inner -= 1;
      else if (inner === 0 && token.value === '=>') {
        arrow = index;
        break;
      }
    }
    if (arrow < 0) throw new Error(`${label}: match 分支「${describe(segment)}」缺少 =>`);
    arms.push({ pattern: segment.slice(0, arrow), expr: segment.slice(arrow + 1) });
  }
  return arms;
}

// ---------------------------------------------------------------------------------------------
// 颜色候选
// ---------------------------------------------------------------------------------------------

const HEX_STRING = /^#[0-9a-fA-F]{6}$/;
const HEX_DIGITS = /^[0-9a-fA-F]{6}$/;

const toHex = (value) => `#${value.toString(16).padStart(6, '0')}`;

/**
 * 收集一段 token 里的颜色候选。三种写法算候选：
 *   "#RRGGBB" 字符串、恰好 6 位十六进制的整数字面量（0xRRGGBB，可带后缀/下划线）、rgb(整数字面量)。
 * 十进制整数字面量只有在 rgb(...) 里才算颜色——裸十进制数无法与普通数字区分，不猜。
 */
function colorCandidates(tokens) {
  const found = [];
  for (let index = 0; index < tokens.length; index += 1) {
    const token = tokens[index];
    if (token.type === 'string' && HEX_STRING.test(token.value)) {
      found.push({ hex: token.value.toLowerCase(), line: token.line, form: '"#RRGGBB"' });
      continue;
    }
    if (token.type === 'number' && token.int !== null && token.radix === 16 && HEX_DIGITS.test(token.digits.slice(2))) {
      found.push({ hex: toHex(token.int), line: token.line, form: '0xRRGGBB' });
      continue;
    }
    if (
      token.type === 'ident' &&
      (token.value === 'rgb' || token.value === 'rgba') &&
      tokens[index + 1]?.type === 'punct' &&
      tokens[index + 1].value === '('
    ) {
      const argument = tokens[index + 2];
      if (argument?.type === 'number' && argument.int !== null && argument.int >= 0 && argument.int <= 0xffffff) {
        found.push({ hex: toHex(argument.int), line: argument.line, form: `${token.value}(…)` });
      }
    }
  }
  return found;
}

/** 取一段表达式里唯一的颜色候选；0 个或多个都报错（不猜）。 */
function singleColor(tokens, label) {
  const candidates = colorCandidates(tokens);
  if (candidates.length !== 1) {
    throw new Error(
      `${label}: 期望恰好 1 个颜色字面量，实际找到 ${candidates.length} 个（${describe(tokens)}）`,
    );
  }
  return candidates[0];
}

const NEGATION_KEYWORDS = new Set(['return', 'if', 'else', 'while', 'match', 'in', 'let', 'mut', 'as']);

function conditionKind(condTokens, label) {
  // `matches!(…)` 的 `!` 是宏调用，不是取反；只有紧跟在运算符或关键字后面的 `!` 才算取反。
  const negated = condTokens.some((token, index) => {
    if (token.type !== 'punct' || token.value !== '!') return false;
    const previous = condTokens[index - 1];
    if (!previous) return true;
    if (previous.type === 'ident') return NEGATION_KEYWORDS.has(previous.value);
    return true;
  });
  if (negated) {
    throw new Error(`${label}: 条件含取反「!」，请显式登记后再校验`);
  }
  const hasDark = condTokens.some((token) => token.type === 'ident' && token.value === DARK_PREDICATE);
  const ids = condTokens.filter((token) => token.type === 'string').map((token) => token.value);
  if (hasDark && ids.length === 0) return { kind: 'polarity', polarity: 'dark' };
  if (!hasDark && ids.length > 0) return { kind: 'ids', ids };
  throw new Error(`${label}: 无法识别的分支条件「${describe(condTokens)}」`);
}

// ---------------------------------------------------------------------------------------------
// 各槽位的代码侧取值
// ---------------------------------------------------------------------------------------------

/** 九套内置空间：`impl Default for Theme` + `pub fn themes()` 里的 struct 字面量。 */
function readSpacePalettes(tokens, file) {
  const defaultBlock = findImplBlock(tokens, 'Default', 'Theme', file);
  const themesBlock = findFnBody(tokens, 'themes', file);
  const scopes = [
    { block: defaultBlock, isDefault: true },
    { block: themesBlock, isDefault: false },
  ];

  const literals = new Map();
  let defaultLiteral = null;
  for (const { block, isDefault } of scopes) {
    for (let index = block.open + 1; index < block.close; index += 1) {
      const token = tokens[index];
      if (token.type !== 'ident' || (token.value !== 'Self' && token.value !== 'Theme')) continue;
      const next = tokens[index + 1];
      if (next?.type !== 'punct' || next.value !== '{') continue;
      // `fn default() -> Self { … }` 的 `Self` 是返回类型，后面跟的是函数体而不是 struct 字面量。
      const previous = tokens[index - 1];
      if (previous?.type === 'punct' && previous.value === '->') continue;
      const close = matchPair(tokens, index + 1, `${file} ${token.value} 字面量`);
      if (close > block.close) continue;
      const { fields, updateBase } = parseStructFields(tokens, index + 1, close, `${file}:${token.line}`);
      const idField = fields.get('id');
      const idToken = idField?.find((entry) => entry.type === 'string');
      if (!idToken) {
        throw new Error(`${file}:${token.line}: struct 字面量缺少可解析的 id 字符串`);
      }
      const literal = { id: idToken.value, line: token.line, fields, updateBase };
      if (isDefault) {
        if (defaultLiteral) throw new Error(`${file}: impl Default for Theme 里出现了多个 struct 字面量`);
        defaultLiteral = literal;
      }
      if (literals.has(literal.id)) {
        throw new Error(`${file}:${token.line}: 空间 id「${literal.id}」重复定义`);
      }
      literals.set(literal.id, literal);
    }
  }
  if (!defaultLiteral) throw new Error(`${file}: impl Default for Theme 里没有 struct 字面量`);

  const palettes = new Map();
  for (const [id, literal] of literals) {
    const colors = new Map();
    for (const field of Object.values(SPACE_SLOTS)) {
      const value = literal.fields.get(field);
      if (value) {
        colors.set(field, singleColor(value, `${file}:${literal.line} 空间 ${id} 字段 ${field}`));
        continue;
      }
      if (!literal.updateBase) {
        throw new Error(`${file}:${literal.line} 空间 ${id} 缺少字段 ${field} 且没有 ..Theme::default()`);
      }
      const base = literal.updateBase.some((token) => token.type === 'ident' && token.value === 'default');
      if (!base) {
        throw new Error(`${file}:${literal.line} 空间 ${id} 的 struct 更新基座不是 Theme::default()`);
      }
      const inherited = defaultLiteral.fields.get(field);
      if (!inherited) {
        throw new Error(`${file}: 空间 ${id} 继承的默认主题缺少字段 ${field}`);
      }
      colors.set(field, singleColor(inherited, `${file}:${defaultLiteral.line} 默认主题字段 ${field}`));
    }
    palettes.set(id, { line: literal.line, colors });
  }
  return palettes;
}

/** 双极性语义色：`fn <role>_hex(&self) -> u32 { if self.is_dark() { 暗 } else { 亮 } }`。 */
function readBipolarSemantic(tokens, file, fnName) {
  const label = `${file} fn ${fnName}`;
  const body = findFnBody(tokens, fnName, file);
  const chain = parseIfChain(tokens, body.open + 1, body.close, label);
  if (chain.branches.length !== 1 || !chain.elseBlock) {
    throw new Error(`${label}: 期望「if <暗> { … } else { … }」的单分支结构`);
  }
  const dark = conditionKind(chain.branches[0].cond, label);
  if (dark.kind !== 'polarity') throw new Error(`${label}: 期望极性条件，实际是 id 集合`);
  return {
    dark: singleColor(tokens.slice(chain.branches[0].open + 1, chain.branches[0].close), `${label} 暗色分支`),
    light: singleColor(tokens.slice(chain.elseBlock.open + 1, chain.elseBlock.close), `${label} 亮色分支`),
  };
}

/** 输入边界色：`let preferred = if … { } else if matches!(…) { } else { };`，按空间归入首个命中的分支。 */
function readBorderPreferred(tokens, file) {
  const label = `${file} fn ${BORDER_FN}`;
  const body = findFnBody(tokens, BORDER_FN, file);
  let binding = -1;
  for (let index = body.open + 1; index < body.close; index += 1) {
    if (
      tokens[index].type === 'ident' &&
      tokens[index].value === 'let' &&
      tokens[index + 1]?.type === 'ident' &&
      tokens[index + 1].value === BORDER_BINDING
    ) {
      binding = index + 2;
      break;
    }
  }
  if (binding < 0) throw new Error(`${label}: 找不到 let ${BORDER_BINDING}`);
  if (tokens[binding]?.type !== 'punct' || tokens[binding].value !== '=') {
    throw new Error(`${label}: let ${BORDER_BINDING} 缺少初始化`);
  }
  const chain = parseIfChain(tokens, binding + 1, body.close, label);
  if (!chain.elseBlock) throw new Error(`${label}: ${BORDER_BINDING} 的 if 链缺少 else 兜底分支`);
  if (tokens[chain.end]?.type !== 'punct' || tokens[chain.end].value !== ';') {
    throw new Error(`${label}: let ${BORDER_BINDING} 的 if 链没有以 ; 结束`);
  }
  const branches = chain.branches.map((branch) => ({
    condition: conditionKind(branch.cond, label),
    color: singleColor(tokens.slice(branch.open + 1, branch.close), `${label} 分支`),
  }));
  branches.push({
    condition: { kind: 'fallback' },
    color: singleColor(tokens.slice(chain.elseBlock.open + 1, chain.elseBlock.close), `${label} else 分支`),
  });
  return branches;
}

/** 四色墨痕：亮色取 `highlight_color_hex` 的 match 分支，暗色取 `highlight_color_hex_for` 的暗色分支。 */
function readHighlightInks(tokens, file) {
  const lightLabel = `${file} fn ${HIGHLIGHT_LIGHT_FN}`;
  const lightBody = findFnBody(tokens, HIGHLIGHT_LIGHT_FN, file);
  const light = new Map();
  for (const arm of parseMatchArms(tokens, lightBody.open + 1, lightBody.close, lightLabel)) {
    const ids = arm.pattern.filter((token) => token.type === 'string').map((token) => token.value);
    if (ids.length === 0) continue;
    const candidates = colorCandidates(arm.expr);
    if (candidates.length > 1) {
      throw new Error(`${lightLabel}: 分支「${describe(arm.pattern)}」有多个颜色字面量`);
    }
    for (const id of ids) light.set(id, candidates[0] ?? null);
  }

  const darkLabel = `${file} fn ${HIGHLIGHT_DARK_FN}`;
  const darkBody = findFnBody(tokens, HIGHLIGHT_DARK_FN, file);
  const chain = parseIfChain(tokens, darkBody.open + 1, darkBody.close, darkLabel);
  if (chain.branches.length !== 1 || !chain.elseBlock) {
    throw new Error(`${darkLabel}: 期望「if <暗> { match … } else { … }」的单分支结构`);
  }
  const darkCondition = conditionKind(chain.branches[0].cond, darkLabel);
  if (darkCondition.kind !== 'polarity') throw new Error(`${darkLabel}: 期望极性条件`);
  const dark = new Map();
  for (const arm of parseMatchArms(tokens, chain.branches[0].open + 1, chain.branches[0].close, darkLabel)) {
    const ids = arm.pattern.filter((token) => token.type === 'string').map((token) => token.value);
    if (ids.length === 0) continue;
    const candidates = colorCandidates(arm.expr);
    if (candidates.length > 1) {
      throw new Error(`${darkLabel}: 分支「${describe(arm.pattern)}」有多个颜色字面量`);
    }
    for (const id of ids) dark.set(id, candidates[0] ?? null);
  }

  const elseTokens = tokens.slice(chain.elseBlock.open + 1, chain.elseBlock.close);
  if (colorCandidates(elseTokens).length > 0) {
    throw new Error(`${darkLabel}: 亮色分支自带颜色字面量，会与 ${HIGHLIGHT_LIGHT_FN} 形成双真源`);
  }
  if (!elseTokens.some((token) => token.type === 'ident' && token.value === HIGHLIGHT_LIGHT_FN)) {
    throw new Error(`${darkLabel}: 亮色分支必须复用 ${HIGHLIGHT_LIGHT_FN}`);
  }
  return { light, dark };
}

/** 电台内联字面量：整个函数体里的颜色候选集合。 */
function readRadioLiterals(tokens, file) {
  const body = findFnBody(tokens, RADIO_FN, file);
  return colorCandidates(tokens.slice(body.open + 1, body.close));
}

// ---------------------------------------------------------------------------------------------
// 门禁
// ---------------------------------------------------------------------------------------------

async function main() {
  const quiet = process.argv.includes('--quiet');
  const { doc, flat } = await loadTokens();

  const sources = {};
  for (const [key, relative] of Object.entries(RUST_SOURCES)) {
    const text = await readFile(path.join(REPO_ROOT, relative), 'utf8');
    sources[key] = { file: relative, tokens: tokenizeRust(text) };
  }

  const tokenHex = (tokenPath) => {
    const token = flat.get(tokenPath);
    if (!token || token.type !== 'color') throw new Error(`令牌真源里没有颜色令牌 ${tokenPath}`);
    return token.value.hex.toLowerCase();
  };

  const rows = [];
  const checked = new Set();
  const addRow = ({ tokenPath, code, codeRef, note }) => {
    checked.add(tokenPath);
    const expected = tokenHex(tokenPath);
    rows.push({
      tokenPath,
      tokenHex: expected,
      codeHex: code ? code.hex : null,
      codeRef,
      note: note ?? '',
      status: !code ? 'missing' : code.hex === expected ? 'ok' : 'drift',
    });
  };

  // 1) 九套内置空间
  const palettes = readSpacePalettes(sources.palette.tokens, sources.palette.file);
  const tokenSpaces = spaceIds(doc);
  for (const spaceId of tokenSpaces) {
    const palette = palettes.get(spaceId);
    for (const [slot, field] of Object.entries(SPACE_SLOTS)) {
      const tokenPath = `color.space.${spaceId}.${slot}`;
      if (!palette) {
        addRow({ tokenPath, code: null, codeRef: '—', note: `Rust 侧没有空间 ${spaceId}` });
        continue;
      }
      addRow({
        tokenPath,
        code: palette.colors.get(field),
        codeRef: `${sources.palette.file}:${palette.colors.get(field).line}`,
        note: `Theme.${field}`,
      });
    }
  }
  const codeOnlySpaces = [...palettes.keys()].filter((id) => !tokenSpaces.includes(id));
  for (const id of codeOnlySpaces) {
    rows.push({
      tokenPath: `（代码独有空间）${id}`,
      tokenHex: '—',
      codeHex: '—',
      codeRef: `${sources.palette.file}:${palettes.get(id).line}`,
      note: '令牌真源里没有这套空间',
      status: 'drift',
    });
  }

  // 2) 输入边界色：按空间的 borderVariant 归入 if 链分支
  const borderBranches = readBorderPreferred(sources.meta.tokens, sources.meta.file);
  for (const spaceId of tokenSpaces) {
    const variant = doc.color.space[spaceId].$extensions['com.glow.borderVariant'];
    const polarity = doc.color.space[spaceId].$extensions['com.glow.polarity'];
    const tokenPath = `color.border.${variant}`;
    const branch = borderBranches.find((candidate) => {
      if (candidate.condition.kind === 'polarity') return candidate.condition.polarity === polarity;
      if (candidate.condition.kind === 'ids') return candidate.condition.ids.includes(spaceId);
      return true;
    });
    if (!branch) {
      addRow({ tokenPath, code: null, codeRef: '—', note: `${spaceId}: if 链没有覆盖这套空间` });
      continue;
    }
    addRow({
      tokenPath,
      code: branch.color,
      codeRef: `${sources.meta.file}:${branch.color.line}`,
      note:
        branch.condition.kind === 'polarity'
          ? `${spaceId}: 极性分支`
          : branch.condition.kind === 'ids'
            ? `${spaceId}: id 集合分支`
            : `${spaceId}: else 兜底分支`,
    });
  }

  // 3) 双极性语义色
  const tokenRoles = Object.keys(doc.color.semantic).filter((key) => !key.startsWith('$'));
  for (const role of tokenRoles) {
    const fnName = SEMANTIC_FNS[role];
    if (!fnName) throw new Error(`语义色角色 ${role} 没有登记对应的 Rust 函数`);
    const { dark, light } = readBipolarSemantic(sources.meta.tokens, sources.meta.file, fnName);
    addRow({
      tokenPath: `color.semantic.${role}.dark`,
      code: dark,
      codeRef: `${sources.meta.file}:${dark.line}`,
      note: `${fnName}() 暗色分支`,
    });
    addRow({
      tokenPath: `color.semantic.${role}.light`,
      code: light,
      codeRef: `${sources.meta.file}:${light.line}`,
      note: `${fnName}() 亮色分支`,
    });
  }

  // 4) 四色墨痕
  const inks = readHighlightInks(sources.meta.tokens, sources.meta.file);
  const tokenInks = Object.keys(doc.color.highlight).filter((key) => !key.startsWith('$'));
  for (const ink of tokenInks) {
    for (const polarity of ['light', 'dark']) {
      const tokenPath = `color.highlight.${ink}.${polarity}`;
      const code = inks[polarity].get(ink) ?? null;
      addRow({
        tokenPath,
        code,
        codeRef: code ? `${sources.meta.file}:${code.line}` : '—',
        note: code ? `${polarity === 'light' ? HIGHLIGHT_LIGHT_FN : HIGHLIGHT_DARK_FN}() match 分支` : 'Rust 侧没有这个墨痕分支',
      });
    }
  }
  for (const polarity of ['light', 'dark']) {
    for (const id of inks[polarity].keys()) {
      if (!tokenInks.includes(id)) {
        rows.push({
          tokenPath: `（代码独有墨痕）${polarity}.${id}`,
          tokenHex: '—',
          codeHex: '—',
          codeRef: sources.meta.file,
          note: '令牌真源里没有这个墨痕',
          status: 'drift',
        });
      }
    }
  }

  // 5) 电台三色（lamp-amber 见 EXEMPT）
  const radioLiterals = readRadioLiterals(sources.radio.tokens, sources.radio.file);
  const radioTokens = Object.keys(doc.color.radio).filter((key) => !key.startsWith('$'));
  for (const key of radioTokens) {
    const tokenPath = `color.radio.${key}`;
    if (EXEMPT.has(tokenPath)) continue;
    const expected = tokenHex(tokenPath);
    const match = radioLiterals.find((candidate) => candidate.hex === expected);
    addRow({
      tokenPath,
      code: match ?? null,
      codeRef: match ? `${sources.radio.file}:${match.line}` : '—',
      note: `${RADIO_FN}() 内的内联字面量`,
    });
  }

  // 覆盖：每个颜色令牌要么被校验，要么显式豁免
  const colorTokens = [...flat.values()].filter((token) => token.type === 'color').map((token) => token.path);
  const uncovered = colorTokens.filter((tokenPath) => !checked.has(tokenPath) && !EXEMPT.has(tokenPath));
  const staleExemptions = [...EXEMPT.keys()].filter((tokenPath) => !colorTokens.includes(tokenPath));

  const failures = rows.filter((row) => row.status !== 'ok');

  if (!quiet) {
    const widths = {
      token: Math.max(...rows.map((row) => row.tokenPath.length)),
      tokenHex: Math.max(...rows.map((row) => row.tokenHex.length)),
      codeHex: Math.max(...rows.map((row) => (row.codeHex ?? '缺失').length)),
    };
    console.log('[check-token-drift] 令牌值 vs 代码值：');
    for (const row of rows) {
      const status = row.status === 'ok' ? 'ok  ' : row.status === 'drift' ? 'FAIL' : 'MISS';
      console.log(
        `[check-token-drift] ${status} ${row.tokenPath.padEnd(widths.token)}  令牌 ${row.tokenHex.padEnd(widths.tokenHex)}  代码 ${(row.codeHex ?? '缺失').padEnd(widths.codeHex)}  ${row.codeRef}  ${row.note}`,
      );
    }
  }

  console.log(
    `[check-token-drift] ${rows.length} 个槽位逐一比对（${tokenSpaces.length} 套空间）；${failures.length} 处漂移；${colorTokens.length} 个颜色令牌，${EXEMPT.size} 个显式豁免，${uncovered.length} 个未覆盖。`,
  );

  if (failures.length > 0) {
    console.error('[check-token-drift] 漂移明细（以哪边为准由主会话裁决，本门禁不改任何主题代码）：');
    for (const row of failures) {
      console.error(
        `  - ${row.tokenPath}: 令牌 ${row.tokenHex} vs 代码 ${row.codeHex ?? '缺失'}（${row.codeRef}${row.note ? `，${row.note}` : ''}）`,
      );
    }
  }
  if (uncovered.length > 0) {
    console.error('[check-token-drift] 既未校验也未登记豁免的颜色令牌：');
    for (const tokenPath of uncovered) console.error(`  - ${tokenPath}`);
  }
  if (staleExemptions.length > 0) {
    console.error('[check-token-drift] 豁免登记指向不存在的颜色令牌：');
    for (const tokenPath of staleExemptions) console.error(`  - ${tokenPath}`);
  }

  if (failures.length > 0 || uncovered.length > 0 || staleExemptions.length > 0) {
    process.exit(1);
  }
  console.log('[check-token-drift] OK: 手写 Rust 常量与设计令牌真源逐一相等。');
}

try {
  await main();
} catch (error) {
  // 结构与预期不符（而不是数值漂移）：拒绝猜测，直接失败。
  console.error(`[check-token-drift] 解析失败：${error.message}`);
  process.exit(2);
}
