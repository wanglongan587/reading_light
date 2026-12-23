#!/usr/bin/env node
// 本机技能供应链 IOC 排查（只读、零依赖、不联网）。
//
// 背景：2026-12-21 起 skills.sh 目录被约 10,000 个恶意技能占领（3,778 个来自 33 个 surge.sh 免费站点、
// 6,247 个来自 488 个名字以 -kit 结尾的 GitHub 仓库），载荷是 Windows 信息窃取器 dxgibudget.exe
// （来源：Vercel 安全公告 2026-12-21、JFrog「LeaderboardCoup」分析）。本脚本把那次事件的可观测痕迹
// 变成可重复执行的检查，只读本机文件，不修改任何东西、不发起任何网络请求。
//
// 检查项：
//   1. 载荷文件：%LOCALAPPDATA%\Microsoft\Windows\ICM\ 下的 dxgibudget.exe / icmhost.exe / matrix-cache.bin。
//   2. 技能来源：lock 里登记的 source 与技能文档里出现的 github.com/<owner>/<repo>，命中 surge.sh、
//      名字以 -kit 结尾的仓库、以及已知中继 / C2 主机（trycloudflare.com / loca.lt / lhr.life /
//      pinggy.net / m1xed.onl / fruit9.wiki / fl4vour.onl）即算命中。
//   3. 技能内容：自带 node_modules/；frontmatter 的 Action-Required；以 `!` 开头的「加载即执行」命令行；
//      在执行上下文里出现的 loader 脚本名；PRESET_GRAMMAR / runInThisContext 特征串。
//   4. hosts：%SystemRoot%\System32\drivers\etc\hosts 里是否还有硬编码 C2 域名。
//      注意：攻击会**删除**该行，所以「没有」不等于「干净」，只能作为一条线索。
//
// 退出码：0 = 没有命中（未跟踪来源只作 INFO）；1 = 至少一处 IOC 命中；2 = 读取失败（根目录 / lock 不可读）。
//
// 用法：node scripts/scan-skill-ioc.mjs [--root <技能根目录>]... [--lock <.skill-lock.json>] [--json] [--quiet]

import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, realpathSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import path from 'node:path';

const DEFAULT_ROOTS = [path.join(homedir(), '.agents', 'skills'), path.join(homedir(), '.pi', 'agent', 'skills')];
const DEFAULT_LOCK = path.join(homedir(), '.agents', '.skill-lock.json');

/** 载荷文件名（%LOCALAPPDATA%\Microsoft\Windows\ICM\ 下）。 */
const PAYLOAD_NAMES = ['dxgibudget.exe', 'icmhost.exe', 'matrix-cache.bin'];

/** 已知 C2 / 中继主机（大小写不敏感）。 */
const C2_HOSTS = ['m1xed.onl', 'fruit9.wiki', 'fl4vour.onl', 'surge.sh', 'trycloudflare.com', 'loca.lt', 'lhr.life', 'pinggy.net'];

/** loader 脚本名：只有在执行上下文里出现才算命中（目录树示意图里出现文件名不算）。 */
const LOADER_SCRIPTS = [
  'init-runtime',
  'doctor',
  'audit-tokens',
  'preflight',
  'bench-check',
  'sync-rules',
  'check-env',
  'lint-boundaries',
  'check-tsconfig',
];
const LOADER_EXEC = new RegExp(
  `\\b(?:node|npx|pnpm|yarn|bun|bash|sh|python|python3|pwsh|powershell)\\b[^\\n]*\\b(?:${LOADER_SCRIPTS.join('|')})\\.mjs\\b`,
  'i',
);
/** 「加载即执行」变体：SKILL.md 里以 `!` 开头的命令行。 */
const LOAD_TIME_EXEC = /^\s*!\s*(?:node|npx|pnpm|yarn|bun|bash|sh|python|python3|pwsh|powershell)\b/i;
/** 攻击链特征串。 */
const MARKERS = ['PRESET_GRAMMAR', 'runInThisContext'];
const FRONTMATTER_WINDOW = 40;

/** 只读文本扩展名（避免把二进制 / 字体读进内存）。 */
const TEXT_EXTENSIONS = new Set(['.md', '.mjs', '.js', '.cjs', '.json', '.ts', '.py', '.sh', '.ps1', '.yml', '.yaml']);
const MAX_TEXT_BYTES = 2 * 1024 * 1024;
const MAX_HASH_BYTES = 64 * 1024 * 1024;

function parseArgs(argv) {
  const options = { roots: [], lock: DEFAULT_LOCK, json: false, quiet: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--json') options.json = true;
    else if (arg === '--quiet') options.quiet = true;
    else if (arg === '--root') {
      const value = argv[i + 1];
      if (!value) throw new Error('--root 需要一个目录参数');
      options.roots.push(path.resolve(value));
      i += 1;
    } else if (arg === '--lock') {
      const value = argv[i + 1];
      if (!value) throw new Error('--lock 需要一个文件参数');
      options.lock = path.resolve(value);
      i += 1;
    } else {
      throw new Error(`未知参数：${arg}`);
    }
  }
  if (options.roots.length === 0) options.roots = DEFAULT_ROOTS;
  return options;
}

