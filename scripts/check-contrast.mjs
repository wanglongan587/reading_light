#!/usr/bin/env node
// WCAG 2.2 contrast gate over the design-token source of truth.
//
// Reads design/tokens/glow.tokens.json through scripts/tokens-build.mjs (same tree, same pair
// specification) and asserts every declared foreground/background combination against the
// DESIGN.md §2.2 thresholds:
//   body text            >= 7.0
//   auxiliary / accent   >= 4.5
//   focus ring / border  >= 3.0
// Ratios are compared before rounding, on relative luminance (never on RGB integers).
// Exits non-zero when any pair misses its threshold or when a color token is never checked.
//
// Usage: node scripts/check-contrast.mjs [--quiet]

import {
  contrastRatio,
  expandPairs,
  isDark,
  loadTokens,
  relativeLuminance,
  spaceIds,
} from './tokens-build.mjs';

const quiet = process.argv.includes('--quiet');

const { doc, flat } = await loadTokens();
const pairs = expandPairs(doc, flat);

const rows = pairs.map((pair) => {
  const ratio = contrastRatio(pair.fg.rgb, pair.bg.rgb);
  return {
    ...pair,
    ratio,
    pass: ratio >= pair.min,
  };
});

const failures = rows.filter((row) => !row.pass);

// Coverage: every color token must take part in at least one pair, otherwise a new color could
// ship without ever being measured.
const checkedPaths = new Set();
for (const row of rows) {
  checkedPaths.add(row.fg.path);
  checkedPaths.add(row.bg.path);
  if (row.bg.composite) {
    checkedPaths.add(row.bg.composite.base);
    checkedPaths.add(row.bg.composite.overlay);
  }
}
const colorTokens = [...flat.values()].filter((token) => token.type === 'color').map((token) => token.path);
const unchecked = colorTokens.filter((tokenPath) => !checkedPaths.has(tokenPath));

// Polarity sanity: the declared polarity must agree with the measured paper luminance.
const polarityErrors = [];
for (const spaceId of spaceIds(doc)) {
  const space = doc.color.space[spaceId];
  const paper = flat.get(`color.space.${spaceId}.paper`).value;
  const rgb = [
    Math.round(paper.components[0] * 255),
    Math.round(paper.components[1] * 255),
    Math.round(paper.components[2] * 255),
  ];
  const declared = space.$extensions['com.glow.polarity'];
  const measured = isDark(rgb) ? 'dark' : 'light';
  if (declared !== measured) {
    polarityErrors.push(`space "${spaceId}" declares polarity "${declared}" but paper luminance ${relativeLuminance(rgb).toFixed(4)} reads as "${measured}"`);
  }
}

if (!quiet) {
  const width = Math.max(...rows.map((row) => row.id.length));
  for (const row of rows) {
    const status = row.pass ? 'ok  ' : 'FAIL';
    console.log(
      `[check-contrast] ${status} ${row.id.padEnd(width)}  ${row.fg.hex} on ${row.bg.hex}  ${row.ratio.toFixed(2)}:1 (min ${row.min.toFixed(1)}, ${row.threshold})`,
    );
  }
}

console.log(
  `[check-contrast] ${rows.length} pairs checked across ${spaceIds(doc).length} spaces; ${failures.length} failing; ${colorTokens.length} color tokens, ${unchecked.length} unchecked.`,
);

if (failures.length > 0) {
  console.error('[check-contrast] FAILED pairs (unrounded ratio below threshold):');
  for (const row of failures) {
    console.error(
      `  - ${row.id}: ${row.fg.path} (${row.fg.hex}) on ${row.bg.path} (${row.bg.hex}) = ${row.ratio.toFixed(4)}:1 < ${row.min}:1`,
    );
  }
}
if (unchecked.length > 0) {
  console.error('[check-contrast] color tokens never used in a contrast pair:');
  for (const tokenPath of unchecked) {
    console.error(`  - ${tokenPath}`);
  }
}
if (polarityErrors.length > 0) {
  console.error('[check-contrast] polarity mismatches:');
  for (const message of polarityErrors) {
    console.error(`  - ${message}`);
  }
}

if (failures.length > 0 || unchecked.length > 0 || polarityErrors.length > 0) {
  process.exit(1);
}
console.log('[check-contrast] OK: every declared pair meets its DESIGN.md §2.2 threshold.');
