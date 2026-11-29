# Decisions: what we were thinking

Why the app is the way it is, so later work doesn't undo it by accident. Newest first. The plan itself is in [ROADMAP.md](ROADMAP.md).

## Only the player renames song files (2026-11-29, UGS-0059)

Saving a song no longer renames its file when its title or artist changed, and the setting for it ("Rename a song's file when its title or artist changes") is gone. A song's file keeps the name it has until the player renames it.

**Why:** the owner: a songbook may hold several versions of one song, in different keys or arrangements, under names of their own; Studio can't tell what a name is for, so it shouldn't change one. (This replaces "File names follow song titles", 2026-11-06, below: its "Name song files" setting still names new songs.)

**How:** `write()` in `web/js/editor.js` always writes to the file as opened. Renaming is the player's: right-click a song > Rename File… (UGS-0060), which renames the file in place (`fs.rename`), keeps its extension, refuses another file's name and moves its star. `SongRepository.updateAs()` is kept, unused for now. An old `settings.json` with `renameWithTitle` loads as before; the key is dropped.

## Studio and the editor: hooks only (2026-11-28, UGS-0053)

Studio changes what the Song-a-Matic editor does only through its host API: `mount()`'s options and the functions it returns, all opt-in, so the Songbook and ukegeeks.org see no change. No CSS that hides the editor's parts, no reaching into its markup, no firing its internal `ugs:option` events, no writing to `ugsEditorPlus.options` or `ukeGeeks.settings` directly. When Studio needs something new, the editor gets a small additive hook first (a minor release), then Studio uses it.

