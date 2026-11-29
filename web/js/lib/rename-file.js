/**
 * Renaming a song's file (UGS-0060), the player's own doing: Studio never renames a
 * file itself (DECISIONS.md, "Only the player renames song files"). Plain functions,
 * so they can be tested without Tauri; list.js does the renaming.
 */
import { ALL_EXTENSIONS, TXT_SONG_EXTENSION } from './app-settings.js';
import { PDF_EXTENSION } from './pdf-songs.js';
import { scrubForFilename } from './songs.js';

/** Every extension a song file can have, longest first, so ".cpm.txt" wins over ".txt" */
const SONG_FILE_EXTENSIONS = [...ALL_EXTENSIONS, TXT_SONG_EXTENSION, PDF_EXTENSION]
  .sort((a, b) => b.length - a.length);

/**
 * A song file's name in two: { base, ext }. The extension is kept when renaming, so
 * a song stays the same type ("Rose.cpm.txt" is "Rose" + ".cpm.txt").
 */
export function splitFileName(filename) {
  const lower = filename.toLowerCase();
  const ext = SONG_FILE_EXTENSIONS.find((e) => lower.length > e.length && lower.endsWith(e)) || '';
  return { base: filename.slice(0, filename.length - ext.length), ext: filename.slice(filename.length - ext.length) };
}

/**
 * The new file name for what the player typed: cleaned of what file names can't hold
 * (/ \ : * ? " < > |), the old extension kept. '' when nothing usable is left.
 */
export function newFileName(typed, ext) {
  const base = scrubForFilename(typed);
  return base ? `${base}${ext}` : '';
}

const sameName = (a, b) => a.normalize('NFC').toLowerCase() === b.normalize('NFC').toLowerCase();

/**
 * Is newName taken by another file in the folder? Names are compared ignoring case (as
 * macOS and Windows do), so a change of case alone is the same file, and allowed.
 * @param {string[]} names the folder's file names
 */
export function nameTaken(names, oldName, newName) {
  if (sameName(oldName, newName)) return false;
  return names.some((name) => sameName(name, newName));
}
