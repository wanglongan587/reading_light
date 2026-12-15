import { build } from 'esbuild';
import { mkdir, readFile, writeFile } from 'node:fs/promises';

async function copyNormalizedLf(src, dst) {
  const raw = await readFile(src, 'utf8');
  const normalized = raw.replace(/\r\n/g, '\n').replace(/\r/g, '\n');
  await writeFile(dst, normalized, 'utf8');
}

await mkdir('dist', { recursive: true });
await build({ entryPoints: ['src/reader.ts'], bundle: true, outfile: 'dist/reader.js', format: 'iife', target: 'es2020', minify: true, legalComments: 'linked' });
await copyNormalizedLf('src/index.html', 'dist/index.html');
await copyNormalizedLf('src/reader.css', 'dist/reader.css');
await build({ entryPoints: ['src/radio/main.ts'], bundle: true, outfile: 'dist/radio.js', format: 'iife', target: 'es2020', minify: true, legalComments: 'linked' });
await copyNormalizedLf('src/radio/index.html', 'dist/radio.html');
await copyNormalizedLf('src/radio/radio.css', 'dist/radio.css');
