/**
 * A PDF song's window (pdf.html?folder=…&song=…, UGS-0056). Songbooks can hold PDF
 * songsheets beside their ChordPro songs; this shows one as it is, in the web view's
 * own PDF viewer (WebKit's on a Mac, Edge's on Windows). The bar stars it, shows its
 * songbook, and opens it in the system's PDF app, which is also where File > Print…
 * goes. Nothing here edits it.
 *
 * The file is read through the fs plugin (the songbook's folder is in its scope) and
 * shown from a blob: URL, so it needs no other file access. Android's web view has no
 * PDF viewer: pdf.js is the later step (UGS-0057).
 */
import { getFavorites, isStarred, onFavoritesChanged, showStar, starIsOn, starSong } from './lib/favorites.js';
import { getLibrary, songbookName } from './lib/library.js';
import { onMenu } from './lib/menu.js';
import { pdfTitle } from './lib/pdf-songs.js';
import { loadSettings } from './lib/app-settings.js';
import { openSongbook } from './lib/songbook.js';
import { errorMessage, invoke, tauri } from './lib/tauri.js';

const params = new URLSearchParams(location.search);
const folder = params.get('folder') || '';
const filename = params.get('song') || '';

const view = document.getElementById('pdfView');
const status = document.getElementById('pdfStatus');
const star = document.getElementById('pdfStar');

function showProblem(message) {
  status.textContent = message;
  status.classList.add('isError');
}

const openInApp = () => invoke('library_open_pdf', { folder, filename })
  .catch((err) => showProblem(`Couldn't open it in your PDF app. (${errorMessage(err)})`));

// File > Print…: the PDF app prints it as it is (the web view's viewer can't be relied on to)
onMenu('print', openInApp);
document.getElementById('pdfOpenApp').addEventListener('click', openInApp);
document.getElementById('pdfSongbook').addEventListener('click', () => invoke('show_songbook', { folder }));

star.addEventListener('click', async () => {
  try {
    await starSong(folder, filename, !starIsOn(star));
  } catch (err) {
    console.error('[studio] favorites_star:', err);
  }
});
onFavoritesChanged((favorites) => showStar(star, isStarred(favorites, folder, filename)));

async function main() {
  await loadSettings(); // how file names read: "Title - Artist"
  const { title, artist } = pdfTitle(filename);
  const library = await getLibrary();
  const place = songbookName(library, folder);
  const shown = `${title}${artist ? ` - ${artist}` : ''}${place ? ` (${place})` : ''}`;
  document.getElementById('pdfTitle').textContent = title;
  document.title = `${shown} · UkeGeeks Studio`;
  tauri().window.getCurrentWindow().setTitle(shown).catch((err) => console.warn('[studio] setTitle:', err));
  showStar(star, isStarred(await getFavorites(), folder, filename));

  let path;
  let bytes;
  try {
    path = openSongbook(folder).pathFor(filename);
    invoke('song_window_path', { path }).catch((err) => console.warn('[studio] song_window_path:', err));
    bytes = await tauri().fs.readFile(path);
  } catch (err) {
    console.error(`[studio] reading ${filename}:`, err);
    showProblem(`Can't open "${filename}". (${errorMessage(err)})`);
    return;
  }
  const frame = document.createElement('iframe');
  frame.title = title;
  frame.src = URL.createObjectURL(new Blob([bytes], { type: 'application/pdf' }));
  view.replaceChildren(frame);
}

main();
