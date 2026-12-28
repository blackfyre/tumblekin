// Compares and edits indexed PNG sources from the command line. Only `palette` changes their palettes.
//   node tools/assets/pixels.mjs compare [commit]   pixels that differ from a commit, for each PNG under assets/
//   node tools/assets/pixels.mjs show <file> [x y w h]   palette numbers as text
//   node tools/assets/pixels.mjs palette <theme folder>  puts the colours of the reference colourway into each PNG
// For an edit, import `read` and `write`: read the current file, change numbers in `px`, write it back.
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { crc32, deflateSync, inflateSync } from 'node:zlib';

function chunks(bytes) {
  const all = [];
  for (let at = 8; at < bytes.length; ) {
    const size = bytes.readUInt32BE(at);
    all.push({
      type: bytes.toString('latin1', at + 4, at + 8),
      data: bytes.subarray(at + 8, at + 8 + size),
      whole: bytes.subarray(at, at + 12 + size),
    });
    at += 12 + size;
  }
  return all;
}

function paeth(a, b, c) {
  const p = a + b - c;
  const [x, y, z] = [a, b, c].map((v) => Math.abs(p - v));
  return x <= y && x <= z ? a : y <= z ? b : c;
}

/** Palette numbers of an 8-bit indexed PNG: `{ w, h, px, bytes }`. */
export function decode(bytes) {
  const all = chunks(bytes);
  const head = all[0].data;
  const [w, h] = [head.readUInt32BE(0), head.readUInt32BE(4)];
  if (head[8] !== 8 || head[9] !== 3 || head[12] !== 0) throw new Error('not an 8-bit indexed PNG without interlacing');
  const raw = inflateSync(Buffer.concat(all.filter((c) => c.type === 'IDAT').map((c) => c.data)));
  const px = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    const filter = raw[y * (w + 1)];
    for (let x = 0; x < w; x++) {
      const left = x ? px[y * w + x - 1] : 0;
      const up = y ? px[(y - 1) * w + x] : 0;
      const corner = x && y ? px[(y - 1) * w + x - 1] : 0;
      const guess = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][filter];
      px[y * w + x] = raw[y * (w + 1) + 1 + x] + guess;
    }
  }
  return { w, h, px, bytes };
}

function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type), data]);
  const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
  size.writeUInt32BE(data.length);
  sum.writeUInt32BE(crc32(body));
  return Buffer.concat([size, body, sum]);
}

/** The same file with the numbers in `px`. Every other chunk, such as the palette, stays as it is. */
export function encode({ w, h, px, bytes }) {
  const raw = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y++) raw.set(px.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  const body = chunk('IDAT', deflateSync(raw, { level: 9 }));
  const all = chunks(bytes);
  const first = all.findIndex((c) => c.type === 'IDAT');
  const kept = all.flatMap((c, i) => (i === first ? [body] : c.type === 'IDAT' ? [] : [c.whole]));
  return Buffer.concat([bytes.subarray(0, 8), ...kept]);
}

export const read = (file) => decode(readFileSync(file));
export const write = (file, picture) => writeFileSync(file, encode(picture));

/** The colours of the reference colourway of a theme, three bytes for each entry, as its PNG files hold them. */
function reference(theme) {
  const text = (name) => readFileSync(join(theme, name), 'utf8');
  const name = /^reference = "([^"]+)"/m.exec(text('theme.toml'))?.[1];
  if (!name) throw new Error(`${theme}: theme.toml names no reference colourway`);
  const files = [join(theme, 'colourways', `${name}.toml`), join(theme, '../../shared/reference.toml')];
  // Walker entries stand only in the reference of the shared art.
  const colours = new Map();
  for (const file of files) {
    for (const [, role, list] of readFileSync(file, 'utf8').matchAll(/^([a-z-]+) = \[([^\]]*)\]/gm)) {
      if (!colours.has(role)) colours.set(role, [...list.matchAll(/#([0-9a-f]{6})/gi)].map((m) => m[1]));
    }
  }
  const entries = [];
  for (const [, role, first, last] of text('palette.toml').matchAll(/\[\[role\]\]\s+name = "([^"]+)"\s+first = (\d+)\s+last = (\d+)/g)) {
    const own = colours.get(role) ?? [];
    if (own.length !== last - first + 1) throw new Error(`${role}: ${own.length} colours for entries ${first} to ${last}`);
    if (entries.length !== Number(first)) throw new Error(`${role}: starts at ${first}, but ${entries.length} entries come before it`);
    entries.push(...own);
  }
  return Buffer.from(entries.join(''), 'hex');
}

