/**
 * PDF songs (UGS-0056): songbooks can hold PDF songsheets beside their ChordPro songs.
 * They're listed, searched by title and artist (from the file name), starred and
 * opened in a window of their own (pdf.html), shown as they are: no editing,
 * transposing or Songsheet options. Settings > Song files turns them off.
 */
import { getSettings } from './app-settings.js';
import { openSongbook } from './songbook.js';
import { fixLeadingArticle } from './songs.js';

export const PDF_EXTENSION = '.pdf';

/** Is this a PDF song's file name? */
export const isPdf = (filename) => typeof filename === 'string' && filename.toLowerCase().endsWith(PDF_EXTENSION);

/**
 * A PDF's title and artist from its file name, read the way Settings names song files:
 * "Title - Artist.pdf" (the default, and the Songbook's), "Artist - Title.pdf" or "Title.pdf".
 */
export function pdfTitle(filename, naming = getSettings().fileNaming) {
  // underscores for spaces ("ain_t_she_sweet.pdf"); the name's own capitals are kept
  const base = filename.slice(0, filename.length - PDF_EXTENSION.length).replace(/_+/g, ' ').trim();
  const dash = base.indexOf(' - ');
  if (dash < 0 || naming === 'title') return { title: fixLeadingArticle(base), artist: '' };
  const first = base.slice(0, dash).trim();
  const second = base.slice(dash + 3).trim();
  const [title, artist] = naming === 'artist-title' ? [second, first] : [first, second];
  return { title: fixLeadingArticle(title), artist };
}

/**
 * A songbook's PDF songs: [{ filename, title, artist }], or none when Settings has
 * them off. A folder that can't be read has none.
 */
export async function pdfSongs(folder) {
  if (!getSettings().pdfSongs) return [];
  const names = await openSongbook(folder, [PDF_EXTENSION]).listFilenames().catch(() => []);
  return names.map((filename) => ({ filename, ...pdfTitle(filename) }));
}

/** The page that shows a songbook's PDF song */
export const pdfUri = (folder, filename) => `pdf.html?folder=${encodeURIComponent(folder)}&song=${encodeURIComponent(filename)}`;
