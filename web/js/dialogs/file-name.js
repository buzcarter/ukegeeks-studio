/**
 * The Rename File dialog (UGS-0060): right-click a song > Rename File…. The file's
 * name without its extension, which stays (a song stays the same type).
 */
import { makeDialog, showFormDialog } from './form-dialog.js';

/**
 * Shows the dialog. Resolves to what was typed (trimmed), or null if cancelled.
 * @param {{ base: string, ext: string, title: string }} options the name, its extension, and the song's title for the note
 */
export function askFileName({ base, ext, title }) {
  const dialog = makeDialog(`
    <form>
      <h2 class="woodBar">Rename File</h2>
      <div class="studioDialogBody woodChip">
      <p class="studioDialogNote">The file for <strong class="renameTitle"></strong></p>
      <label>File name <span class="fileNameRow"><input name="name" class="woodInput" required autocomplete="off" spellcheck="false" maxlength="120" /><span class="fileNameExt"></span></span></label>
      <p class="studioDialogHint">Only the file's name changes, not the song inside it.</p>
      <div class="studioDialogButtons">
        <button type="button" class="studioDialogCancel woodBtn">Cancel</button>
        <button class="studioDialogDefault woodBtn orange">Rename</button>
      </div>
      </div>
    </form>`);
  // set as text, not HTML: names can hold anything
  dialog.querySelector('.renameTitle').textContent = title;
  dialog.querySelector('.fileNameExt').textContent = ext;
  const nameEl = dialog.querySelector('form').elements.name;
  nameEl.value = base;
  const answered = showFormDialog(dialog, () => nameEl.value.trim() || null);
  nameEl.select();
  return answered;
}