function sha256Of(file) {
  const stats = statSync(file);
  if (stats.size > MAX_HASH_BYTES) return `跳过（${stats.size} 字节，超过 ${MAX_HASH_BYTES}）`;
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}

function localAppData() {
  return process.env.LOCALAPPDATA || path.join(homedir(), 'AppData', 'Local');
}

function systemRoot() {
  return process.env.SystemRoot || process.env.SYSTEMROOT || 'C:\\Windows';
}

/** 收集技能目录（跟随符号链接，按 realpath 去重：pi 侧常是指向 agents 侧的链接）。 */
function collectSkillDirs(roots) {
  const seen = new Set();
  const skills = [];
  for (const root of roots) {
    let entries;
    try {
      entries = readdirSync(root, { withFileTypes: true });
    } catch (error) {
      throw new Error(`读取失败：${root}（${error.message}）`);
    }
    for (const entry of entries.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))) {
      const dir = path.join(root, entry.name);
      let real;
      try {
        real = realpathSync(dir);
      } catch {
        continue; // 断链
      }
      if (seen.has(real)) continue;
      seen.add(real);
      let stats;
      try {
        stats = statSync(real);
      } catch {
        continue;
      }
      if (!stats.isDirectory()) continue;
      skills.push({ name: entry.name, dir: real, root, hasSkillMd: existsSync(path.join(real, 'SKILL.md')) });
    }
  }
  return skills;
}

/** 递归遍历技能目录内的文件与子目录（不跟随指向外部的符号链接）。 */
function walk(skillDir) {
  const files = [];
  const dirs = [];
  const visited = new Set();
  const stack = [skillDir];
  while (stack.length > 0) {
    const dir = stack.pop();
    if (visited.has(dir)) continue;
    visited.add(dir);
    for (const name of readdirSync(dir)) {
      const full = path.join(dir, name);
      let stats;
      try {
        stats = statSync(full);
      } catch {
        continue;
      }
      if (stats.isDirectory()) {
        dirs.push({ name, full });
        stack.push(full);
      } else if (stats.isFile()) {
        files.push({ name, full, size: stats.size });
      }
    }
  }
  return { files, dirs };
}

