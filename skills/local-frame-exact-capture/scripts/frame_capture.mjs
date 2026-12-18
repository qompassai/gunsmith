#!/usr/bin/env node
// frame_capture.mjs — frame-exact capture of a web surface via a virtual clock.
//
// Zero npm dependencies: Node >= 22 global WebSocket drives the Chrome
// DevTools Protocol (CDP) against chrome-headless-shell directly.
//
// Modes:
//   virtual (default): injects a virtual clock BEFORE any page script runs
//     (Page.addScriptToEvaluateOnNewDocument). performance.now, Date.now,
//     requestAnimationFrame and timers are driven by the virtual clock.
//     The driver steps exactly 1/fps per frame; after each step it waits for
//     the page ready flag (window.__frameReady) and captures one PNG.
//     Frame k therefore shows virtual time exactly k/fps seconds.
//   wall: no injection; screenshots in a tight loop for frames/fps seconds.
//     This is the positive control — the manual workflow the tool replaces.
//
// The target page is served by a built-in static server with correct HTTP
// Range handling (206 Partial Content) — a Range-ignoring server silently
// breaks media loading/seeking (see references/virtual-clock-frame-capture.md).
//
// Usage:
//   node frame_capture.mjs --page <file-or-url> --frames N --out DIR
//                          [--fps 60] [--mode virtual|wall]
//                          [--width 800] [--height 600]
//                          [--compare-dir DIR] [--chrome PATH]

import { spawn, execFile } from 'node:child_process';
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';

const DEFAULT_CHROME = path.join(
  os.homedir(),
  '.cache/ms-playwright/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell',
);

function parseArgs(argv) {
  const args = { fps: 60, mode: 'virtual', width: 800, height: 600, chrome: DEFAULT_CHROME };
  for (let i = 2; i < argv.length; i++) {
    const a = argv[i];
    const next = () => {
      if (i + 1 >= argv.length) throw new Error(`missing value for ${a}`);
      return argv[++i];
    };
    switch (a) {
      case '--page': args.page = next(); break;
      case '--frames': args.frames = parseInt(next(), 10); break;
      case '--out': args.out = next(); break;
      case '--fps': args.fps = parseInt(next(), 10); break;
      case '--mode': args.mode = next(); break;
      case '--width': args.width = parseInt(next(), 10); break;
      case '--height': args.height = parseInt(next(), 10); break;
      case '--compare-dir': args.compareDir = next(); break;
      case '--chrome': args.chrome = next(); break;
      default: throw new Error(`unknown argument: ${a}`);
    }
  }
  if (!args.page) throw new Error('--page is required');
  if (!args.out) throw new Error('--out is required');
  if (!Number.isInteger(args.frames) || args.frames <= 0) throw new Error('--frames must be a positive integer');
  if (!(args.fps > 0)) throw new Error('--fps must be positive');
  if (args.mode !== 'virtual' && args.mode !== 'wall') throw new Error('--mode must be virtual|wall');
  return args;
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function withTimeout(promise, ms, label) {
  return Promise.race([
    promise,
    sleep(ms).then(() => { throw new Error(`timeout after ${ms} ms: ${label}`); }),
  ]);
}

// ---------------------------------------------------------------------------
// Range-capable static server
// ---------------------------------------------------------------------------

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.gif': 'image/gif',
  '.svg': 'image/svg+xml',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.mp3': 'audio/mpeg',
  '.wav': 'audio/wav',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
};

export function startStaticServer(root) {
  const server = http.createServer((req, res) => {
    try {
      const urlPath = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
      let filePath = path.resolve(root, '.' + urlPath);
      if (!filePath.startsWith(root)) { res.writeHead(403); res.end(); return; }
      if (fs.existsSync(filePath) && fs.statSync(filePath).isDirectory()) {
        filePath = path.join(filePath, 'index.html');
      }
      if (!fs.existsSync(filePath)) { res.writeHead(404); res.end('not found'); return; }
      const data = fs.readFileSync(filePath);
      const type = MIME[path.extname(filePath).toLowerCase()] || 'application/octet-stream';
      const range = req.headers.range;
      if (range) {
        const m = /^bytes=(\d*)-(\d*)$/.exec(range.trim());
        if (m) {
          let start = m[1] === '' ? 0 : parseInt(m[1], 10);
          let end = m[2] === '' ? data.length - 1 : parseInt(m[2], 10);
          if (m[1] === '' && m[2] !== '') { // suffix range: last N bytes
            start = Math.max(0, data.length - parseInt(m[2], 10));
            end = data.length - 1;
          }
          if (start > end || start >= data.length) {
            res.writeHead(416, { 'Content-Range': `bytes */${data.length}` });
            res.end();
            return;
          }
          end = Math.min(end, data.length - 1);
          res.writeHead(206, {
            'Content-Type': type,
            'Content-Range': `bytes ${start}-${end}/${data.length}`,
            'Accept-Ranges': 'bytes',
            'Content-Length': end - start + 1,
          });
          res.end(data.subarray(start, end + 1));
          return;
        }
      }
      res.writeHead(200, {
        'Content-Type': type,
        'Accept-Ranges': 'bytes',
        'Content-Length': data.length,
      });
      res.end(data);
    } catch (err) {
      res.writeHead(500); res.end(String(err));
    }
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => resolve(server));
  });
}

