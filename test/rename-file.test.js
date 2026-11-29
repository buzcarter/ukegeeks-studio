/** Tests for web/js/lib/rename-file.js: Rename File…'s names (no Tauri needed). */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { nameTaken, newFileName, splitFileName } from '../web/js/lib/rename-file.js';

test('splitFileName keeps the whole extension, .cpm.txt and .pdf included', () => {
  assert.deepEqual(splitFileName('Rose.cpm'), { base: 'Rose', ext: '.cpm' });
  assert.deepEqual(splitFileName('the_rose.cpm.txt'), { base: 'the_rose', ext: '.cpm.txt' });
  assert.deepEqual(splitFileName('Happiness Is Calling.PDF'), { base: 'Happiness Is Calling', ext: '.PDF' });
  assert.deepEqual(splitFileName('Rose (in G).chordpro'), { base: 'Rose (in G)', ext: '.chordpro' });
  assert.deepEqual(splitFileName('notes'), { base: 'notes', ext: '' });
});

test('newFileName cleans what file names can\'t hold and keeps the extension', () => {
  assert.equal(newFileName('Happiness Is Calling - Morphonics', '.pdf'), 'Happiness Is Calling - Morphonics.pdf');
  assert.equal(newFileName('  Rose / in G?  ', '.cpm'), 'Rose in G.cpm');
  assert.equal(newFileName(' :*? ', '.cpm'), '');
});

test('nameTaken: another file with the name, ignoring case; a change of case alone is fine', () => {
  const names = ['Rose.cpm', 'Rose (in G).cpm', 'Tulip.pdf'];
  assert.equal(nameTaken(names, 'Rose.cpm', 'rose (in g).cpm'), true);
  assert.equal(nameTaken(names, 'Rose.cpm', 'ROSE.cpm'), false);
  assert.equal(nameTaken(names, 'Rose.cpm', 'Rose in D.cpm'), false);
  assert.equal(nameTaken(names, 'Rose.cpm', 'tulip.pdf'), true);
});
