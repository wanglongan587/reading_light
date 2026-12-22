#!/usr/bin/env node
// Strict, read-only generated-artifact sync gate for Windows/macOS/Linux.
// Never modifies .git/index, never uses a temporary index, never ignores files.
// Distinguishes:
//   - raw byte drift (including CRLF vs LF EOL violation)
//   - normalized content drift (stale binding / source-vs-dist mismatch)
//   - staged substantive changes (index != HEAD)
//   - missing/deleted tracked files
//   - extra untracked files
//   - stale git index stat metadata on Windows (only tolerated when raw bytes
//     on disk are byte-for-byte identical to both index and HEAD AND pure LF).

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const rawArgs = process.argv.slice(2);
const dashDashIdx = rawArgs.indexOf('--');
const paths = dashDashIdx >= 0 ? rawArgs.slice(dashDashIdx + 1) : rawArgs;

if (paths.length === 0) {
  console.error('Usage: node scripts/check-generated-sync.mjs -- <path> [<path>...]');
  process.exit(2);
}

function runGit(args, { binary = false } = {}) {
  const res = spawnSync('git', args, {
    encoding: binary ? undefined : 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  });
  if (res.error) {
    throw res.error;
  }
  return {
    status: res.status ?? 1,
    stdout: res.stdout ?? (binary ? Buffer.alloc(0) : ''),
    stderr: (res.stderr ?? '').toString('utf8'),
  };
}

function sha256(buf) {
  return createHash('sha256').update(buf).digest('hex');
}

function normalizeLf(buf) {
  const text = buf.toString('utf8').replace(/\r\n/g, '\n').replace(/\r/g, '\n');
  return Buffer.from(text, 'utf8');
}

function hasCr(buf) {
  return buf.includes(0x0d);
}

// 1. Enumerate tracked files under target paths
const lsRes = runGit(['ls-files', '-z', '--', ...paths]);
if (lsRes.status !== 0) {
  console.error(`git ls-files failed: ${lsRes.stderr.trim()}`);
  process.exit(1);
}
const trackedFiles = lsRes.stdout
  .split('\0')
  .filter((s) => s.length > 0);

if (trackedFiles.length === 0) {
  console.error(`FAIL: no tracked files matched paths: ${paths.join(', ')}`);
  process.exit(1);
}

// 2. Collect git diagnostics (strictly read-only)
const eolRes = runGit(['ls-files', '--eol', '--', ...paths]);
const diffWorktreeRes = runGit(['diff', '--exit-code', '--name-status', '--', ...paths]);
const diffStagedRes = runGit(['diff', '--cached', '--exit-code', '--name-status', '--', ...paths]);
const statusRes = runGit(['status', '--porcelain=v1', '--untracked-files=all', '--', ...paths]);

const errors = [];
const notes = [];

// Files git does not treat as text (`attr/-text`: the embedded TTF fonts marked `binary` in
// .gitattributes) have no EOL policy — a font legitimately contains 0x0D bytes, and LF-normalizing
// it would corrupt the face. They are still compared byte-for-byte against index and HEAD.
const binaryFiles = new Set();
for (const line of eolRes.stdout.split(/\r?\n/)) {
  const tab = line.indexOf('\t');
  if (tab < 0) continue;
  if (line.slice(0, tab).includes('attr/-text')) {
    binaryFiles.add(line.slice(tab + 1));
  }
}

// 3. Parse porcelain status (staged, unstaged, deleted, untracked)
const statusLines = statusRes.stdout
  .split(/\r?\n/)
  .filter((line) => line.length >= 3);

const porcelainByPath = new Map();
for (const line of statusLines) {
  const x = line[0];
  const y = line[1];
  let filePath = line.slice(3);
  if (filePath.includes(' -> ')) {
    filePath = filePath.split(' -> ').pop();
  }
  if (filePath.startsWith('"') && filePath.endsWith('"')) {
    filePath = JSON.parse(filePath);
  }
  porcelainByPath.set(filePath, { x, y, raw: line });

  if (x === '?' && y === '?') {
    errors.push(`UNTRACKED artifact: ${filePath}`);
  } else if (x !== ' ') {
    errors.push(`STAGED change (${x}${y}): ${filePath}`);
  } else if (y === 'D') {
    errors.push(`MISSING/DELETED tracked file (${x}${y}): ${filePath}`);
  } else if (y !== ' ' && y !== 'M') {
    errors.push(`UNEXPECTED git status (${x}${y}): ${filePath}`);
  }
}

if (diffStagedRes.status !== 0) {
  errors.push(
    `STAGED diff non-zero (git diff --cached --exit-code):\n${diffStagedRes.stdout.trim()}`
  );
}

