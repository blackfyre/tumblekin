// Compares and edits indexed PNG sources from the command line, without changing their palettes.
//   node tools/assets/pixels.mjs compare [commit]   pixels that differ from a commit, for each PNG under assets/
//   node tools/assets/pixels.mjs show <file> [x y w h]   palette numbers as text
// For an edit, import `read` and `write`: read the current file, change numbers in `px`, write it back.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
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

/** The same file with the numbers in `px`. Every other chunk, such as the palette, stays as it is. */
export function encode({ w, h, px, bytes }) {
  const raw = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y++) raw.set(px.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  const body = Buffer.concat([Buffer.from('IDAT'), deflateSync(raw, { level: 9 })]);
  const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
  size.writeUInt32BE(body.length - 4);
  sum.writeUInt32BE(crc32(body));
  const all = chunks(bytes);
  const first = all.findIndex((c) => c.type === 'IDAT');
  const kept = all.flatMap((c, i) => (i === first ? [size, body, sum] : c.type === 'IDAT' ? [] : [c.whole]));
  return Buffer.concat([bytes.subarray(0, 8), ...kept]);
}

export const read = (file) => decode(readFileSync(file));
export const write = (file, picture) => writeFileSync(file, encode(picture));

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
  else {
    console.error('usage: pixels.mjs compare [commit] | show <file> [x y w h]');
    process.exitCode = 2;
  }
}
