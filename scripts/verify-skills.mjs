#!/usr/bin/env node
// 已装 Agent Skills 完整性门禁：算出本机每个技能目录的规范化内容哈希，与基线文件逐一比对。
//
// 背景：技能是「会被模型当作指令执行」的供应链面。R11 §A 指出 skills CLI 的 lockfile v2 公开了可复算的
// 内容哈希规范；本脚本用同一算法对 ~/.agents/skills 与 ~/.pi/agent/skills 下每个含 SKILL.md 的技能目录
// 复算哈希，任何「被改写 / 被替换 / 新增 / 缺失」都能立刻发现。零依赖、只读、不联网。
//
// 哈希算法（skills lockfile v2）：
//   1. 收集技能目录内所有文件，跳过 metadata.json / .git / __pycache__ / .pypackages__；
//      跟随符号链接，跳过断链、环、指向 .git 的与超出技能目录范围的。
//   2. 路径相对技能目录，'/' 分隔。
//   3. 文本文件（无 NUL 字节）CRLF → LF，二进制不动。
//   4. 按原始 UTF-8 路径字节排序。
//   5. 依次喂进同一个 SHA-256：path、NUL、归一化后的十进制字节长度、NUL、文件内容。
//   6. 输出小写十六进制。
//
// 自检：每次运行都先用三组官方测试向量校验算法（空目录 / SKILL.md='# hi\n' / SKILL.md='a\n'+docs/b.md='b\n'），
// 不通过就拒绝继续（退出码 2）——不信任脚本就不许它下结论。
//
// 退出码：0 = 与基线一致（或首次运行写出了基线）；1 = 漂移（新增 / 缺失 / 被改写 / 结构异常）；2 = 读取失败。
//
// 用法：node scripts/verify-skills.mjs [--root <技能根目录>]... [--baseline <基线文件>] [--update-baseline] [--self-test] [--quiet]

import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = fileURLToPath(new URL('..', import.meta.url));
const DEFAULT_BASELINE = path.join(REPO_ROOT, 'docs', 'review', 'skills-baseline.json');
const DEFAULT_ROOTS = [
  { key: 'agents', dir: path.join(homedir(), '.agents', 'skills') },
  { key: 'pi', dir: path.join(homedir(), '.pi', 'agent', 'skills') },
];

