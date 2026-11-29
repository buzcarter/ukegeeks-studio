/**
 * The Settings window (UkeGeeks Studio > Settings…, Cmd+,). Changes save at once, as
 * Mac settings windows do; the song list hears about them and lists the songs again.
 *
 * This page doesn't load menu.js: the menu's events (Save, Quit) are for the main
 * window, which asks about unsaved changes.
 */
import { getSettings, loadSettings, saveSettings } from './lib/app-settings.js';
import { errorMessage } from './lib/tauri.js';

const typeBoxes = [...document.querySelectorAll('input[name="songType"]')];
const reopenBox = document.getElementById('reopenLastSongbook');
const pdfBox = document.getElementById('pdfSongs');
const namingSelect = document.getElementById('fileNaming');
const renameBox = document.getElementById('renameWithTitle');
// Songsheet: each control's id is the editor option it sets
const sheetBoxes = ['hideChordEnclosures', 'singleColumn', 'sortAlphabetical', 'ignoreCommonChords']
  .map((id) => document.getElementById(id));
const commonChordsInput = document.getElementById('commonChords');
const paperSelect = document.getElementById('paper');
const typeProblem = document.getElementById('songTypeProblem');
const saveProblem = document.getElementById('saveProblem');

/** Each box stands for one or more extensions (its value, space-separated). */
const extensionsOf = (box) => box.value.split(' ');

function show(settings) {
  for (const box of typeBoxes) {
    box.checked = extensionsOf(box).some((ext) => settings.songExtensions.includes(ext));
  }
  reopenBox.checked = settings.reopenLastSongbook;
  pdfBox.checked = settings.pdfSongs;
  namingSelect.value = settings.fileNaming;
  renameBox.checked = settings.renameWithTitle;
  for (const box of sheetBoxes) box.checked = settings.songsheet[box.id];
  commonChordsInput.value = settings.songsheet.commonChords;
  commonChordsInput.disabled = !settings.songsheet.ignoreCommonChords;
  paperSelect.value = settings.songsheet.paper;
}

async function save() {
  const songExtensions = typeBoxes.filter((box) => box.checked).flatMap(extensionsOf);
  typeProblem.hidden = songExtensions.length > 0;
  if (!songExtensions.length) {
    show(getSettings()); // put the last box back
    return;
  }
  try {
    show(await saveSettings({
      ...getSettings(),
      songExtensions,
      reopenLastSongbook: reopenBox.checked,
      pdfSongs: pdfBox.checked,
      fileNaming: namingSelect.value,
      renameWithTitle: renameBox.checked,
      songsheet: {
        ...Object.fromEntries(sheetBoxes.map((box) => [box.id, box.checked])),
        commonChords: commonChordsInput.value,
        paper: paperSelect.value,
      },
    }));
    saveProblem.hidden = true;
  } catch (err) {
    console.error('[studio] settings_set:', err);
    saveProblem.textContent = `Couldn't save the settings. (${errorMessage(err)})`;
    saveProblem.hidden = false;
  }
}

// (the chord list saves when it's left or Return is pressed: its "change")
for (const input of [...typeBoxes, pdfBox, reopenBox, namingSelect, renameBox, ...sheetBoxes, commonChordsInput, paperSelect]) {
  input.addEventListener('change', save);
}
show(await loadSettings());
