// Run with: node --test tools/assets/
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { decode, repalette } from './pixels.mjs';

const ASSETS = join(import.meta.dirname, '../../assets');
const FILES = ['terrain/diggable/00.png', 'terrain/edge-grown/00.png', 'scenery/mug/00.png', 'liquid/phase/00.png'];

/** A copy of Lantern Falls with a few of its files, whose earth has other colours. */
function copy(t) {
  const root = mkdtempSync(join(tmpdir(), 'pixels-'));
  t.after(() => rmSync(root, { recursive: true }));
  const theme = join(root, 'themes/lantern-falls');
  mkdirSync(join(root, 'shared'), { recursive: true });
  cpSync(join(ASSETS, 'shared/reference.toml'), join(root, 'shared/reference.toml'));
  for (const name of ['theme.toml', 'palette.toml', 'colourways/dusk.toml', ...FILES.map((f) => `sources/${f}`)]) {
    cpSync(join(ASSETS, 'themes/lantern-falls', name), join(theme, name));
  }
  const dusk = join(theme, 'colourways/dusk.toml');
  const text = readFileSync(dusk, 'utf8');
  const changed = text.replace(/^earth = .*$/m, `earth = [${Array(7).fill('"#123456"').join(', ')}]`);
  assert.notEqual(changed, text);
  writeFileSync(dusk, changed);
  return theme;
}

const bytes = (theme) => FILES.map((f) => readFileSync(join(theme, 'sources', f)));

test('new colours change no pixel number', (t) => {
  const theme = copy(t);
  const before = bytes(theme);
  assert.deepEqual(repalette(theme), { changed: 3, kept: 0 });
  const after = bytes(theme);
  for (const i of [0, 1, 2]) {
    assert.notDeepEqual(after[i], before[i]);
    assert.deepEqual(decode(after[i]).px, decode(before[i]).px);
    assert.ok(after[i].includes(Buffer.from('123456'.repeat(7), 'hex')));
  }
  assert.deepEqual(after[3], before[3], 'an amount has no palette');
  assert.deepEqual(repalette(theme), { changed: 0, kept: 3 });
});

test('a file with another order of entries is refused, and none is written', (t) => {
  const theme = copy(t);
  const file = join(theme, 'sources', FILES[2]);
  const shuffled = readFileSync(file);
  const at = shuffled.indexOf('PLTE') + 4;
  // The first two entries change places.
  shuffled.copyWithin(at + 3, at, at + 3);
  shuffled.fill(0xff, at, at + 3);
  writeFileSync(file, shuffled);
  const before = bytes(theme);
  assert.throws(() => repalette(theme), /mug.*its palette differs/);
  assert.deepEqual(bytes(theme), before);
});

test('an entry without a colour is refused', (t) => {
  const theme = copy(t);
  const list = join(theme, 'palette.toml');
  const text = readFileSync(list, 'utf8');
  // Without its last roles the palette ends before the stones and the timber of the mug.
  writeFileSync(list, text.slice(0, text.indexOf('[[role]]\nname = "earth"')));
  assert.throws(() => repalette(theme), /has no colour, nothing was written/);
});