if (diffWorktreeRes.status !== 0) {
  errors.push(
    `WORKTREE content diff non-zero (git diff --exit-code):\n${diffWorktreeRes.stdout.trim()}`
  );
}

// 4. Byte-for-byte + LF-normalized comparison across HEAD, index, and worktree
for (const file of trackedFiles) {
  const absPath = resolve(file);
  if (!existsSync(absPath)) {
    errors.push(`MISSING on disk: ${file}`);
    continue;
  }

  const worktreeBuf = readFileSync(absPath);
  const indexRes = runGit(['cat-file', 'blob', `:${file}`], { binary: true });
  const headRes = runGit(['cat-file', 'blob', `HEAD:${file}`], { binary: true });

  if (indexRes.status !== 0) {
    errors.push(`INDEX read failed for ${file}: ${indexRes.stderr.trim()}`);
    continue;
  }
  if (headRes.status !== 0) {
    errors.push(`HEAD read failed for ${file} (newly staged/uncommitted?): ${headRes.stderr.trim()}`);
    continue;
  }

  const indexBuf = indexRes.stdout;
  const headBuf = headRes.stdout;

  const wtRaw = sha256(worktreeBuf);
  const idxRaw = sha256(indexBuf);
  const headRaw = sha256(headBuf);

  const wtNorm = sha256(normalizeLf(worktreeBuf));
  const idxNorm = sha256(normalizeLf(indexBuf));
  const headNorm = sha256(normalizeLf(headBuf));

  const isBinary = binaryFiles.has(file);

  if (idxRaw !== headRaw) {
    if (!isBinary && idxNorm === headNorm) {
      errors.push(
        `STAGED EOL drift in ${file}: index raw sha=${idxRaw.slice(0, 12)} != HEAD raw sha=${headRaw.slice(0, 12)} (normalized LF matches)`
      );
    } else {
      errors.push(
        `STAGED content drift in ${file}: index sha=${idxRaw.slice(0, 12)} != HEAD sha=${headRaw.slice(0, 12)}`
      );
    }
  }

  if (wtRaw !== idxRaw) {
    if (!isBinary && wtNorm === idxNorm) {
      errors.push(
        `EOL-ONLY drift in ${file}: working tree raw bytes differ (${hasCr(worktreeBuf) ? 'contains CR/CRLF' : 'LF'}) from index (${hasCr(indexBuf) ? 'contains CR/CRLF' : 'LF'}), normalized LF content matches (${wtNorm.slice(0, 12)})`
      );
    } else {
      errors.push(
        `CONTENT drift in ${file}: working tree sha=${wtRaw.slice(0, 12)} != index sha=${idxRaw.slice(0, 12)} (normalized wt=${wtNorm.slice(0, 12)} != idx=${idxNorm.slice(0, 12)})`
      );
    }
  } else if (hasCr(worktreeBuf) && !isBinary) {
    errors.push(
      `EOL policy violation in ${file}: generated artifact contains CR/CRLF bytes (expected LF)`
    );
  } else {
    const entry = porcelainByPath.get(file);
    if (entry && entry.x === ' ' && entry.y === 'M') {
      notes.push(
        `INDEX-STAT-ONLY (${file}): git status reported ' M', but raw worktree == index == HEAD (sha256=${wtRaw.slice(0, 12)}, pure LF) and both git diff and git diff --cached exited 0.`
      );
    }
  }
}

// 5. Emit clear structured summary
console.log(`[check-generated-sync] paths: ${paths.join(', ')}`);
console.log(`[check-generated-sync] tracked files (${trackedFiles.length}): ${trackedFiles.join(', ')}`);
console.log(`[check-generated-sync] git ls-files --eol:\n${eolRes.stdout.trim()}`);
console.log(
  `[check-generated-sync] git diff exit=${diffWorktreeRes.status}, git diff --cached exit=${diffStagedRes.status}, git status entries=${statusLines.length}`
);

for (const note of notes) {
  console.log(`[check-generated-sync] NOTE: ${note}`);
}

if (binaryFiles.size > 0) {
  console.log(
    `[check-generated-sync] binary artifacts (${binaryFiles.size}, byte-for-byte only, no EOL policy): ${[...binaryFiles].join(', ')}`
  );
}

if (errors.length > 0) {
  console.error(`[check-generated-sync] FAILED (${errors.length} issue(s)):`);
  for (const err of errors) {
    console.error(`  - ${err}`);
  }
  process.exit(1);
}

console.log('[check-generated-sync] OK: generated artifacts match HEAD & index byte-for-byte (LF).');
process.exit(0);