const palette = (bytes) => chunks(bytes).find((c) => c.type === 'PLTE')?.data ?? Buffer.alloc(0);

/** The same file with other colours. Fails if a pixel would lose its number. */
export function recolour(bytes, colours) {
  const old = decode(bytes);
  const beyond = old.px.find((n) => n * 3 >= colours.length);
  if (beyond !== undefined) throw new Error(`a pixel uses entry ${beyond}, which has no colour`);
  const kept = chunks(bytes).map((c) => (c.type === 'PLTE' ? chunk('PLTE', colours) : c.whole));
  const next = Buffer.concat([bytes.subarray(0, 8), ...kept]);
  if (Buffer.compare(decode(next).px, old.px) !== 0) throw new Error('a pixel would get another number');
  return next;
}

/** Puts the reference colours of a theme into all its PNG files, or into none of them. */
export function repalette(theme) {
  const colours = reference(theme);
  const names = readdirSync(join(theme, 'sources'), { recursive: true }).filter((n) => n.endsWith('.png'));
  const files = names.sort().map((n) => ({ name: join(theme, 'sources', n), bytes: readFileSync(join(theme, 'sources', n)) }));
  // Greyscale amounts have no palette.
  const indexed = files.filter((f) => f.bytes[25] === 3);
  // All files of a theme share one palette. One that differs may have its entries in another order.
  const votes = new Map();
  for (const f of indexed) {
    const key = palette(f.bytes).toString('hex');
    votes.set(key, (votes.get(key) ?? 0) + 1);
  }
  const common = [...votes].sort((a, b) => b[1] - a[1])[0]?.[0];
  const done = [];
  for (const { name, bytes } of indexed) {
    const own = palette(bytes);
    if (own.equals(colours)) continue;
    if (own.toString('hex') !== common) throw new Error(`${name}: its palette differs from the other files, nothing was written`);
    try {
      done.push([name, recolour(bytes, colours)]);
    } catch (error) {
      throw new Error(`${name}: ${error.message}, nothing was written`);
    }
  }
  for (const [name, bytes] of done) writeFileSync(name, bytes);
  return { changed: done.length, kept: indexed.length - done.length };
}

function compare(commit = 'HEAD') {
  const git = (...args) => execFileSync('git', args, { maxBuffer: 1 << 28 });
  const top = git('rev-parse', '--show-toplevel').toString().trim();
  const names = git('-C', top, 'diff', '--name-only', '--no-renames', '--diff-filter=M', '-z', commit, '--', 'assets/*.png');
  for (const name of names.toString().split('\0').filter(Boolean)) {
    let now, then;
    try {
      now = read(`${top}/${name}`);
      then = decode(git('-C', top, 'show', `${commit}:${name}`));
    } catch (error) {
      console.log(`not compared: ${name}: ${error.message}`);
      continue;
    }
    if (now.w !== then.w || now.h !== then.h) console.log(`size differs: ${name}`);
    else console.log(`${now.px.filter((n, i) => n !== then.px[i]).length} pixels differ: ${name}`);
  }
}

function show(file, x = 0, y = 0, w, h) {
  const art = read(file);
  const right = Math.min(art.w, x + (w ?? art.w));
  const bottom = Math.min(art.h, y + (h ?? art.h));
  for (let row = y; row < bottom; row++) {
    console.log(Array.from(art.px.subarray(row * art.w + x, row * art.w + right), (n) => String(n || '.').padStart(4)).join(''));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [command, first, ...rest] = process.argv.slice(2);
  if (command === 'compare') compare(first);
  else if (command === 'show' && first) show(first, ...rest.map(Number));
  else if (command === 'palette' && first) {
    try {
      const { changed, kept } = repalette(first);
      console.log(`${changed} files have new colours, ${kept} had them already. No pixel changed its number`);
    } catch (error) {
      console.error(error.message);
      process.exitCode = 1;
    }
  }
  else {
    console.error('usage: pixels.mjs compare [commit] | show <file> [x y w h] | palette <theme folder>');
    process.exitCode = 2;
  }
}