// ---------------------------------------------------------------------------
// Minimal CDP client over the browser-level WebSocket (flatten sessions)
// ---------------------------------------------------------------------------

class Cdp {
  constructor(ws) {
    this.ws = ws;
    this.seq = 0;
    this.pending = new Map();
    this.eventWaiters = [];
    ws.addEventListener('message', (ev) => {
      let msg;
      try { msg = JSON.parse(ev.data); } catch { return; }
      if (msg.id !== undefined && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(`${msg.error.message} (${msg.error.code})`));
        else resolve(msg.result || {});
        return;
      }
      if (msg.method) {
        this.eventWaiters = this.eventWaiters.filter((w) => {
          if (w.method === msg.method && (w.sessionId === undefined || w.sessionId === msg.sessionId)) {
            w.resolve(msg.params || {});
            return false;
          }
          return true;
        });
      }
    });
  }

  send(method, params = {}, sessionId = undefined, timeoutMs = 20000) {
    const id = ++this.seq;
    const payload = { id, method, params };
    if (sessionId) payload.sessionId = sessionId;
    const p = new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
    this.ws.send(JSON.stringify(payload));
    return withTimeout(p, timeoutMs, `CDP ${method}`);
  }

  waitEvent(method, sessionId = undefined, timeoutMs = 20000) {
    const p = new Promise((resolve) => this.eventWaiters.push({ method, sessionId, resolve }));
    return withTimeout(p, timeoutMs, `CDP event ${method}`);
  }
}

async function launchChrome(chromePath, width, height) {
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fec-profile-'));
  const proc = spawn(chromePath, [
    '--remote-debugging-port=0',
    '--no-sandbox',
    '--disable-gpu',
    '--hide-scrollbars',
    '--force-device-scale-factor=1',
    `--window-size=${width},${height}`,
    `--user-data-dir=${userDataDir}`,
    'about:blank',
  ], { stdio: ['ignore', 'pipe', 'pipe'] });

  const wsUrl = await new Promise((resolve, reject) => {
    let buf = '';
    const timer = setTimeout(() => reject(new Error('chrome did not print a DevTools endpoint within 20 s')), 20000);
    proc.stderr.on('data', (chunk) => {
      buf += chunk.toString();
      const m = /DevTools listening on (ws:\/\/\S+)/.exec(buf);
      if (m) { clearTimeout(timer); resolve(m[1]); }
    });
    proc.once('exit', (code) => { clearTimeout(timer); reject(new Error(`chrome exited early (code ${code}): ${buf.slice(-500)}`)); });
  });
  return { proc, wsUrl, userDataDir };
}

async function connectCdp(wsUrl) {
  const ws = new WebSocket(wsUrl);
  await withTimeout(
    new Promise((resolve, reject) => {
      ws.addEventListener('open', resolve, { once: true });
      ws.addEventListener('error', reject, { once: true });
    }),
    15000, 'WebSocket connect',
  );
  return new Cdp(ws);
}

// ---------------------------------------------------------------------------
// Virtual clock source — injected before any page script runs.
// Time is kept as an integer step count; now = steps * (1000/fps), so the
// page observes exact k/fps timestamps with no accumulation drift.
// ---------------------------------------------------------------------------

