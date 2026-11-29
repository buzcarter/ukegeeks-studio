# Changelog

What changed in UkeGeeks Studio, newest first, one entry per pull request. The app runs from source (`npm run dev`), and from the installers on its GitHub releases page from 0.2.0-beta.1 on. Item numbers refer to [docs/BACKLOG.md](docs/BACKLOG.md).

## Unreleased

### UGS-0061: the second beta, 0.2.0-beta.2 (2026-11-29)

- **The version is 0.2.0-beta.2** (package.json, Cargo.toml, tauri.conf.json and both lock files), so the installers are `UkeGeeks Studio_0.2.0-beta.2_universal.dmg` and `UkeGeeks Studio_0.2.0-beta.2_x64-setup.exe`.
- **Tester notes:** [docs/release-notes/v0.2.0-beta.2.md](docs/release-notes/v0.2.0-beta.2.md): the two changes testers will notice (songs fill the window; Studio no longer renames files), what's new, and what to try, Windows especially.

### UGS-0060: rename a song's file, and show it in Finder (2026-11-29)

- **Right-click a song** (ChordPro or PDF, wherever it's listed): **Open**, **Rename File…** and **Show in Finder** (Explorer on Windows).
- **Rename File…** changes only the file's name, never the song inside it. The extension stays, so a song stays the same type; a name another file has is refused; a starred song stays starred, and File > Open Recent follows the new name. A song that's open in a window comes forward instead: close it, then rename. For PDF songs it's how to add an artist: "Happiness Is Calling - Morphonics.pdf".

### UGS-0059: Studio never renames a song's file (2026-11-29)

- **Saving keeps the file's name,** even when the song's title or artist changed. A songbook can hold several versions of a song, in other keys or arrangements, under names you chose. Settings loses "Rename a song's file when its title or artist changes"; "Name song files" still names new songs.

### UGS-0056: songbooks of ChordPro and PDF songs (2026-11-29)

- **PDF songsheets are songs too:** a songbook's `.pdf` files are listed with its ChordPro songs, in title order, with a "PDF" tag; also in All Songs, Favorites and search (by title and artist). Titles and artists come from the file name ("Title - Artist.pdf", as Settings names files).
- **A PDF song opens in its own window,** as it is: the star, Open Songbook, and Open in PDF App (Preview, Acrobat…), which is also where File > Print… sends it. PDFs aren't edited, transposed or styled by Songsheet.
- **Settings > Song files** has a `.pdf` box, on by default.
- Later (on the backlog): pdf.js, for search inside PDFs and Android (UGS-0057); PDF songs in the songbook PDF (UGS-0058, Phase 4).

### UGS-0054: no Song-a-Matic title in song windows (2026-11-28)

- **The song window's toolbar has no "Uke Geeks Song-a-Matic" title** at its right: the window is UkeGeeks Studio's.
- **Editor 2.2.0:** its `toolbar: { logo: false }`, and its menus (Appearance, Transpose) open under their own buttons.

### UGS-0053: the editor's Options, in Settings (2026-11-28)

- **Settings > Songsheet:** Page width (the window's, the new default, so a song fills its window with no paper edge; or US Letter or A4, as before), Hide chord brackets, One column (even when a song has `{column_break}`s), Sort chord diagrams A to Z, and No diagrams for common chords (with the list). They were the editor's Options menu, which every song window started afresh; now they're kept, and open songs redraw as soon as one changes.
- **The song window's toolbar has no Options button and no "?".** The "?" links are in the Help menu now: Song-a-Matic User Guide, Chord Finder and Reverse Chord Lookup (on ukegeeks.org), beside UkeGeeks Studio Help and ChordPro Reference.
- **Editor 2.1.0:** its hooks for this (`setOptions()`, `singleColumn`, `toolbar`), and Transpose keeps text typed since the last Update (UGS-0042).
- **[docs/DECISIONS.md](docs/DECISIONS.md) "Studio and the editor: hooks only":** Studio changes the editor only through its host API, and the list of hooks Studio uses, with what each means for iPad and Android.

### UGS-0052: Library polish (2026-11-28)

- **The song list scrolls on its own:** the header, the sidebar and the search box stay where they are. The sidebar scrolls only when its songbooks don't fit.
- **Stars are quieter:** a ☆ shows only while the pointer is on its song (or the star has the keyboard's focus); a ★ always shows. Both hang in the left margin, so song titles line up with the search box.
- **Song windows lose the songbook bar** in the lower right: the window title already names the songbook. The wooden corner now shows only "Saved x.cpm in Beach Party", for a few seconds after a save.
- **"Search all songs."** A search that finds nothing in a songbook or Favorites says so and offers to search every songbook: the link selects All Songs and runs the same search.

### UGS-0051: handoff after Phase 5's first pass (2026-11-27)

- **[docs/HANDOFF.md](docs/HANDOFF.md) is up to date:** the beta as published (and how to make the next one), the release scripts and CI in the code map, current test counts and disk, the session's working notes, and what comes after the beta (CI signing, the Microsoft Store, iPad).

### UGS-0050: a README for testers (2026-11-27)

- **The README starts with the app:** its icon, a screenshot of the Library, a link to the beta, then how to install it on a Mac or Windows, what it does (with screenshots of a song and the Edit window) and a step-by-step Getting started. Running from source and the project's layout come last, under "For developers".
- **Download for macOS and Download for Windows buttons** under the app's name, with the systems each needs. Each is the Scriptasaurus climbing out of an open cardboard box (the box everyone reads as "installer") with a down arrow on it, drawn by the owner in Illustrator; SVGs in `docs/images/`, with the dino's own art in `docs/images/source/scriptasaurus.svg`.

### UGS-0048: the first beta, 0.2.0-beta.1 (2026-11-27)

- **The version is 0.2.0-beta.1,** so the installers are `UkeGeeks Studio_0.2.0-beta.1_universal.dmg` and `UkeGeeks Studio_0.2.0-beta.1_x64-setup.exe`.
- **Tester notes** for the pre-release: [docs/release-notes/v0.2.0-beta.1.md](docs/release-notes/v0.2.0-beta.1.md) (installing on each system, what to try, what's not there yet, where to report).
- **[docs/RELEASING.md](docs/RELEASING.md) says how to publish a beta:** version, notes, the two installers, `gh release create --prerelease`.
- **Published** by the owner on 2026-11-27 as the [v0.2.0-beta.1](https://github.com/buzcarter/ukegeeks-studio/releases/tag/v0.2.0-beta.1) pre-release, with the signed `.dmg` and the unsigned `.exe`.
- UGS-0046 is done: the first `npm run release:mac` signed and notarized the app and `.dmg`, and Gatekeeper accepted both ("Notarized Developer ID").

### UGS-0046: signing and notarizing for the Mac (2026-11-27)

- **`npm run release:mac`** builds the universal app and `.dmg` signed with the owner's Developer ID, notarizes and staples both, and checks them. The one-time setup and each release's command are in [docs/RELEASING.md](docs/RELEASING.md). Not yet run: it needs the certificate first.

### UGS-0047: a Windows build in CI (2026-11-27)

- **Every push and PR builds a Windows installer** (unsigned NSIS `.exe`, about 3 MB), under the CI run's Artifacts as `ukegeeks-studio-windows`, and runs the Rust tests on Windows. Testers click through SmartScreen (More info > Run anyway) until Windows signing.

### UGS-0045: double-click a song to open it (2026-11-27)

- **Double-clicking a `.cpm` song in Finder opens it in Studio,** in its own window, as File > Open… does; so do Open With, dropping a song on the Dock icon, and (on Windows) double-clicking in Explorer. Other ChordPro files (`.cho`, `.chopro`, `.chordpro`, `.chord`, `.crd`) list Studio under Open With.
- A song opened this way can be saved, and joins File > Open Recent.

### UGS-0044: the Mac bundle (2026-11-27)

- **`npm run build:mac`** builds `UkeGeeks Studio.app` and a `.dmg` for Apple Silicon and Intel Macs (macOS 11 or later), in `src-tauri/target/universal-apple-darwin/release/bundle/`. It's ad-hoc signed for now: a Mac that downloads it asks to right-click > Open the first time. Signing and notarizing come next (UGS-0046).
- The bundle says what the app is: Music category, a short description, copyright and licence.

### UGS-0043: app icon (2026-11-27)

- **UkeGeeks Studio has an icon:** the Maestro Saurus, ukegeeks.org's favicon, on a cream rounded square on a Mac and full-bleed on Windows. It's drawn from the SVG, so it's sharp at every size.
- `npm run icons` remakes `src-tauri/icons/` from `src-tauri/icons/source/maestro-saurus.svg` (on a Mac).

### Phase 5 plan (2026-11-27)

- **The steps to ship for Mac and Windows** are on the backlog as UGS-0043 to UGS-0048: icon, a universal Mac `.dmg`, double-clicking a song, Mac signing and notarization, a Windows CI build, and a first beta for testers. The ROADMAP records the signing choices and the icon set's new place.
- Song Formatter's default branch is now `main` (UGS-0049).

### UGS-0041: rough edges (2026-11-26)

- **Song titles read as written in window titles,** the Edit window's title, File > Open Recent and the "save changes?" question: "Rock & Roll ©", not "Rock &amp; Roll &copy;". The song's text keeps its entities. (Open Recent entries from before show the old way until the song is opened again.)
- **The Edit window has a help panel:** the ? in its corner shows the keyboard shortcuts and ChordPro snippets, the same help as the editor's Fullscreen, with the Mac keys on a Mac (Cmd+F to find, Cmd+Option+F to replace).
- **Open Recent keeps songs on an unplugged drive.** They used to be dropped at launch, for good; now they're hidden until the file is back. Clear Menu still forgets everything.

## 0.1.0 (2026-12)

The first release, part of **UkeGeeks 2026.12**: on `@ukegeeks/song-editor` 2.0.0 and `@ukegeeks/song-formatter` 1.0.0, both stable. Its version is 0.1.0 everywhere (package.json, Cargo.toml, tauri.conf.json, the git tag). Everything below, back to UGS-0002, is in it.

### UGS-0040: UkeGeeks 2026.12

- Studio pins `@ukegeeks/song-editor` 2.0.0 and `@ukegeeks/song-formatter` 1.0.0 (the same code as beta.6 and beta.1).
- Fixes `main`: #26 was merged without its last three commits, so `main` declared editor 2.0.0-beta.4, which has no `setEditMenu()`, and a fresh `npm install` broke the song window. Those commits are here.

### UGS-0039: the Edit menu and the Edit window (2026-11-14)

Studio is on `@ukegeeks/song-editor` 2.0.0-beta.6, the first release with the `editMenu` hook, `setSong()` and `openChordBuilder()` (all additions: other pages are unchanged).

- **Edit is Studio's own menu,** shown through the editor's `editMenu` hook: Edit Song, Define Chords (the Chord Builder), Open Songbook (the song's songbook in the song list) and Favorite, checked while the song is starred. The last two are only for a song of a songbook in the Library. The ☆ in the corner bar is gone.
- **Edit Song opens a window, not a box.** The song's text in the Ace editor (ChordPro colors, snippets, chord completion) in a window of its own, beside the song's. A song opens showing just the songsheet.
- **The songsheet follows as you type,** except mid-command: after an opening `[` or `{` it waits until the cursor is past the closing bracket (or leaves the line, or the Edit window closes). "Edited" and Save have every keystroke either way.
- Transpose, the Chord Builder and Reformat change the Edit window's text too. File > Save, Save As… and Print… chosen in the Edit window act on its song. It closes with its song window; closing it alone loses nothing.
- "Saved Beta.cpm in My Songs" shows in the corner bar for a few seconds: the editor shows it in its Edit Song box, which no longer opens.

### UGS-0037: search only what's selected (2026-11-12)

The search box (Cmd+F) searches what the sidebar has selected, not the whole Library: the open songbook, Favorites (the starred songs), or All Songs (every songbook). It says which in its placeholder ("Search Favorites: …") and in the results line ("3 songs match “love” in Hawaiian Classics"). Results name their songbook only where more than one is searched. A songbook's songs are read the first time a search needs them, so searching one songbook reads only that one. With no songbook open, searching asks you to choose one.

### UGS-0036: song window title, no Close button (2026-11-12)

- The window title of a song is "Title - Artist (Songbook)", then "— Edited" while there are unsaved changes. For a song on its own the folder's name is in the parens. It follows a Save that changes the title or artist, and a rename of the songbook.
- The Close button in the corner bar is gone: the window's red button and Cmd+W do the same, and still ask about unsaved changes.

### UGS-0033: the editor keeps to its own box (2026-11-12)

Studio moves to `@ukegeeks/song-editor` 2.0.0-beta.4, which starts its 75 generic class names with `ugsEditor-` (`.overlay` is `.ugsEditor-overlay`) and looks things up inside its own element. beta.4 is the same code as beta.2; there is no beta.3. The version itself was already in `package.json` (UGS-0034's bump).

- Studio used none of the old class names, in its CSS, scripts or tests. Only comments in `web/css/wood.css` and `web/css/dialog.css` still said `.overlay` and `.baseBtn`; they name the new classes now.
- Checked in the browser preview: a song opens, every menu opens and closes, themes, Transpose, the Chord Builder, Fullscreen and back, the "Edited" mark while typing and File > Save clearing it. No Studio element was styled or hidden differently.

### UGS-0034: the editor's host API (2026-11-11)

The editor page talks to `@ukegeeks/song-editor` 2.0.0-beta.1 through its API only: `onChange` for the window title's "Edited", `editor.save()` for File > Save, and `editor.getSong()` everywhere (it covers Fullscreen). Gone: clicking the editor's Save button from code, reading Ace's text directly, and the once-a-second check for edits.

- "Edited" shows as you type, in Fullscreen too, and after Transpose or a Chord Builder change.
- A song whose text holds an HTML entity (`&amp;`, `&copy;`) is no longer rewritten, or its file renamed, by a save.
- The editor's buttons are real buttons (its 2.0 markup).

### UGS-0032: code review, reorganisation and fixes (2026-11-11)

A review of the whole app against "is this written to best practices yet?". What it found and what's still open is in [docs/HANDOFF.md](docs/HANDOFF.md), "From the code review".

Fixed:

- **A stale song list.** When Save renamed a song's file (its title or artist changed) or Save As added one, the song list kept the old row, and clicking it said "Can't open the song". Every save in a songbook now tells all windows, and the list reads its folder again when its window comes forward.
- **Names holding an HTML entity.** A folder or file really named `Tom &amp; Jerry` couldn't be opened from the list. Paths and names are escaped exactly now (`escapeText`); only song text keeps its entities (`escapeHtml`).
- **The app's own files are safer.** `library.json`, `favorites.json`, `recent.json` and `settings.json` are written through a temp file and a rename. One that isn't valid JSON is set aside as `<name>.unreadable.json`; before, the Library started empty and the next change replaced the file.
- **Listing a songbook parses only what changed.** The parse cache never hit, because each listing made a new `SongRepository`; one is kept per folder now.

Reorganised (no change in behaviour):

- **Pages:** `web/js/songbook.js`, which held everything the pages share, is split into `web/js/lib/` (`tauri`, `html`, `paths`, `app-settings`, `library`, `favorites`, `songbook`, with `songs`, `search` and `menu` moved in). The dialogs are in `web/js/dialogs/` on one helper; the song rows and right-click menu in `web/js/ui/`. `list.js` tracks one `view` instead of paired flags.
- **`songs.js` is a plain ES module** (it set `globalThis.studioSongs`); `package.json` says `"type": "module"`, so the tests and scripts are ES modules too.
- **Rust:** `lib.rs` is startup only. The menu is `menu.rs`; `print.rs`, `song_file.rs` and `dock_quit.rs` hold what their names say; `store.rs` is the one reader and writer of the JSON files; `paths.rs` and `platform.rs` replace three copies of `same_path`/`folder_name` and two of "open with the OS".

New:

- **`npm run lint`** (ESLint 10) and **CI** (`.github/workflows/ci.yml`): lint, `npm test` and `cargo test` on every pull request.
- **Tests:** 29 in Node (were 19: paths, escaping, file naming, songbook names, marking search words) and 13 in Rust (were 8: the store, paths).
- **Docs:** `CLAUDE.md` has the checkouts' real folders (`~/Code/UkeGeeks/ugs-*`) and says the editor is Buz's again; the backlog's finished items are under Done.

### UGS-0024: top bar + menu (2026-11-09, PR #21)

- **Top title bar:** New Song…, Open Song… and Add Songbook… are now one **+** button in the wooden header.
- **Click +** to open a dropdown with **New Song…**, **Open Song…**, and **Add Songbook…**.
- **Existing behavior stays the same:** each menu item runs the same action as before.
- **New Song dialog:** as you type Title/Artist, the app shows the filename it will create. You can override the base filename, and when that name already exists the dialog suggests a `(n)` filename.
- **Song list updates immediately:** when New Song creates a file (from the song list or a song window), the selected songbook list refreshes right away.

### UGS-0031: Library sidebar feedback (2026-11-09)

From the 2026-11-09 user test, "Library Sidebar":

- **All Songs** between Favorites and the songbooks: every songbook's songs, sorted by title, each with its songbook. Selected again at launch like Favorites.
- **A red "!"** beside a songbook whose folder can't be read (moved, renamed, drive unplugged); checked at launch, on focus and when the Library changes.
- **Right-click a songbook:** Open Folder (shows it in Finder), Change Folder… (points the songbook at another folder; its name and favorites follow), and Bundle all as PDF… (disabled until Phase 4).
- **Remove from Library asks first.**
- **The + and − buttons at the bottom of the sidebar are gone** (the top bar's Add Songbook… and the right-click menu do the same).
- Rust: `library_change_folder`, `library_reveal`, and `Favorites::move_folder` (unit tested). Recent songs still point at the old folder after a Change Folder….

### UGS-0026: one backlog for every repo, and agent collaboration (2026-11-09)

- **`docs/BACKLOG.md` replaces `docs/BOARD.md`:** one list for all the UkeGeeks repos, numbered `UGS-NNNN` (the old Studio numbers are the first UGS numbers), with a Repos column and a Depends-on column. Branches are `feature/ugs-NNNN_short-name`.
- **"Agent collaboration" in `CLAUDE.md`:** GitHub Issues are the mailbox between Buz's Claude and a partner's. Labels, what a brief contains, who owns which area, and the rule that only `agent-task` issues opened by the owner are acted on.

### Task 0018: Favorites (#20, 2026-11-07)

- **A ☆ beside every song** in a songbook's list and in search results, and in a song window's corner bar: click it to star the song (★), again to unstar it.
- **Favorites, at the top of the Library sidebar,** lists the starred songs of every songbook, sorted by title, each with its songbook. It's selected again at launch if it was last time (the "Select the songbook I used last" setting).
- **Library songs only:** a song opened on its own (File > Open…) has no star. A songbook taken out of the Library hides its favorites; adding it back brings them back.
- **Renames:** when Save renames a starred song's file (its title changed), it stays starred. Save As makes a new song, which starts unstarred. A favorite whose file was moved or deleted outside the app shows as "not found"; its ★ takes it out.
- **`favorites.json`,** kept by Rust (`src-tauri/src/favorites.rs`) next to `library.json`. It's kept as lists of songs with one list today, so set lists in an order of the player's own can come later without converting anything. Rust unit tests (`cargo test`).
- **`npm run preview`:** the fake Tauri knows the favorites commands, tells other tabs when a star changes, and keeps several listeners per event, as Tauri does.

### Task 0023: a new handoff (#19, 2026-11-07)

- **docs/HANDOFF.md** rewritten for the state after the Library: what the app does now, testing notes (restart the preview after changing the fake, launch the dev build by PID, the `!` shell's PATH), working notes, open threads.
- **Board and changelog:** tasks 0017 and 0022 went to `main` directly, not through PRs.

### Task 0017: search the Library (pushed to main, 2026-11-07)

- **A search box above the song list** (Cmd+F) searches every songbook in the Library by title, artist or lyrics. Esc, clearing it, or choosing a songbook goes back to the songbook.
- **Lyrics without chords:** "hello world" finds "[C]Hello [G]world"; directives, comments and tabs are skipped. Case, accents and curly quotes don't matter.
- **Every word must match;** title matches rank first, then artist, then lyrics.
- **Results** show their songbook, and for a lyric match the line with the words marked. A result opens in its own window, from its own songbook.
- **`web/js/search.js`** with 5 Node tests (`test/search.test.js`); `npm test` quiets Node's warning about loading it as an ES module.

### Task 0022: a songbook's right-click menu (pushed to main, 2026-11-07)

- **Right-click a songbook in the Library:** Open, New Song…, Rename…, and Remove from Library.
- **New Song… there** creates the song in that songbook, whichever one is open.
- **The menu stays inside the window** near its edges.
- **Board:** Duplicate a songbook is under Later, to talk through first.

### Task 0021: songbook names (#18, 2026-11-07)

- **Adding a songbook asks for its name.** Folders are often just "songs" or "cpm", so the suggestion is the parent folder's name when the folder's is a plain one or another songbook has it. Picking a folder that's already in the Library offers to rename it.
- **Rename…:** right-click a songbook, or double-click it. The folder on disk keeps its name.
- **The name is used everywhere:** the sidebar, the song list's heading, a song window's corner bar ("Songbook: Hawaiian Classics"), Save's message and the New Song dialog. Song windows follow a rename.
- **`library.json`** keeps `{ folder, name }`; plain folder entries from before still read, named after their folder. Rust unit tests for that (`cargo test`).
- **`web/js/songbook-name.js`:** the Songbook Name dialog.

### Task 0020: on a Mac, stay running with no windows (#17, 2026-11-07)

- **Closing the last window no longer quits on a Mac;** Quit (Cmd+Q, or from the Dock) does. Clicking the Dock icon with no windows showing brings back the Library.
- **New Song… and Open… with no windows** open the Library first, which then shows the New Song dialog or the Open dialog (`index.html?menu=…`).
- **Settings** stays open on a Mac when the last other window closes.
- **Elsewhere** (Windows), closing the last window still quits, as before.

### Task 0013: the Library (#16, 2026-11-07)

- **The Library sidebar:** the main window lists the songbooks you added, by name (two with the same name show their parent folder). Click one to list its songs; it's selected again at the next launch (Settings: "Select the songbook I used last").
- **Adding:** File > Add Songbook to Library… (Shift+Cmd+O; it was Open Songbook…), the + under the sidebar, or the header's Add Songbook…. New Song… with no songbook selected adds one first.
- **Removing:** − under the sidebar, or right-click a songbook > Remove from Library. The folder and its songs stay on disk.
- **`src-tauri/src/library.rs`:** `library.json` with the folders and the one selected last; the folders are allowed again at launch; only folders the Open dialog allowed can be added. Every window hears when it changes (`studio://library`).
- **Open Recent lists songs only.** The first time, the Library starts from its songbooks.
- **`npm run preview`:** the fake Tauri keeps a Library, seeded with /songs and /other.
- **Board:** task 0020 (on a Mac, stay running with no windows).

### Task 0016 fixes: Close button, where the song is saved (#15, 2026-11-07)

- **Close** replaces "← Songs" in a song window's corner bar. It asks about unsaved changes like the red button and Cmd+W. Cmd+L still brings the song list forward.
- **Where the song lives:** the bar shows "Songbook: <name>" (or "Folder: <name>" for a song on its own), with the full path on hover. Save's message says where too: "Saved Beta.cpm in My Songs".
- **Board and changelog:** task 0016 went to `main` directly, not through a PR.

### Task 0016: each song in its own window (pushed to main, 2026-11-07)

- **Song windows:** a song opens in a window of its own, from the song list, File > Open…, New Song… or Open Recent, so several songs can be open at once to compare and copy between. Opening a song that's already open brings its window forward. New windows sit a little below and right of the one in front.
- **The song list stays put:** it's the main window; View > Show Song List (Cmd+L) brings it forward, reopening it if it was closed. File > Open Songbook… and recent songbooks go to it.
- **Menus go to the window in front:** Save, Save As…, Print… act on that song only. (A page's plain `listen` hears events sent to any window, so the pages listen for their own label.)
- **Unsaved changes:** only closing a window or quitting asks now; opening other songs doesn't leave this one. Quit asks each song window in turn, and Continue Editing in any of them stops it.
- **`src-tauri/src/windows.rs`:** the song windows, which file each holds, menu routing, and the Quit round. Capabilities cover `main` and `song-*`.
- **Song addresses** carry the folder: `editor.html?folder=…&song=…`, since a new window doesn't know the open songbook.
- **`npm run preview`:** a song opens in a browser tab, one per song.
- **Board:** the owner's Library user stories; task 0013 is now the Library; new tasks 0017 (search), 0018 (Favorites) and 0019 (a first-run welcome/tour).

### Task 0012: the Song-a-Matic's faux-wood look for the app's own pages (#13, 2026-11-07)

- **`web/css/wood.css`:** the editor's wooden strip (`.ugsAppMenuBar`), wood grain (`.overlay`), buttons (`.baseBtn`, `.orange`) and text boxes. Same colors, and the editor's own images from `vendor/song-editor/img/editor/`.
- **Song list:** wooden header with the Peralta logo, wooden buttons (Open Songbook… orange), wood-brown song titles, and the editor page's background color.
- **New Song dialog:** shaped like the editor's dialogs, with a dark frame, a wooden header strip and a wood-grain body.
- **Settings:** wood grain with wooden section labels.
- **Editor:** the "← Songs" bar is a wooden tab.
- **Board:** added task 0014.

### Task 0011: file names follow song titles (#12, 2026-11-07)

- **Settings > File names:** "Name song files" is "Title - Artist" (the default), "Title" or "Artist - Title", and New Song uses it. "Rename a song's file when its title or artist changes" is on by default.
- **Rename on save:** only when the title or artist changed since the song was opened or last saved, so untouched files keep their names. The editor follows the new name: its address, window title and Open Recent. The message says "Saved as …".
- **`SongRepository`:**
  - `availableFilename()` is `create()`'s unused-name search, moved out unchanged in its own commit.
  - `create()` takes an optional base name.
  - `updateAs()` writes under the new name with `createNew`, then removes the old file. It never overwrites, keeps the song's extension, and makes a plain update when the name wouldn't change (case-only changes included).
- **Not renamed:** songs opened on their own (File > Open…), since the app may write only that file.
- **Tests:** 4 new tests for naming and renaming.

### Task 0010: File > Print… (Cmd+P) (#11, 2026-11-07)

- **Print:** File > Print… (Cmd+P) prints the open song as shown, with the editor's print styles (`ugsEditorPlus.print.css`), which hide the toolbar and the app's "← Songs" bar.
- **Mac:** the new `print_page` command opens WKWebView's print sheet with half-inch margins and fit-to-width pages. Tauri's built-in `window.print()` sets the margins to zero, which printers clip. The Print dialog's paper choice carries over to the next print.
- **Windows:** falls back to `window.print()`, which WebView2 handles natively.
- **Song list:** Print does nothing there.

### Task 0014: unsaved changes asks Save & …, Discard Edits, or Continue Editing (#10, 2026-11-07)

- **Three choices:** leaving a song with unsaved changes (the song list, another song or songbook, New Song, Close Window, Quit) asks with three native buttons instead of two.
- **First button:** names what comes next (Save & Close, Save & Quit, Save & Go Back, Save & Open, …) and saves first, renaming the file if the title changed.
- **Discard Edits** leaves without saving.
- **Continue Editing** is the dialog's cancel button, so Esc keeps the edits.
- **Save failure:** if saving fails, the app says so and stays on the song.

### Task 0009: File > New Song… (Cmd+N); task board (#9, 2026-11-07)

- **New Song:** File > New Song… (Cmd+N) and a New Song… button on the song list. A small dialog asks for the title and artist; `SongRepository.create()` makes "Title - Artist.cpm" in the open songbook (unique name, never overwrites), and the editor opens it.
  - With no songbook open, the Open Songbook dialog comes first.
  - In the editor, unsaved changes are asked about after the song is named.
  - Return creates and Esc cancels. The dialog answers directly from those, not from its `close` event, which a page in the background can get late.
- **Task board:** `docs/BOARD.md` lists numbered tasks (Doing, Next, Later, Done). Branches are named `feature/task-NNNN_short-name`; CLAUDE.md says so. Tasks 0001–0008 are numbered by their PRs.

### Task 0008: File > Open… for a single song; Save As switches to the new file (#8, 2026-11-07)

- **Open… (Cmd+O):** opens one song of any ChordPro type on its own, as `editor.html?file=<path>`; the song list also gets an Open Song… button. The app gets access to that file only. Open Songbook… moves to Shift+Cmd+O.
- **Saving a song on its own:** a new Rust command, `save_song_file`, writes a temp file next to the song and renames it over the song. It runs in Rust because the app has no access to the song's folder, and it only writes files the app was given.
- **Open Recent:** single songs are kept as single files. At the next launch only the file is allowed again, never its folder.
- **Save As… to another folder** now switches the editor to the new file instead of saving a copy.

### Task 0007: Settings window (Cmd+,): song file types, reopening the last songbook (#7, 2026-11-07)

- **Settings window:** Settings… (Cmd+,) is in the app menu on a Mac and in File on Windows. It opens a small window (`settings.html`) whose changes save at once. It closes along with the main window.
- **Kept by Rust:** `settings.json` sits next to `recent.json`. `settings_get` and `settings_set` read and write it, and every window gets a `studio://settings` event, so the song list updates right away.
- **Song file types:** `.cpm` (on by default), `.txt` (which also lists the Songbook's `.cpm.txt`), and the other ChordPro extensions (`.cho`, `.crd`, `.chopro`, `.chord`, `.chordpro`, `.pro`). At least one must stay on.
- **Reopen the last songbook at launch:** on by default.
- **Old setting carries over:** the song list's "Also list `.cpm.txt`" checkbox is gone, and its value moves into the new `.txt` setting.
- **Empty songbooks explain themselves:** when a songbook shows no songs, the list says which other song types the folder has and points to Settings.

### Task 0006: Menus for 1.0: View, Help, Windows layout; DECISIONS.md (#6, 2026-11-07)

- **View:** Show Song List (Cmd+L) works like the editor's "← Songs" link and asks about unsaved changes. Enter Full Screen on a Mac.
- **Help:** UkeGeeks Studio Help (ukegeeks.org) and ChordPro Reference (chordpro.org). Rust opens these fixed addresses in the browser, so no opener plugin is needed. On a Mac, Window and Help are registered with macOS, which adds the window list and the Help search box.
- **Windows layout:** no app menu; About goes in Help and Quit is File > Exit. Not compiled or tried yet, since only the Mac target is installed.
- **Docs:** `docs/DECISIONS.md` records the thinking: the editor keeps its own controls, the per-OS menu layout, no Songbook menu until Phase 4, New Song yes and New Songbook not yet, Settings in Rust, song file types.

### Task 0005: File > Open Recent: recent songbooks and songs, kept across launches (#5, 2026-11-07)

- **Menu:** File > Open Recent lists the last 10 songbooks and 10 songs, most recent first; Clear Menu empties it.
- **The list:** `src-tauri/src/recent.rs` keeps it in `recent.json` in the app's config folder (`~/Library/Application Support/org.ukegeeks.studio/`). The Rust side updates the submenu whenever the list changes.
- **Folder access across launches:** at startup the list's folders are allowed again, as the Open dialog does (the folder and the files directly in it). This is used instead of the persisted-scope plugin, which keeps every folder ever picked; clearing the list also takes away the access at the next launch. `recent_add_songbook` and `recent_add_song` only accept folders the app may already read. Folders and songs that no longer exist are dropped at startup.
- **Pages:** the list page records each songbook it shows and reopens the last one at launch; the editor records each song it opens; Open Recent from the editor asks about unsaved changes first. After the editor's File > Open Songbook…, cancelling the picker keeps the open songbook listed.
- **No new crates:** `serde` and `serde_json` are already part of Tauri's build.

### Task 0004: App menu: File, Edit and Window menus; Save As; Quit asks about unsaved changes (#4, 2026-11-07)

- **The menu, built once in Rust (`src-tauri/src/lib.rs`):**
  - UkeGeeks Studio: About, Services, Hide, Hide Others, Show All, Quit (Cmd+Q).
  - File: Open Songbook… (Cmd+O), Save (Cmd+S), Save As… (Shift+Cmd+S), Close Window (Cmd+W).
  - Edit: Undo, Redo, Cut, Copy, Paste, Select All. Without these, Cmd+Z/X/C/V/A stop working in the text boxes.
  - Window: Minimize, Zoom.
- **Menu events:** Open Songbook…, Save, Save As… and Quit send a `studio://menu` event to the page; `web/js/menu.js` passes it to the page's handler. Save clicks the editor's own Save button, so its message and its "problem saving" alert still show.
- **Save As…:** uses the native save dialog (`dialog:allow-save`). In the songbook folder it writes the file (temp file + rename) and switches to it. The native dialog asks before replacing a file; nothing else overwrites.
- **Quitting:** in Tauri 2.12.5 the built-in Quit item and Dock > Quit end the app without sending an event. So Quit is a custom item: the page asks about unsaved changes, then calls the new `quit` command. Dock > Quit is caught by adding `applicationShouldTerminate:` to Tauri's app delegate (`objc2`, macOS only; already part of Tauri's build).

### Task 0003: `.cpm` songs; unsaved changes (#3, 2026-11-07)

- **`.cpm` is the song extension;** a setting also lists the Songbook's `.cpm.txt` files.
- **Unsaved changes:** the window title says "Edited", and going back to the song list or closing the window asks first.
- Cleaned up the project's folders.

### Task 0002: Phase 2: Mac prototype: open a songbook folder, list, edit and save songs (#2, 2026-11-07)

A Tauri 2 Mac app, run with `npm run dev`. Open Songbook… picks a folder of ChordPro songs, and the songs are listed sorted like the Songbook. One opens in the Song-a-Matic editor (`@ukegeeks/song-editor`), and Save writes the file. Theme fonts are bundled so it works offline. The Songbook's `songs.js` comes in unchanged first (e7a6206), then is switched to Tauri's file access (3bbdbb4). Tested with `npm test`, in a browser against a stand-in for Tauri, and in the app on the Songbook's `cpm/` folder.

### Task 0001: Project notes (#1, 2026-11-07)

README, CLAUDE.md, the roadmap and handoff notes, and the logo.
