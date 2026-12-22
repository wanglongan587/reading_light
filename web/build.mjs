import { build } from 'esbuild';
import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';

async function copyNormalizedLf(src, dst) {
  const raw = await readFile(src, 'utf8');
  const normalized = raw.replace(/\r\n/g, '\n').replace(/\r/g, '\n');
  await writeFile(dst, normalized, 'utf8');
}

/**
 * Port of futurepress/epub.js PR #1421 (still open upstream, see issue #1420).
 *
 * Chromium's XML parser has a window where it rejects a DOCTYPE whose root name runs straight
 * into the internal subset (`<!DOCTYPE html[]>`), although the whitespace before `[` is optional
 * in XML. epub.js hands every section to `DOMParser` as `application/xhtml+xml`, so on an
 * affected runtime such a chapter renders as a parse-error page instead of the text.
 *
 * The failure does not reproduce on the Chromium 159 we test with (2026-12-18), but the upstream
 * fix is still unmerged and WebView2 runtimes in the field differ, so the one-line repair is
 * applied at build time instead of leaving it to chance. Only the prolog DOCTYPE is touched; a
 * literal one inside CDATA or a comment stays as written. If upstream ever ships the fix, the
 * anchor below disappears and the build fails loudly instead of silently dropping the guard.
 */
const epubDoctypeSubsetFix = {
  name: 'epub-doctype-internal-subset',
  setup(pluginBuild) {
    pluginBuild.onLoad({ filter: /node_modules[\\/]epubjs[\\/]src[\\/]utils[\\/]core\.js$/ }, async (args) => {
      const source = await readFile(args.path, 'utf8');
      const anchor = 'doc = new Parser().parseFromString(markup, mime);';
      if (!source.includes(anchor)) {
        throw new Error(`epub.js core.js changed: doctype guard anchor not found in ${args.path}`);
      }
      const guard = [
        '// Chromium (Rust XML parser) rejects "<!DOCTYPE html[]>"; insert the optional space.',
        'markup = markup.replace(/^(\\s*(?:<\\?(?:(?!\\?>)[\\s\\S])*\\?>\\s*|<!--(?:(?!-->)[\\s\\S])*-->\\s*)*<!DOCTYPE\\s+[^\\s[>]+)\\[/, "$1 [");',
      ].join('\n\t');
      return { contents: source.replace(anchor, `${guard}\n\t${anchor}`), loader: 'js' };
    });
  },
};

await mkdir('dist', { recursive: true });
// Embedded reading fonts. The desktop shell serves the same files from assets/fonts through its
// custom protocol; dist/fonts keeps the static test server and any plain hosting path identical.
const fontDir = path.join('..', 'assets', 'fonts');
await mkdir(path.join('dist', 'fonts'), { recursive: true });
for (const file of (await readdir(fontDir)).filter((name) => name.endsWith('.ttf')).sort()) {
  await writeFile(path.join('dist', 'fonts', file), await readFile(path.join(fontDir, file)));
}
await build({ entryPoints: ['src/reader.ts'], bundle: true, outfile: 'dist/reader.js', format: 'iife', target: 'es2020', minify: true, legalComments: 'linked', plugins: [epubDoctypeSubsetFix] });
await copyNormalizedLf('src/index.html', 'dist/index.html');
await copyNormalizedLf('src/reader.css', 'dist/reader.css');
await build({ entryPoints: ['src/radio/main.ts'], bundle: true, outfile: 'dist/radio.js', format: 'iife', target: 'es2020', minify: true, legalComments: 'linked' });
await copyNormalizedLf('src/radio/index.html', 'dist/radio.html');
await copyNormalizedLf('src/radio/radio.css', 'dist/radio.css');