/** 官方 README 的三组测试向量（skills lockfile v2）。 */
const TEST_VECTORS = [
  { name: 'empty dir', files: [], hash: 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855' },
  {
    name: 'SKILL.md = "# hi\\n"',
    files: [['SKILL.md', '# hi\n']],
    // 注意：R11 §A 转录的这条向量有一个字符错误（…bb0dd1acaf…），以 skills README 原文为准。
    hash: '93c36952d8843b33e68ae970ebabcc03e1687c9bb0dd1ecaf357060318952f55',
  },
  {
    name: 'SKILL.md = "a\\n" + docs/b.md = "b\\n"',
    files: [
      ['SKILL.md', 'a\n'],
      ['docs/b.md', 'b\n'],
    ],
    hash: 'b22c4d22aa319d2924312fa18fcbfedc88fa89c74dbd8f298c683e1caf7b7f24',
  },
];

const SKIP_NAMES = new Set(['metadata.json', '.git', '__pycache__', '__pypackages__']);

function parseArgs(argv) {
  const options = { roots: null, baseline: DEFAULT_BASELINE, update: false, selfTest: false, quiet: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--update-baseline') options.update = true;
    else if (arg === '--self-test') options.selfTest = true;
    else if (arg === '--quiet') options.quiet = true;
    else if (arg === '--root') {
      const value = argv[i + 1];
      if (!value) throw new Error('--root 需要一个目录参数');
      options.roots ??= [];
      options.roots.push({ key: path.basename(path.resolve(value)), dir: path.resolve(value) });
      i += 1;
    } else if (arg === '--baseline') {
      const value = argv[i + 1];
      if (!value) throw new Error('--baseline 需要一个文件参数');
      options.baseline = path.resolve(value);
      i += 1;
    } else {
      throw new Error(`未知参数：${arg}`);
    }
  }
  return options;
}

const isInside = (root, candidate) => candidate === root || candidate.startsWith(root + path.sep);

/** 收集技能目录内的文件（跟随符号链接，跳过断链 / 环 / 超出范围 / .git）。 */
function collectFiles(skillDir) {
  const rootReal = realpathSync(skillDir);
  const files = [];
  const visitedDirs = new Set();
  const stack = [rootReal];

  while (stack.length > 0) {
    const dir = stack.pop();
    if (visitedDirs.has(dir)) continue;
    visitedDirs.add(dir);

    for (const name of readdirSync(dir)) {
      if (SKIP_NAMES.has(name)) continue;
      const full = path.join(dir, name);
      let real;
      try {
        real = realpathSync(full);
      } catch {
        continue; // 断链
      }
      if (!isInside(rootReal, real)) continue; // 超出技能目录范围
      let stats;
      try {
        stats = statSync(real);
      } catch {
        continue;
      }
      if (stats.isDirectory()) stack.push(real);
      else if (stats.isFile()) files.push(real);
    }
  }

  return files.map((full) => {
    const rel = path.relative(rootReal, full).split(path.sep).join('/');
    const raw = readFileSync(full);
    const isText = !raw.includes(0);
    const body = isText ? Buffer.from(raw.toString('utf8').replace(/\r\n/g, '\n'), 'utf8') : raw;
    return { rel, body };
  });
}

/** skills lockfile v2 的目录内容哈希。 */
function hashEntries(entries) {
  const sorted = [...entries].sort((a, b) => Buffer.compare(Buffer.from(a.rel), Buffer.from(b.rel)));
  const hash = createHash('sha256');
  for (const entry of sorted) {
    hash.update(entry.rel);
    hash.update(Buffer.from([0]));
    hash.update(String(entry.body.length));
    hash.update(Buffer.from([0]));
    hash.update(entry.body);
  }
  return hash.digest('hex');
}

function hashSkillDir(skillDir) {
  const entries = collectFiles(skillDir);
  return { hash: hashEntries(entries), files: entries.length, bytes: entries.reduce((sum, e) => sum + e.body.length, 0) };
}

/** 每次运行前先自检算法；不通过就拒绝下结论。 */
function selfTest() {
  const results = [];
  for (const vector of TEST_VECTORS) {
    const dir = mkdtempSync(path.join(tmpdir(), 'verify-skills-'));
    try {
      for (const [rel, content] of vector.files) {
        const target = path.join(dir, ...rel.split('/'));
        mkdirSync(path.dirname(target), { recursive: true });
        writeFileSync(target, content, 'utf8');
      }
      const actual = hashSkillDir(dir).hash;
      results.push({ name: vector.name, expected: vector.hash, actual, pass: actual === vector.hash });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }
  return results;
}

function readBaseline(file) {
  if (!existsSync(file)) return null;
  let parsed;
  try {
    parsed = JSON.parse(readFileSync(file, 'utf8'));
  } catch (error) {
    throw new Error(`基线文件无法解析：${file}（${error.message}）`);
  }
  if (parsed?.schema !== 1 || typeof parsed.skills !== 'object' || parsed.skills === null) {
    throw new Error(`基线文件结构不符（需要 schema=1 与 skills 对象）：${file}`);
  }
  return parsed;
}

function writeBaseline(file, roots, skills) {
  const doc = {
    schema: 1,
    algorithm:
      'skills lockfile v2: sha256 over (path NUL decimal-length NUL content) for every file, CRLF->LF for text, UTF-8 path byte order',
    roots: Object.fromEntries(roots.map((root) => [root.key, root.dir])),
    skills,
  };
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `${JSON.stringify(doc, null, 2)}\n`, 'utf8');
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  const roots = options.roots ?? DEFAULT_ROOTS;

  const vectors = selfTest();
  if (!options.quiet || options.selfTest) {
    for (const vector of vectors) {
      console.log(`[verify-skills] self-test ${vector.pass ? 'OK  ' : 'FAIL'} ${vector.name} → ${vector.actual}`);
    }
  }
  if (vectors.some((vector) => !vector.pass)) {
    console.error('[verify-skills] 读取失败：哈希算法自检未通过，拒绝继续。');
    process.exit(2);
  }
  if (options.selfTest) {
    console.log('[verify-skills] OK: 三组官方测试向量全部命中。');
    process.exit(0);
  }

  const skills = {};
  const structural = [];
  for (const root of roots) {
    let entries;
    try {
      entries = readdirSync(root.dir, { withFileTypes: true });
    } catch (error) {
      console.error(`[verify-skills] 读取失败：${root.dir}（${error.message}）`);
      process.exit(2);
    }
    for (const entry of entries.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))) {
      const dir = path.join(root.dir, entry.name);
      let stats;
      try {
        stats = statSync(dir); // 跟随符号链接：pi 的技能目录常是指向别处的链接
      } catch {
        structural.push(`${root.key}/${entry.name}：无法读取（断链？）`);
        continue;
      }
      if (!stats.isDirectory()) continue;
      if (!existsSync(path.join(dir, 'SKILL.md'))) {
        structural.push(`${root.key}/${entry.name}：目录里没有 SKILL.md`);
        continue;
      }
      try {
        skills[`${root.key}/${entry.name}`] = hashSkillDir(dir);
      } catch (error) {
        console.error(`[verify-skills] 读取失败：${dir}（${error.message}）`);
        process.exit(2);
      }
    }
  }

  const baseline = readBaseline(options.baseline);
  if (baseline === null || options.update) {
    writeBaseline(options.baseline, roots, skills);
    console.log(
      `[verify-skills] ${baseline === null ? '首次运行，已生成基线' : '已按 --update-baseline 重写基线'}：${path.relative(REPO_ROOT, options.baseline)}（${Object.keys(skills).length} 个技能）。`,
    );
    process.exit(0);
  }

  const added = Object.keys(skills).filter((key) => !(key in baseline.skills)).sort();
  const missing = Object.keys(baseline.skills).filter((key) => !(key in skills)).sort();
  const modified = Object.keys(skills)
    .filter((key) => key in baseline.skills && baseline.skills[key].hash !== skills[key].hash)
    .sort();

  const out = added.length + missing.length + modified.length + structural.length > 0 ? console.error : console.log;
  if (!options.quiet || out === console.error) {
    for (const key of added) out(`[verify-skills] ADDED    ${key}（${skills[key].files} 个文件）`);
    for (const key of missing) out(`[verify-skills] MISSING  ${key}`);
    for (const key of modified) {
      out(
        `[verify-skills] MODIFIED ${key}  基线 ${baseline.skills[key].hash.slice(0, 12)}… → 现在 ${skills[key].hash.slice(0, 12)}…`,
      );
    }
    for (const note of structural) out(`[verify-skills] STRUCT   ${note}`);
  }

  out(
    `[verify-skills] ${Object.keys(skills).length} 个技能（${roots.map((root) => root.key).join(' + ')}）；新增 ${added.length}；缺失 ${missing.length}；被改写 ${modified.length}；结构异常 ${structural.length}。`,
  );

  if (added.length + missing.length + modified.length + structural.length > 0) {
    out('[verify-skills] 修法：确认是本人有意升级后跑 --update-baseline 重写基线；否则先查清是谁改写了技能目录。');
    process.exit(1);
  }
  out('[verify-skills] OK: 本机技能目录与基线逐一相等。');
}

try {
  main();
} catch (error) {
  console.error(`[verify-skills] 读取失败：${error.message}`);
  process.exit(2);
}
