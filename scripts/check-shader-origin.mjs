#!/usr/bin/env node
// 电台着色器来源门禁：web/src/radio/shaders/ 下的每个文件都必须自带来源声明，且不得出现第三方着色器代码的特征标识。
//
// 背景：DESIGN.md §1 / §6.2 明写「雨窗为本项目自研的珠粒/细流场，不含第三方着色器代码」。本门禁把这句话变成可执行的否定断言：
//   1. 来源声明：每个文件的前 100 行注释里必须有一句可核对的自研声明（见 ORIGIN_PATTERNS）。
//   2. 第三方特征：Shadertoy 约定（mainImage / iChannel* / iTime / iResolution …）、Shadertoy 知名着色器名、
//      以及第三方 GLSL 库（shader-skills / iq 风格）的具名函数一律零命中。
//   3. 版权行：任何提到 shadertoy / the book of shaders / creativecommons 许可的注释行都算违规。
//   4. sd[A-Z]* 家族：SDF 库函数名以 sd + 大写字母开头，本项目自写的同类辅助函数必须在 SELF_AUTHORED 里逐个登记；
//      未登记的 sd* 标识符按「疑似第三方库函数」失败，登记了却找不到的按「登记腐烂」失败。
//
// 退出码：0 = 全部通过；1 = 存在违规（缺声明 / 命中第三方特征 / 登记腐烂）；2 = 读取失败（目录不存在或不可读）。
//
// 用法：node scripts/check-shader-origin.mjs [--dir <着色器目录>] [--quiet]

import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = fileURLToPath(new URL('..', import.meta.url));
const DEFAULT_DIR = path.join(REPO_ROOT, 'web', 'src', 'radio', 'shaders');

/** 来源声明只在前这么多行里找：它必须是文件头声明，不能是正文深处的一句闲聊。 */
const DECLARATION_WINDOW = 100;

/** 可接受的来源声明措辞（注释行内，大小写不敏感的中文/英文）。 */
const ORIGIN_PATTERNS = [
  /自研/,
  /原创/,
  /@origin\b/i,
  /independent implementation/i,
  /written for this project/i,
  /no third-party shader code/i,
  /original work/i,
];

/** 具名第三方特征：Shadertoy 约定 + 知名着色器 + 第三方 GLSL 库函数。全文件零命中，不可用登记豁免。 */
const BANNED_IDENTIFIERS = [
  // Shadertoy 入口与内置 uniform
  'mainImage',
  'iChannel0',
  'iChannel1',
  'iChannel2',
  'iChannel3',
  'iChannelTime',
  'iTime',
  'iResolution',
  'iMouse',
  'iFrame',
  'iDate',
  'iSampleRate',
  'iGlobalTime',
  // Shadertoy 知名着色器名（BigWings / iq 等）
  'Heartfelt',
  'Seascape',
  'ProteanClouds',
  'Elevated',
  'Rainforest',
  'Auroras',
  // 第三方 GLSL 库具名函数（shader-skills glsl/ 与 iq 风格 SDF 库）
  'tonemapAgX',
  'pcg3d',
  'pcg4d',
  'fbm',
  'sdRoundCone',
  'sdRoundedBox',
  'sdRoundedBox2D',
  'sdBoxFrame',
  'sdHexPrism',
  'sdOctahedron',
  'sdEllipsoid',
  'sdVesica',
  'sdCapsule',
  'sdCylinder',
  'sdTorus',
  'sdOnion',
  'sdCutSphere',
  'sdCutHollowSphere',
];

/** 版权 / 出处行：提到这些来源的注释一律拒绝。 */
const BANNED_LINE_PATTERNS = [
  /shadertoy/i,
  /book\s*of\s*shaders/i,
  /bookofshaders/i,
  /creativecommons\.org\/licenses/i,
  /\bCC[ -]BY\b/i,
];

/**
 * 本项目自写的 sd* 辅助函数（登记处）。
 * 登记项必须真实出现在指定文件里，否则按「登记腐烂」失败——防止豁免变成永久黑洞。
 */
const SELF_AUTHORED = {
  sdRoundBox: {
    file: 'common.ts',
    reason: '通用圆角矩形有符号距离公式，本项目自写，未拷贝任何库函数文件',
  },
  sdSegment: {
    file: 'rainGlass.ts',
    reason: '点到线段的距离，本项目自写的擦雾笔刷几何，未拷贝任何库函数文件',
  },
};

const SD_FAMILY = /\bsd[A-Z][A-Za-z0-9_]*/g;

function parseArgs(argv) {
  const options = { dir: DEFAULT_DIR, quiet: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--quiet') options.quiet = true;
    else if (arg === '--dir') {
      const value = argv[i + 1];
      if (!value) throw new Error('--dir 需要一个目录参数');
      options.dir = path.resolve(value);
      i += 1;
    } else {
      throw new Error(`未知参数：${arg}`);
    }
  }
  return options;
}

const isCommentLine = (line) => /^\s*(\/\/|\/\*|\*|\*\/)/.test(line);

function lineOf(text, index) {
  let line = 1;
  for (let i = 0; i < index; i += 1) if (text[i] === '\n') line += 1;
  return line;
}