**Why:** an iPad and an Android version are coming. Those apps will mount the same editor with different choices (a touch toolbar may need items a Mac hides, and there's no menu bar to take them over). A choice made in `mount()` is one line per platform; a CSS or DOM workaround would have to be found and undone. The owner asked for this after a change to the editor's own toolbar (UGS-0039) had to be reverted.

**Settings belong to the app.** Options that are about the player, not the song (page width, brackets, columns, diagram order, common chords) live in Settings (`settings.json`, `songsheet`), named as the editor names them, so they pass to `mount()` and `setOptions()` unchanged. Settings is a web page, so the iPad and Android apps can show the same page (from a gear button rather than Cmd+,). What's about one song (Transpose) stays in the toolbar. Appearance (font size, diagram size, theme) could move the same way later.

**What Studio uses, and what it means away from the desktop.** Check here before using a new hook, and add it when you do.

| Hook | Since | What Studio does with it | iPad / Android |
|---|---|---|---|
| `mount(container, { song })`, `getSong()`, `setSong(text, { render })` | 2.0.0 | Shows a song; the Edit window's text goes back with `setSong()` (UGS-0034, UGS-0039) | The same, though an iPad may edit in a panel rather than a second window |
| `save` option, `editor.save()` | 2.0.0 | Writes the file; Cmd+S and Quit's "Save" call `save()` | The same; Save becomes a toolbar button |
| `onChange` | 2.0.0 | The title's "Edited", and the Edit window follows | The same |
| `editMenu`, `setEditMenu()`, `openChordBuilder()` | 2.0.0 | The toolbar's Edit button is Studio's menu: Edit Song, Define Chords, Open Songbook, Favorite (UGS-0039) | Keep: it's the touch way into those commands |
| `ugsEditorPlus.aceHelpHtml` (read only) | 2.0.0 | The Edit window's "?" help | Not needed if editing stays in the editor's own Fullscreen |
| Songsheet options on `mount()`, `editor.setOptions()` | 2.1.0 | Settings > Songsheet, applied when a song opens and to open songs when Settings change (UGS-0053) | The same |
| `toolbar: { options: false, help: false }` | 2.1.0 | No Options button (those settings are in Settings) and no "?" (its User Guide, Chord Finder and Reverse Chord Lookup are in the Help menu) (UGS-0053) | Decide per platform. With no menu bar, keep the "?" (or give Studio a help button). Since 2.2.0 the remaining menus open under their own buttons, whichever items are left out |
| `toolbar: { logo: false }` | 2.2.0 | No "Uke Geeks Song-a-Matic" title at the toolbar's right: the window is Studio's (UGS-0054) | The same |

**What Studio leans on that isn't a hook,** so a new editor version can break it quietly: `wood.css`, `dialog.css` and `edit-window.css` borrow the editor's look (its sprite image, `.ugsEditor-key`, `.ugsEditor-aceHelp`), and `editor.html` loads the editor's and Song Formatter's CSS by path from `web/vendor/`. Look at the Settings page, dialogs and the Edit window after each editor update.

This partly replaces "The editor keeps its own controls" (2026-11-06, below): the editor still keeps its controls, but a host can now leave some out and offer them itself.

## The Library and song windows (2026-11-07)

The owner's user stories, which turned task 0013 ("more than one songbook at once") into a new shape for the app:

- As a player I want to be able to add multiple directories to my "Library" so I may view or print each directory, "Songbook", individually. (Task 0013.)
- As a player I want to be able to have more than one song open at a time so I may compare and copy & paste between songs. (Task 0016.)
- As a player I sometimes want to open a single song that lives outside my Library folders. (Already there, task 0008; task 0016 opens it in its own window.)
- As a player I want to quickly find my favorite songs that span songbooks so I may practice songs in any order. (Task 0018.)
- As a player I want to be able to search by song title, artist, or song content so I may quickly play any song. (Task 0017.)
- As a first time user I want a first time/start-up window/tour so that I can confidently maximize my usage of UGStudio. (Task 0019, after the Library, search and Favorites, so the tour shows the app as it will be.)

### Song windows come first

Every later piece (the Library's sidebar, search results, Favorites) ends in "open this song". So songs open in their own windows first, and the rest is built on that, rather than on the main window switching between the list and the editor.

Windows, not tabs or a split view: the editor finds its parts by id, so it's one song per page. A window per song keeps that true and needs no change to `@ukegeeks/song-editor` (whose TypeScript conversion is someone else's work now). Copy and paste between windows just works.

### The Library (task 0013)

Agreed with the owner on 2026-11-07:

- **The main window is the Library:** a sidebar of songbooks, the selected one's songs beside it. Songs open in their own windows.
- **Add Songbook to Library…** (Shift+Cmd+O, or the header's Add Songbook…) replaces Open Songbook…. A songbook stays until it's removed (right-click > Remove from Library, after asking), which never touches the folder.
- **One folder is one songbook.** Subfolders aren't scanned; add one to make it a songbook of its own.
- **Open Recent lists songs only.** The first time, the Library starts from Open Recent's songbooks. The setting "Open the last songbook" became "Select the songbook I used last".
- **Kept in `library.json`,** like recent.json: the folders are allowed again at launch, only folders the Open dialog already allowed can be added, and removing one ends its access at the next launch. A songbook whose folder is gone stays listed (a drive may just be unplugged); choosing it says the folder can't be read.
- **The sidebar sorts by name;** two songbooks with the same name show their parent folder's name too.
- **Songbooks have names** (task 0021, the owner's ask): folders are often just "songs" or "cpm". Adding a folder asks for a name, suggesting the folder's, or the parent folder's when the folder's is a plain one ("songs", "cpm", "music", …) or another songbook has it. Right-click > Rename… or a double-click renames the songbook, never the folder. `library.json` keeps `{ folder, name }`; plain folder entries from before still read.
- **Printing a whole songbook** (one PDF) is still Phase 4. Each song prints from its window.
- **Staying open on a Mac with no windows** is task 0020, its own PR.

### Favorites (task 0018)

Agreed with the owner on 2026-11-07 ("quickly find my favorite songs that span songbooks so I may practice songs in any order"): a star and one Favorites list now, set lists later.

- **A ☆ on every song** (songbook list, search results, a song window's corner bar) stars it. **Favorites,** at the top of the sidebar, lists the starred songs of every songbook, sorted by title, each with its songbook.
- **Kept as lists** in `favorites.json` (`{ lists: [{ id, name, songs: [{ folder, file }] }] }`), with one list, `favorites`, so set lists in an order of the player's own are more lists later, with nothing to convert. A list keeps its songs in the order added; Favorites shows them by title.
- **Library songs only.** A song opened on its own is allowed for one run of the app, so a star on it could point at a file the app can't read next time. A songbook removed from the Library keeps its stars in the file but doesn't show them; adding it back brings them back.
- **A song is its folder and file name,** so a star follows a rename only when the app does the renaming: Save after a title change tells Rust (`favorites_rename`). Save As makes a copy, which starts unstarred; the original keeps its star. A file moved or deleted outside the app shows as "not found" in Favorites rather than vanishing, so the player sees what happened.
- **Selected again at launch** like a songbook: the Library's `selected` is `"list:favorites"` (a folder is always a full path, so it can't clash).

### Search (task 0017)

Chosen without a separate talk, to keep moving (2026-11-07); change freely:

- **One search box above the song list, searching what the sidebar has selected** (UGS-0037, replacing "across the whole Library"): the open songbook only; Favorites, only the starred songs; All Songs, every songbook. The box says which ("Search Favorites: …"). Clearing it, Esc, or choosing something in the sidebar goes back to the list.
- **Title, artist and lyrics.** Lyrics are the song's words without chords, directives, comments or tabs, so "hello world" finds "[C]Hello [G]world". Case, accents and curly quotes don't matter.
- **Every word must match somewhere;** a word can be part of a longer one. Title matches rank first, then artist, then lyrics; the whole search as a phrase ranks higher.
- **Results show their songbook,** and for a lyric match the line with the words marked.
- **Cmd+F in the Library window,** not a menu item: as a menu shortcut it would take Cmd+F from the editor's own Find in song windows.
- **No saved index:** a songbook's songs are read the first time a search needs them (so searching one songbook reads only that one), and again whenever the Library window comes forward (songs may have changed in their windows). Plenty fast for hundreds of songs; revisit for thousands.

### How song windows work (task 0016)

- **One window per song,** labeled `song-1`, `song-2`, …; the song list is `main`. Opening a song that's open brings its window forward (Rust keeps which file each window holds; the page tells it again after a rename or Save As).
- **The address carries the folder** (`editor.html?folder=…&song=…`): each window has its own session storage, so a new window doesn't know the open songbook.
- **Menu items go to the window in front.** Open Songbook… and recent songbooks go to the song list; a recent song opens its window. Show Song List reopens the list if it was closed.
- **Unsaved changes are asked only on close and Quit,** since opening another song no longer leaves this one. Quit asks each song window in turn, bringing it forward; Continue Editing anywhere stops quitting.
- **On a Mac the app stays running when its last window closes** (task 0020), as Mac apps do: Quit ends it, and clicking the Dock icon brings back the Library. New Song… and Open… with no windows open the Library first, which then does them. On Windows, closing the last window still quits.

## Menus, settings and new songs (2026-11-06)

From a talk with the owner after the app menu (PR #4) and Open Recent (PR #5) landed.

### The editor keeps its own controls

For 1.0 the Song-a-Matic editor stays as it is, with its own menus (themes, transpose, layout, the Chord Builder), just like the web app. The OS menu doesn't take them over.

**Why:** keep 1.0 simple. And the OS menu only exists on Mac and Windows: Tauri's menu API is desktop-only, Android has no menu bar, and Tauri can't fill the iPad's (iPadOS 26) menu bar yet. So everything must be reachable from the page anyway; the OS menu is a second way in, mostly for keyboard shortcuts.

**How:** each menu item is an event the page handles (`web/js/lib/menu.js`, `onMenu(id, handler)`). An iPad toolbar button can call the same handler later.

### What's in the menus for 1.0

On a Mac:

- **UkeGeeks Studio:** About, Settings… (Cmd+,), Services, Hide, Hide Others, Show All, Quit. Apple says "Settings" since macOS 13, not "Preferences".
- **File:** New Song (Cmd+N), Open Songbook… (Cmd+O), Open Recent, Close Window, Save, Save As…, Print… (Cmd+P, once printing is done).
- **Edit:** the standard items. Without them Cmd+C/V/Z stop working in text boxes.
- **View:** Show Song List (Cmd+L), Enter Full Screen.
- **Window:** Minimize, Zoom.
- **Help:** UkeGeeks Studio Help (ukegeeks.org), ChordPro Reference (chordpro.org). macOS adds a search box to Help on its own.

On Windows the menu bar is inside the window and there's no app menu: About moves to Help, Settings to File, and Quit becomes File > Exit.

**No Songbook menu yet.** For 1.0 it would hold two items (Show Song List, Show in Finder). It earns its place in Phase 4, with Export PDF… and songbook settings.

### New Song yes, New Songbook not yet

- **File > New Song** asks for a title and artist and creates "Title - Artist.cpm" in the open songbook. The Songbook's `SongRepository.create()` already does this safely (no overwrites, unique names).
- **No "New Songbook…" item for 1.0.** A songbook is just a folder, and the Mac folder picker has a New Folder button: Open Songbook…, New Folder, Open. A real New Songbook item would need the app to get access to a folder it created itself, which is more plumbing. Revisit if people get stuck.

### Settings live in their own window, kept by Rust

- **A separate small window** (`settings.html`), opened by Settings… (Cmd+,), rather than a dialog inside the page: the pages reload on every song change, and a Mac user expects a settings window.
- **Kept in `settings.json`**, in the app's config folder next to `recent.json`, read and written through Rust commands. Every window, and later the iPad build, sees the same values. (Today "Also list `.cpm.txt` songs" is in the page's browser storage; it moves.)
- **First settings:**
  - **Song file types:** which extensions the song list shows. New songs are always `.cpm`.
  - **Reopen the last songbook at launch** (on by default).
  - Later: how new files are named, from the song's title and artist.

### Song file extensions

`.cpm` is the UkeGeeks extension (most ukulele song sites use it). `.cpm.txt` is only a `.txt` in disguise: the Songbook uses it because Apache serves unknown types badly. So the setting is about extensions the list shows, not about `.cpm.txt` specially:

- **`.cpm`**: on by default; new songs use it.
- **`.txt`**: off by default. It covers the Songbook's `*.cpm.txt` files and plain-text songs.
- **Other ChordPro extensions** (chordpro.org's list): `.cho` (ChordPro's recommended default), `.crd`, `.chopro`, `.chord`, `.chordpro`, `.pro`. Off by default; one checkbox for the group is probably enough.

A folder may hold `.txt` files that aren't songs; they show up with a title from the filename. Good enough.

### Unsaved changes: three choices (2026-11-06, task 0014)

Leaving a song with unsaved changes asks **Save & …** / **Discard Edits** / **Continue Editing**, the owner's wording. The first button says what comes next: Save & Close, Save & Quit, Save & Go Back, Save & Open, Save & Open Songbook, Save & Start New Song. It's the dialog plugin's native message with three custom buttons. Continue Editing is its cancel button, so Esc never throws edits away; the Mac shows the buttons as Save, Discard, Continue Editing. If saving fails, the app says so and stays on the song.

### File names follow song titles (2026-11-06, task 0011; renaming replaced 2026-11-29)

**Since 2026-11-29 Studio doesn't rename files on save** (see "Only the player renames song files", above). What follows is how it was; "Name song files" still names new songs.


- **Setting "Name song files":** "Title - Artist" (the Songbook's New Song, and the default), "Title", or "Artist - Title". Used by New Song and by renames.
- **Rename only when the title or artist changed** while editing (compared with the song as opened or last saved), not on every save. Old files with other names, like the Songbook's `the_rose.cpm.txt`, keep them until their title changes. A setting turns renaming off.
- **Never over another file:** the song is written under the new name with "create new", then the old file is removed; a taken name gets " (2)". The song keeps its extension (`.cpm.txt` stays `.cpm.txt`). A change only in upper/lower case doesn't rename (macOS and Windows names ignore case).
- **Songs opened on their own aren't renamed:** the app may write only that one file.
- Renaming a Songbook song changes its URL in the self-hosted Songbook; that's accepted.

### Open… for one song (2026-11-06)

The owner wants a plain Open for a single file, besides Open Songbook….

- **File > Open… is Cmd+O**, the Mac convention for opening a file; Open Songbook… moved to Shift+Cmd+O. The song list has an Open Song… button too (for the iPad later).
- **The app gets that file only, not its folder** (the Open dialog's grant). The editor opens it as `editor.html?file=<path>`.
- **Save goes through Rust** (`save_song_file`): Save's temp file sits next to the song, and the app has no access to that folder through the fs plugin. Rust writes only files the app was given.
- **Open Recent keeps single songs as single files:** at startup only the file is allowed again, never its folder.
- **Save As… to another folder switches to the new file** (as a song on its own) instead of saving a copy, now that the app can edit a song outside a songbook.
- Later (Phase 5, with the bundle): double-clicking a `.cpm` in Finder opens it, through a file association and the same `?file=` page.

### Open Recent without the persisted-scope plugin (PR #5)

Tauri's persisted-scope plugin keeps every folder ever picked, forever. The app instead keeps the recent list in `recent.json` and allows just those folders again at startup (`src-tauri/src/recent.rs`), so clearing the list also ends the access. Only folders the app can already read get into the list.

### Quit goes through the page (PR #4)

In Tauri 2.12 the built-in Quit item and Quit in the Dock end the app at once (NSApp `terminate:`), with no event to catch. So Quit is the app's own menu item, which asks the page about unsaved changes first; Quit in the Dock is caught by adding `applicationShouldTerminate:` to Tauri's app delegate (`src-tauri/src/dock_quit.rs`).
