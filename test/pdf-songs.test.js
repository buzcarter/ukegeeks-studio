/** Tests for web/js/lib/pdf-songs.js: PDF songs' titles from their file names (no Tauri needed). */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { isPdf, pdfTitle, pdfUri } from '../web/js/lib/pdf-songs.js';

test('isPdf: .pdf in any case', () => {
  assert.equal(isPdf('Ain\'t She Sweet - Milton Ager.pdf'), true);
  assert.equal(isPdf('LOUD.PDF'), true);
  assert.equal(isPdf('song.cpm'), false);
  assert.equal(isPdf('pdf.cpm'), false);
  assert.equal(isPdf(undefined), false);
});

test('pdfTitle reads "Title - Artist", as Settings names files', () => {
  assert.deepEqual(pdfTitle('Ain\'t She Sweet - Milton Ager.pdf', 'title-artist'), { title: 'Ain\'t She Sweet', artist: 'Milton Ager' });
  assert.deepEqual(pdfTitle('Milton Ager - Ain\'t She Sweet.pdf', 'artist-title'), { title: 'Ain\'t She Sweet', artist: 'Milton Ager' });
  assert.deepEqual(pdfTitle('Ain\'t She Sweet - Milton Ager.pdf', 'title'), { title: 'Ain\'t She Sweet - Milton Ager', artist: '' });
});

test('pdfTitle keeps the name\'s capitals, turns underscores to spaces and moves a leading "The"', () => {
  assert.deepEqual(pdfTitle('the_rose.pdf', 'title-artist'), { title: 'rose, the', artist: '' });
  assert.deepEqual(pdfTitle('The Rose - Bette Midler.PDF', 'title-artist'), { title: 'Rose, The', artist: 'Bette Midler' });
  assert.deepEqual(pdfTitle('AC-DC Medley.pdf', 'title-artist'), { title: 'AC-DC Medley', artist: '' });
});

test('pdfUri: the PDF window\'s page, with folder and file encoded', () => {
  assert.equal(pdfUri('/Songs/Beach Party', 'A & B.pdf'), 'pdf.html?folder=%2FSongs%2FBeach%20Party&song=A%20%26%20B.pdf');
});