function scanFile(name, text) {
  const findings = [];
  const lines = text.split(/\r?\n/);

  // 1) 来源声明
  const declared = lines
    .slice(0, DECLARATION_WINDOW)
    .some((line) => isCommentLine(line) && ORIGIN_PATTERNS.some((pattern) => pattern.test(line)));
  if (!declared) {
    findings.push({
      rule: 'missing-origin-declaration',
      line: 1,
      snippet: `前 ${DECLARATION_WINDOW} 行注释里没有来源声明（可用措辞：自研 / 原创 / @origin / independent implementation / written for this project / no third-party shader code / original work）`,
    });
  }

  // 2) 具名第三方特征
  for (const identifier of BANNED_IDENTIFIERS) {
    const pattern = new RegExp(`\\b${identifier}\\b`, 'g');
    for (let match = pattern.exec(text); match !== null; match = pattern.exec(text)) {
      findings.push({
        rule: 'third-party-signature',
        line: lineOf(text, match.index),
        snippet: `命中第三方特征标识符 ${identifier}`,
      });
    }
  }

  // 3) 版权 / 出处行
  lines.forEach((line, index) => {
    if (!isCommentLine(line)) return;
    for (const pattern of BANNED_LINE_PATTERNS) {
      if (pattern.test(line)) {
        findings.push({
          rule: 'third-party-copyright-line',
          line: index + 1,
          snippet: line.trim().slice(0, 120),
        });
        break;
      }
    }
  });

  // 4) sd[A-Z]* 家族：只放行登记过的自写函数
  const seen = new Set();
  for (let match = SD_FAMILY.exec(text); match !== null; match = SD_FAMILY.exec(text)) {
    const identifier = match[0];
    if (seen.has(identifier)) continue;
    seen.add(identifier);
    const entry = SELF_AUTHORED[identifier];
    if (!entry) {
      findings.push({
        rule: 'unregistered-sd-function',
        line: lineOf(text, match.index),
        snippet: `${identifier} 未在 SELF_AUTHORED 登记；若确为本项目自写，请登记文件与理由`,
      });
    } else if (entry.file !== name) {
      findings.push({
        rule: 'sd-function-in-wrong-file',
        line: lineOf(text, match.index),
        snippet: `${identifier} 登记在 ${entry.file}，却出现在 ${name}`,
      });
    }
  }

  return { findings, sdIdentifiers: seen };
}

async function main() {
  const options = parseArgs(process.argv.slice(2));

  let entries;
  try {
    entries = await readdir(options.dir, { withFileTypes: true });
  } catch (error) {
    console.error(`[check-shader-origin] 读取失败：${options.dir}（${error.message}）`);
    process.exit(2);
  }

  const files = entries
    .filter((entry) => entry.isFile() && !entry.name.startsWith('.'))
    .map((entry) => entry.name)
    .sort();

  if (files.length === 0) {
    console.error(`[check-shader-origin] 读取失败：${options.dir} 下没有任何着色器文件`);
    process.exit(2);
  }

  const failures = [];
  const declaredFiles = [];
  const seenSelfAuthored = new Set();

  for (const name of files) {
    let text;
    try {
      text = await readFile(path.join(options.dir, name), 'utf8');
    } catch (error) {
      console.error(`[check-shader-origin] 读取失败：${name}（${error.message}）`);
      process.exit(2);
    }
    const { findings, sdIdentifiers } = scanFile(name, text);
    for (const identifier of sdIdentifiers) {
      if (SELF_AUTHORED[identifier]?.file === name) seenSelfAuthored.add(identifier);
    }
    if (findings.length === 0) declaredFiles.push(name);
    for (const finding of findings) failures.push({ file: name, ...finding });
  }

  // 登记腐烂：登记了却找不到的自写函数
  const staleRegistrations = Object.entries(SELF_AUTHORED).filter(
    ([identifier]) => !seenSelfAuthored.has(identifier),
  );
  for (const [identifier, entry] of staleRegistrations) {
    failures.push({
      file: entry.file,
      rule: 'stale-self-authored-registration',
      line: 1,
      snippet: `SELF_AUTHORED 登记了 ${identifier}，但 ${entry.file} 里找不到它`,
    });
  }

  // 有违规时全部走 stderr，保证 FAIL 明细与汇总的顺序稳定。
  const out = failures.length > 0 ? console.error : console.log;

  if (!options.quiet || failures.length > 0) {
    for (const failure of failures) {
      out(
        `[check-shader-origin] FAIL ${failure.file}:${failure.line} ${failure.rule} ${failure.snippet}`,
      );
    }
  }

  out(
    `[check-shader-origin] ${files.length} 个着色器文件；${declaredFiles.length} 个来源声明齐全；${Object.keys(SELF_AUTHORED).length} 个自写 sd* 登记（${staleRegistrations.length} 个腐烂）；${failures.length} 处违规。`,
  );

  if (failures.length > 0) {
    out(
      '[check-shader-origin] 修法：补一句来源声明注释；第三方代码一律不得进入 web/src/radio/（DESIGN.md §1 / §6.2）。',
    );
    process.exit(1);
  }
  out('[check-shader-origin] OK: 每个着色器文件都有来源声明，且零第三方特征命中。');
}

try {
  await main();
} catch (error) {
  console.error(`[check-shader-origin] 读取失败：${error.message}`);
  process.exit(2);
}