function virtualClockSource(fps) {
  return `
(() => {
  if (window.__vc) return;
  const FPS = ${fps};
  const DT = 1000 / FPS;
  let steps = 0;
  const nowMs = () => steps * DT;
  const epochBase = Date.now();
  let rafQueue = [];
  let rafSeq = 1;
  const timers = new Map();
  let timerSeq = 1;
  const realSetTimeout = window.setTimeout.bind(window);
  const realSetInterval = window.setInterval.bind(window);

  performance.now = () => nowMs();
  Date.now = () => epochBase + Math.floor(nowMs());

  window.requestAnimationFrame = (cb) => {
    const id = rafSeq++;
    rafQueue.push({ id, cb });
    return id;
  };
  window.cancelAnimationFrame = (id) => {
    rafQueue = rafQueue.filter((r) => r.id !== id);
  };

  function addTimer(cb, delay, isInterval, args) {
    const id = timerSeq++;
    const d = Math.max(0, Number(delay) || 0);
    timers.set(id, { id, cb, due: nowMs() + d, interval: isInterval ? d : 0, args });
    return id;
  }
  window.setTimeout = (cb, delay = 0, ...args) =>
    typeof cb === 'function' ? addTimer(cb, delay, false, args) : realSetTimeout(cb, delay, ...args);
  window.setInterval = (cb, delay = 0, ...args) =>
    typeof cb === 'function' ? addTimer(cb, delay, true, args) : realSetInterval(cb, delay, ...args);
  window.clearTimeout = (id) => { timers.delete(id); };
  window.clearInterval = (id) => { timers.delete(id); };

  function fireTimers() {
    for (let guard = 0; guard < 100000; guard++) {
      let next = null;
      for (const t of timers.values()) {
        if (t.due <= nowMs() && (!next || t.due < next.due)) next = t;
      }
      if (!next) break;
      if (next.interval > 0) next.due = nowMs() + next.interval;
      else timers.delete(next.id);
      next.cb(...next.args);
    }
  }

  function tick() {
    fireTimers();
    const q = rafQueue;
    rafQueue = [];
    for (const r of q) r.cb(nowMs());
    // Auto-ready: a rAF render happened during this tick. A page may also
    // set window.__frameReady = true itself after its own render.
    if (q.length > 0) window.__frameReady = true;
  }

  function step(n = 1) {
    for (let i = 0; i < n; i++) { steps += 1; tick(); }
    return nowMs();
  }

  window.__frameReady = false;
  window.__vc = {
    now: () => nowMs(),
    timeSeconds: () => nowMs() / 1000,
    step,
    tick,
    fps: FPS,
    get steps() { return steps; },
    get pendingRaf() { return rafQueue.length; },
  };
})();
`;
}

// Client snippet for pages that manage their own ready flag: documented in
// references/virtual-clock-frame-capture.md. The clock's auto-ready (above)
// covers pages that render inside requestAnimationFrame callbacks.

// ---------------------------------------------------------------------------
// Capture driver
// ---------------------------------------------------------------------------

async function evaluate(cdp, sessionId, expression) {
  const res = await cdp.send('Runtime.evaluate', {
    expression, returnByValue: true, awaitPromise: true,
  }, sessionId);
  if (res.exceptionDetails) {
    throw new Error(`page evaluate failed: ${res.exceptionDetails.text} ${JSON.stringify(res.exceptionDetails.exception?.description || '')}`);
  }
  return res.result?.value;
}

async function waitReady(cdp, sessionId, timeoutMs = 8000) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const ready = await evaluate(cdp, sessionId, 'window.__frameReady === true');
    if (ready) return;
    if (Date.now() > deadline) throw new Error(`ready flag not set within ${timeoutMs} ms`);
    await sleep(5);
  }
}

async function captureFrame(cdp, sessionId, filePath) {
  const res = await cdp.send('Page.captureScreenshot', { format: 'png', fromSurface: true }, sessionId, 20000);
  const buf = Buffer.from(res.data, 'base64');
  fs.writeFileSync(filePath, buf);
  return crypto.createHash('sha256').update(buf).digest('hex');
}

