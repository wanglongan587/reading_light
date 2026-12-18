import http from 'node:http';
import path from 'node:path';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(import.meta.dirname, '../..');
const port = Number(process.env.GLOW_PROTOTYPE_PORT || 4199);
const mime = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp',
  '.svg': 'image/svg+xml', '.mp4': 'video/mp4', '.webm': 'video/webm', '.woff2': 'font/woff2', '.md': 'text/markdown; charset=utf-8',
};

const server = http.createServer(async (req, res) => {
  try {
    const url = new URL(req.url, 'http://localhost');
    if (url.pathname === '/') {
      res.writeHead(302, { Location: '/prototype/' });
      res.end();
      return;
    }
    let pathname = decodeURIComponent(url.pathname);
    if (pathname === '/prototype') pathname = '/prototype/';
    if (pathname === '/prototype/') pathname = '/prototype/index.html';
    if (!pathname.startsWith('/prototype/') && !pathname.startsWith('/assets/')) {
      res.writeHead(404).end('Not found');
      return;
    }
    const relative = pathname === '/prototype/index.html'
      ? 'web/prototype/index.html'
      : pathname.startsWith('/prototype/')
        ? `web/prototype/${pathname.slice('/prototype/'.length)}`
        : pathname.slice(1);
    const target = path.resolve(ROOT, relative);
    const allowedRoots = [path.join(ROOT, 'web', 'prototype'), path.join(ROOT, 'assets')];
    const insideAllowed = allowedRoots.some((root) => target === root || target.startsWith(`${root}${path.sep}`));
    if (!insideAllowed || pathname.split('/').includes('..')) {
      res.writeHead(403).end('Forbidden');
      return;
    }
    const body = await readFile(target);
    res.writeHead(200, {
      'Content-Type': mime[path.extname(target)] || 'application/octet-stream',
      'Cache-Control': 'no-store',
      'X-Content-Type-Options': 'nosniff',
      'Content-Security-Policy': "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; media-src 'self' blob:; connect-src 'none'; form-action 'none'; frame-src 'none'; worker-src 'none'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
    });
    res.end(body);
  } catch (error) {
    res.writeHead(error.code === 'ENOENT' ? 404 : 500).end(error.code === 'ENOENT' ? 'Not found' : 'Server error');
  }
});
server.listen(port, '127.0.0.1', () => {
  console.log(`微光原型：http://127.0.0.1:${port}/prototype/`);
});