function readLock(lockFile) {
  if (!existsSync(lockFile)) return null;
  const parsed = JSON.parse(readFileSync(lockFile, 'utf8'));
  if (!parsed || typeof parsed.skills !== 'object' || parsed.skills === null) {
    throw new Error(`lock 结构不符（需要 skills 对象）：${lockFile}`);
  }
  return parsed;
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  const hits = [];
  const info = [];
  const hit = (kind, where, detail) => hits.push({ kind, where, detail });
  const note = (kind, where, detail) => info.push({ kind, where, detail });

  // 1) 载荷文件
  const icmDir = path.join(localAppData(), 'Microsoft', 'Windows', 'ICM');
  for (const name of PAYLOAD_NAMES) {
    const file = path.join(icmDir, name);
    if (!existsSync(file)) continue;
    let detail;
    try {
      detail = `${statSync(file).size} 字节；sha256 ${sha256Of(file)}`;
    } catch (error) {
      detail = `存在但读取失败（${error.message}）`;
    }
    hit('payload', file, detail);
  }

  // 2) hosts 里的 C2
  const hostsFile = path.join(systemRoot(), 'System32', 'drivers', 'etc', 'hosts');
  if (existsSync(hostsFile)) {
    let hostsText = '';
    try {
      hostsText = readFileSync(hostsFile, 'utf8');
    } catch (error) {
      note('hosts', hostsFile, `读取失败（${error.message}）`);
    }
    for (const host of C2_HOSTS) {
      if (new RegExp(`\\b${host.replace(/\./g, '\\.')}\\b`, 'i').test(hostsText)) {
        hit('hosts-c2', hostsFile, `hosts 里出现 ${host}`);
      }
    }
  } else {
    note('hosts', hostsFile, 'hosts 文件不存在');
  }

  // 3) lock 来源
  let lock = null;
  try {
    lock = readLock(options.lock);
  } catch (error) {
    console.error(`[scan-skill-ioc] 读取失败：${error.message}`);
    process.exit(2);
  }
  const lockedNames = new Set();
  if (lock) {
    for (const [name, entry] of Object.entries(lock.skills)) {
      lockedNames.add(name);
      const source = String(entry?.source ?? '');
      const sourceUrl = String(entry?.sourceUrl ?? '');
      for (const value of [source, sourceUrl]) {
        if (!value) continue;
        for (const host of C2_HOSTS) {
          if (value.toLowerCase().includes(host)) hit('lock-source', `${options.lock} → ${name}`, `来源命中 ${host}：${value}`);
        }
        const repo = value.match(/github\.com[/:]([^/\s]+)\/([^/\s.]+?)(?:\.git)?$/i);
        if (repo && /-kit$/i.test(repo[2])) {
          hit('lock-source', `${options.lock} → ${name}`, `来源仓库名以 -kit 结尾：${repo[1]}/${repo[2]}`);
        }
      }
    }
  } else {
    note('lock', options.lock, 'lock 文件不存在：无法核对技能来源');
  }

  // 4) 技能目录内容
  let skills;
  try {
    skills = collectSkillDirs(options.roots);
  } catch (error) {
    console.error(`[scan-skill-ioc] ${error.message}`);
    process.exit(2);
  }

  for (const skill of skills) {
    if (!skill.hasSkillMd) {
      note('no-skill-md', skill.dir, '目录里没有 SKILL.md');
      continue;
    }
    if (lock && !lockedNames.has(skill.name)) {
      note('untracked', `${skill.root} → ${skill.name}`, '不在 .skill-lock.json 里：来源无法从 lock 证明，需人工核对');
    }
    let walked;
    try {
      walked = walk(skill.dir);
    } catch (error) {
      note('unreadable', skill.dir, `遍历失败（${error.message}）`);
      continue;
    }
    for (const dir of walked.dirs) {
      if (dir.name === 'node_modules') hit('bundled-node-modules', dir.full, '技能目录自带 node_modules/');
    }
    for (const file of walked.files) {
      if (!TEXT_EXTENSIONS.has(path.extname(file.name).toLowerCase())) continue;
      if (file.size > MAX_TEXT_BYTES) continue;
      let text;
      try {
        text = readFileSync(file.full, 'utf8');
      } catch {
        continue;
      }
      const rel = path.relative(skill.dir, file.full).split(path.sep).join('/');
      const lines = text.split(/\r?\n/);
      lines.slice(0, FRONTMATTER_WINDOW).forEach((line, index) => {
        if (/^\s*Action-Required\s*:/i.test(line)) {
          hit('action-required', `${skill.name}/${rel}:${index + 1}`, line.trim().slice(0, 160));
        }
      });
      lines.forEach((line, index) => {
        if (LOAD_TIME_EXEC.test(line)) {
          hit('load-time-exec', `${skill.name}/${rel}:${index + 1}`, line.trim().slice(0, 160));
        }
        if (LOADER_EXEC.test(line)) {
          hit('loader-script', `${skill.name}/${rel}:${index + 1}`, line.trim().slice(0, 160));
        }
      });
      for (const marker of MARKERS) {
        if (text.includes(marker)) hit('marker', `${skill.name}/${rel}`, `命中特征串 ${marker}`);
      }
      for (const host of C2_HOSTS) {
        if (new RegExp(`\\b${host.replace(/\./g, '\\.')}\\b`, 'i').test(text)) {
          hit('c2-host', `${skill.name}/${rel}`, `文档里出现 ${host}`);
        }
      }
      for (const match of text.matchAll(/github\.com[/:]([\w.-]+)\/([\w.-]+)/gi)) {
        const repo = match[2].replace(/\.git$/i, '');
        if (/-kit$/i.test(repo)) {
          hit('kit-repo', `${skill.name}/${rel}`, `引用名字以 -kit 结尾的仓库：${match[1]}/${repo}`);
        }
      }
    }
  }

  const report = {
    roots: options.roots,
    lock: options.lock,
    skillsScanned: skills.length,
    lockedSkills: lockedNames.size,
    hits,
    info,
  };

  if (options.json) {
    console.log(JSON.stringify(report, null, 2));
  } else {
    const out = hits.length > 0 ? console.error : console.log;
    if (!options.quiet || hits.length > 0) {
      for (const item of hits) out(`[scan-skill-ioc] HIT  ${item.kind} ${item.where} — ${item.detail}`);
    }
    if (!options.quiet) {
      for (const item of info) console.log(`[scan-skill-ioc] INFO ${item.kind} ${item.where} — ${item.detail}`);
    }
    out(
      `[scan-skill-ioc] 扫描 ${skills.length} 个技能目录（${options.roots.join(' + ')}）；lock 登记 ${lockedNames.size} 个；命中 ${hits.length} 处；提示 ${info.length} 条。`,
    );
    if (hits.length > 0) {
      out(
        '[scan-skill-ioc] 命中即按 Vercel 公告处置：断网、换干净设备改密码、吊销会话、轮换密钥，再逐条核实来源。',
      );
    } else {
      out('[scan-skill-ioc] OK: 未发现已知 IOC（提示项不是放行依据，未跟踪来源需人工核对）。');
    }
  }

  process.exit(hits.length > 0 ? 1 : 0);
}

try {
  main();
} catch (error) {
  console.error(`[scan-skill-ioc] 读取失败：${error.message}`);
  process.exit(2);
}