async function main() {
  const args = parseArgs(process.argv);
  fs.mkdirSync(args.out, { recursive: true });

  // Resolve the page: URL passes through; a file is served from its directory.
  let pageUrl = args.page;
  let server = null;
  if (!/^https?:\/\//i.test(args.page)) {
    const file = path.resolve(args.page);
    if (!fs.existsSync(file)) throw new Error(`page file not found: ${file}`);
    const root = path.dirname(file);
    server = await startStaticServer(root);
    pageUrl = `http://127.0.0.1:${server.address().port}/${encodeURIComponent(path.basename(file))}`;
  }

  const { proc, wsUrl, userDataDir } = await launchChrome(args.chrome, args.width, args.height);
  const frames = [];
  try {
    const cdp = await connectCdp(wsUrl);
    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    await cdp.send('Page.enable', {}, sessionId);
    await cdp.send('Runtime.enable', {}, sessionId);
    await cdp.send('Emulation.setDeviceMetricsOverride', {
      width: args.width, height: args.height, deviceScaleFactor: 1, mobile: false,
    }, sessionId);

    if (args.mode === 'virtual') {
      await cdp.send('Page.addScriptToEvaluateOnNewDocument', {
        source: virtualClockSource(args.fps),
      }, sessionId);
    }

    const loaded = cdp.waitEvent('Page.loadEventFired', sessionId, 30000);
    await cdp.send('Page.navigate', { url: pageUrl }, sessionId);
    await loaded;

    if (args.mode === 'virtual') {
      const hasVc = await evaluate(cdp, sessionId, 'typeof window.__vc === "object"');
      if (!hasVc) throw new Error('virtual clock was not installed (window.__vc missing)');
      for (let k = 0; k < args.frames; k++) {
        const wallStart = Date.now();
        if (k === 0) {
          // Frame 0: fire pending timers/rAF at virtual t = 0 without advancing.
          await evaluate(cdp, sessionId, '(() => { window.__frameReady = false; window.__vc.tick(); return true; })()');
        } else {
          await evaluate(cdp, sessionId, '(() => { window.__frameReady = false; window.__vc.step(1); return true; })()');
        }
        await waitReady(cdp, sessionId);
        const pageNowMs = await evaluate(cdp, sessionId, 'window.__vc.now()');
        const file = `frame-${String(k).padStart(4, '0')}.png`;
        const sha256 = await captureFrame(cdp, sessionId, path.join(args.out, file));
        frames.push({
          index: k,
          file,
          virtualSeconds: k / args.fps,
          virtualNumerator: k,
          virtualDenominator: args.fps,
          pageNowMs,
          wallMs: wallStart,
          sha256,
        });
      }
    } else {
      // Wall-clock control: no clock injection; screenshot in a tight loop
      // for the same nominal duration (frames/fps seconds).
      const durationMs = (args.frames / args.fps) * 1000;
      const t0 = Date.now();
      let k = 0;
      while (Date.now() - t0 < durationMs) {
        const wallStart = Date.now();
        const file = `frame-${String(k).padStart(4, '0')}.png`;
        const sha256 = await captureFrame(cdp, sessionId, path.join(args.out, file));
        frames.push({ index: k, file, virtualSeconds: null, wallMs: wallStart, sha256 });
        k++;
      }
    }
    cdp.ws.close();
  } finally {
    proc.kill('SIGKILL');
    if (server) server.close();
    fs.rmSync(userDataDir, { recursive: true, force: true });
  }

  // Inter-frame wall intervals (meaningful for the wall-clock control).
  const intervals = [];
  for (let i = 1; i < frames.length; i++) intervals.push(frames[i].wallMs - frames[i - 1].wallMs);
  let intervalStatsMs = null;
  if (intervals.length > 0) {
    const mean = intervals.reduce((a, b) => a + b, 0) / intervals.length;
    const variance = intervals.reduce((a, b) => a + (b - mean) ** 2, 0) / intervals.length;
    intervalStatsMs = {
      count: intervals.length,
      min: Math.min(...intervals),
      max: Math.max(...intervals),
      mean,
      stddev: Math.sqrt(variance),
    };
  }

  const manifest = {
    tool: 'local-frame-exact-capture/scripts/frame_capture.mjs',
    page: args.page,
    pageUrl,
    mode: args.mode,
    fps: args.fps,
    width: args.width,
    height: args.height,
    requestedFrames: args.frames,
    capturedFrames: frames.length,
    intervalStatsMs,
    frames,
  };
  fs.writeFileSync(path.join(args.out, 'capture-manifest.json'), JSON.stringify(manifest, null, 2) + '\n');

  if (args.compareDir) {
    const sheet = path.join(args.out, 'comparison.png');
    await new Promise((resolve, reject) => {
      execFile('python3', [
        path.join(path.dirname(new URL(import.meta.url).pathname), 'compare_sheet.py'),
        '--a', args.compareDir, '--b', args.out, '--out', sheet,
        '--label-a', 'source', '--label-b', 'captured',
      ], (err, stdout, stderr) => (err ? reject(new Error(`compare_sheet failed: ${stderr || err.message}`)) : resolve(stdout)));
    });
    manifest.comparisonSheet = sheet;
    fs.writeFileSync(path.join(args.out, 'capture-manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
  }

  console.log(JSON.stringify({
    mode: manifest.mode,
    capturedFrames: manifest.capturedFrames,
    out: args.out,
    intervalStatsMs,
  }));
}

import { pathToFileURL } from 'node:url';

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  main().catch((err) => {
    console.error(`frame_capture: ${err.message}`);
    process.exit(1);
  });
}
