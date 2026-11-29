# Handoff: Phase 5, the first beta

Written 2026-11-27 (evening), after Phase 5's first pass reached `main` (UGS-0043 to UGS-0050: icon, Mac bundle, opening songs from Finder, Mac signing and notarization, a Windows build in CI, the beta's version and notes, the README for testers). It builds on the handoff written after the Library (2026-11-07). Read [CLAUDE.md](../CLAUDE.md) first (how the owner works), then [BACKLOG.md](BACKLOG.md) (what's next), [DECISIONS.md](DECISIONS.md) (why things are the way they are) and [ROADMAP.md](ROADMAP.md) (the phases). [CHANGELOG.md](../CHANGELOG.md) has every PR.

## Where things stand

UkeGeeks Studio is a working Mac app with a Windows build, at version **0.2.0-beta.2** (being released: UGS-0061; beta.1 is the published one until then). Day to day it runs from source (`npm run dev`).

**The release, where it stands.** The first beta is out: [v0.2.0-beta.1](https://github.com/buzcarter/ukegeeks-studio/releases/tag/v0.2.0-beta.1), a GitHub pre-release published 2026-11-27, with the signed, notarized universal `.dmg` (from `npm run release:mac` on `main`), the unsigned Windows `.exe` from `main`'s CI run, and [release-notes/v0.2.0-beta.1.md](release-notes/v0.2.0-beta.1.md) as its notes. The README's download buttons go to the Releases page. The steps are in [RELEASING.md](RELEASING.md) "Publishing a beta", for the next one.

So in a new session, first ask how testers are getting on and what they've reported.

**The app:**

- **The Library (main window):**
  - A sidebar of songbooks: folders added with Add Songbook to Library… (Shift+Cmd+O, +, or the header's Add Songbook…), each with a name the player gives it (folders are often just "songs" or "cpm"). Kept in `library.json`.
  - Right-click a songbook: Open, New Song… (in that songbook), Rename… (or double-click), Open Folder, Change Folder…, Bundle all as PDF… (disabled until Phase 4) and Remove from Library (asks first; the folder stays on disk). All Songs, under Favorites, lists every song; a red "!" marks a songbook whose folder can't be read (UGS-0031).
  - The selected songbook's songs, sorted like the Songbook. It's selected again at launch.
  - **Search** (Cmd+F, the box above the songs): what the sidebar has selected (the open songbook, Favorites, or All Songs = every songbook), by title, artist or lyrics (chords ignored). Results across songbooks show their songbook; all show a lyric line. A search that finds nothing in a songbook or Favorites offers "Search all songs." (UGS-0052). The song list scrolls on its own; the sidebar and search box stay put.
  - **Favorites** (task 0018): a ☆ beside every song (shown on hover; a ★ always, in the left margin) (and Favorite in a song window's Edit menu) stars it; Favorites, at the top of the sidebar, lists starred songs from every songbook. Kept in `favorites.json`, as lists, ready for set lists.
- **Right-click a song** (UGS-0060): Open, Rename File… (`web/js/lib/rename-file.js`, `dialogs/file-name.js`; refused while the song's window is open: `song_window_show`) and Show in Finder (`library_reveal_song`, `platform::reveal`).
- **PDF songs** (UGS-0056): a songbook's `.pdf` files are listed with its songs ("PDF" tag), starred and searched by title and artist (from the file name), and open in their own window (`pdf.html`, the web view's PDF viewer, from a `blob:` URL; `fs:allow-read-file`, CSP `frame-src blob:`) with Open in PDF App (`library_open_pdf`). Settings > Song files turns them off. Checked by the owner in the real app on a Mac (2026-11-29, a songbook of 23 PDFs); not yet on Windows, where Edge's viewer may show the blob's random name in its toolbar. pdf.js (UGS-0057) and the songbook PDF (UGS-0058) are later.
- **Song windows:** each song opens in its own window (or comes forward if open). The window title reads "Title - Artist (Songbook)"; after a save, "Saved x.cpm in Beach Party" shows in the corner for a few seconds (UGS-0052). Close is the red button or Cmd+W. File > Open Recent lists the last 10 songs.
- **On a Mac** the app stays running with no windows; the Dock icon brings back the Library.
- **Songs:**
  - The Song-a-Matic editor (`@ukegeeks/song-editor`) shows a song; its toolbar's Edit is Studio's menu (UGS-0039): Edit Song, Define Chords (the Chord Builder), Open Songbook, Favorite. Edit Song opens the **Edit window**: the text in Ace, in a window of its own. The songsheet follows as you type, except mid-command (an open `[` or `{`).
  - Save (Cmd+S) writes it; Save As… (Shift+Cmd+S) saves under a new name.
  - New Song… (Cmd+N) and Open… (Cmd+O, one song on its own, outside a songbook).
  - Print… (Cmd+P).
  - File names follow titles: saving a song whose title or artist changed renames its file, never over another.
- **Unsaved changes:** "Edited" in the window title. Closing the window or quitting asks Save & … / Discard Edits / Continue Editing; Quit asks each song window in turn. Save says where it saved ("Saved x.cpm in Beach Party").
- **Settings** (Cmd+,): which song file types to list, how new song files are named (Studio never renames a file itself, UGS-0059), selecting the last songbook at launch; Songsheet: the editor's old Options menu (page width, the window's by default; chord brackets, one column, diagram order, common chords), applied to open songs as it changes (UGS-0053).
- **Menus:** File, Edit, View, Window and Help, laid out per OS. The editor keeps its own controls, except Options (now Settings > Songsheet), "?" (its links are in Help) and its title; Studio changes the editor only through its hooks (DECISIONS.md "Studio and the editor: hooks only").
- **Look:** the Song-a-Matic's faux-wood look on the app's own pages and dialogs (`web/css/wood.css`).

- **Installing (Phase 5):** a universal Mac `.dmg` (macOS 11 or later), signed with the owner's Developer ID and notarized, and an unsigned Windows NSIS `.exe` (SmartScreen: More info > Run anyway). The icon is the Maestro Saurus on a cream tile. Double-clicking a `.cpm` opens it in Studio; other ChordPro extensions list Studio under Open With.
- **The README** is for testers first: icon, the owner's download buttons (the Scriptasaurus climbing out of a box, `docs/images/download-*.svg`, hand-drawn in Illustrator: edit them, don't regenerate them), screenshots, install steps, Getting started; developers last.

**Next on the board** (BACKLOG.md): fixes from tester feedback, then UGS-0019, a first-run welcome/tour, and UGS-0027, the editor's data-driven menus.

## How the code is laid out

Reorganised on 2026-11-11 (UGS-0032). The pages are plain ES modules with no bundler; a page script wires its page together, and what the pages share is in `web/js/lib/`.

| Where | What |
|---|---|
| `web/index.html`, `web/js/list.js` | The song list and the Library sidebar. What the list shows is a search's results, else the sidebar's selection (`view`: a songbook, Favorites or All Songs). |
| `web/editor.html`, `web/js/editor.js` | The editor page, one per song window: `?folder=<folder>&song=<file>` for a songbook's song, `?file=<path>` for a song on its own. One song per page (the editor finds its parts by id). |
| `web/edit-window.html`, `web/js/edit-window.js` | The Edit window (`edit-N` beside `song-N`): Ace only. It sends what's typed to its song window, which owns the song. The events are listed in `web/js/lib/edit-window.js`; `lib/mid-command.js` decides when the songsheet waits (tested in `test/mid-command.test.js`). |
| `web/settings.html`, `web/js/settings.js` | The Settings window. It doesn't load `lib/menu.js`, on purpose. |
| `web/js/lib/tauri.js` | The way to Tauri: `tauri()`, `invoke()`, `onEvent()`, `errorMessage()`, `showProblem()`. |
| `web/js/lib/songs.js` | `SongRepository` and the ChordPro parsing, from the Songbook's `server/lib/songs.js`. Tested in `test/songs.test.js`. |
| `web/js/lib/songbook.js` | The songbook open in this window, its `SongRepository` (one kept per folder), opening songs in their windows, and the "songs changed" event (`notifySongsChanged`, `onSongsChanged`). |
| `web/js/lib/library.js`, `favorites.js`, `app-settings.js` | The pages' side of `library.rs`, `favorites.rs` and `settings.rs`: read, change, hear about changes. |
| `web/js/lib/search.js` | Searching the Library: lyrics without chords, folding case and accents, ranking, marking the words. Plain functions, tested in `test/search.test.js`. |
| `web/js/lib/paths.js`, `html.js` | Path helpers; `escapeHtml` (song text: keeps entities like `&copy;`) and `escapeText` (paths, names, anything read back from a `data-` attribute). |
| `web/js/lib/menu.js` | Menu events from Rust → `onMenu(id, handler)`. |
| `web/js/dialogs/` | The pages' own `<dialog>`s: New Song and Songbook Name, on `form-dialog.js`. Styled by `web/css/dialog.css`. |
| `web/js/ui/` | Pieces of the song list: `song-rows.js` (a row, its star) and `context-menu.js` (the right-click menu). |
| `web/css/wood.css` | The faux-wood look. |
| `src-tauri/src/lib.rs` | Startup only: plugins, commands, state, and staying open on a Mac. |
| `src-tauri/src/menu.rs` | The menu and where its items go; the Help pages. |
| `src-tauri/src/windows.rs` | The song windows (`open_song_window`, `song_window_path`), menu items to the window in front, Show Song List (`show_main`), Edit > Open Songbook (`show_songbook`), the Edit windows (`open_edit_window`; one closes with its song window, and its menu items go there), and Quit asking each song window in turn (`quit`, `quit_cancel`). |
| `src-tauri/src/store.rs` | Reads and writes the app's JSON files in `~/Library/Application Support/org.ukegeeks.studio/`: temp file then rename; a file that isn't valid JSON is set aside as `<name>.unreadable.json`, never overwritten. |
| `src-tauri/src/library.rs` | The Library, kept in `library.json`: songbooks (`{ folder, name }`), the one selected last; folders allowed again at launch. |
| `src-tauri/src/favorites.rs` | Favorites, kept in `favorites.json` as lists of `{ folder, file }` (one list today): star, unstar, follow a rename. |
| `src-tauri/src/recent.rs`, `settings.rs` | Open Recent (songs) and Settings, kept in `recent.json` and `settings.json`. |
| `src-tauri/src/song_file.rs`, `print.rs`, `dock_quit.rs` | `save_song_file` (a song outside a songbook folder), `print_page` (a Mac print sheet with margins), and Dock > Quit asking about unsaved changes (Mac). |
| `src-tauri/src/open_files.rs` | Songs opened from outside: `RunEvent::Opened` (Mac), the command line and a second launch (Windows, Linux, through tauri-plugin-single-instance). Each opens as `editor.html?file=`, with the file allowed in the fs scope. |
| `src-tauri/src/paths.rs`, `platform.rs` | `same_path`, `folder_name`; opening a folder or web page with the OS. |
| `src-tauri/capabilities/default.json`, `edit.json` | What the song list and song windows may do, and the Edit windows (events and their own title only). Each description says why each permission is there. |
| `scripts/release-mac.js` | `npm run release:mac`: finds the Developer ID identity, reads the notary password from the keychain item `ukegeeks-studio-notary` (never a file), builds, has Tauri sign and notarize the app, notarizes and staples the `.dmg`, checks both. Adds `~/.cargo/bin` to the PATH when the shell lacks it. How-to and one-time setup in [RELEASING.md](RELEASING.md). |
| `docs/release-notes/` | Each pre-release's notes for testers, used as `gh release create --notes-file`. |
| `.github/workflows/ci.yml` | Lint and tests on Ubuntu; the `windows` job runs `cargo test` and builds the NSIS `.exe` as an artifact. |
| `scripts/vendor.js` | Copies the @ukegeeks packages into `web/vendor/` (not committed). |
| `scripts/icons/` | `npm run icons` (Mac only: Swift draws the SVG): `src-tauri/icons/` from `src-tauri/icons/source/maestro-saurus.svg`, a cream rounded square for the Mac, full-bleed for Windows. The results are committed. |
| `scripts/preview/` | `npm run preview`: the pages in a browser with a fake Tauri. |

## How to test

- **`npm test`:** `SongRepository` and the ChordPro parsing, search, and the pages' plain helpers (40 tests). `cargo test` in `src-tauri/` has the Library's, Favorites', the store's, the paths' and opening files' (19).
- **`npm run lint`:** ESLint over the pages, tests and scripts. CI (`.github/workflows/ci.yml`) runs lint and both test suites on every PR.
- **`npm run preview`:** serves `web/` on http://localhost:8765 with a stand-in for `window.__TAURI__` (`scripts/preview/fake-tauri.js`). Files live in localStorage, and dialogs answer from globals (`__nextOpen`, `__nextSave`, `__nextChoice`, …). Drive menu items with `__menu('save')`, and read what the page asked Tauri to do in `__log`. Open it in Claude Code's browser pane. The fake's header comment explains it all.
- **The preview server reads `fake-tauri.js` once at start:** after changing it, stop and start the preview. Its seeded data lives in the browser's localStorage (`fakefs:…`, `fakelibrary`, …); clear a key to reseed it.
- **The bundled app:** `npm run build:mac` (a release build for both Mac architectures: several minutes, and about 1.5 GB more in `src-tauri/target/`; the Intel target is installed since 2026-11-27). The `.app` and `.dmg` land in `src-tauri/target/universal-apple-darwin/release/bundle/`. `build:mac` stays ad-hoc signed (`signingIdentity: "-"` in `tauri.conf.json`; Tauri skips notarizing without the `APPLE_*` variables); `release:mac` is the signed one, and only the owner can run it (the owner's certificate and keychain). Launch the bundled binary the same way as the dev one (by PID, below). `qlmanage` on the `.app` hangs; check the icon with `iconutil -c iconset` instead.
- **The real app:** Claude Code's screen tools can't target a dev build's window, because it's a bare binary, not an `.app`. So test the pages with `npm run preview`, build and briefly launch the binary to catch startup errors, then ask the owner to try it, saying exactly what to click. Launch it as `./target/debug/ukegeeks-studio & pid=$!; sleep 6; kill $pid`. **Never `pkill` by name:** that also kills the owner's own `npm run dev`, which runs the same binary. Put the launch on a line of its own, not after `cd … && cargo build &&`: there `&` backgrounds the whole chain and `$!` is a subshell, not the app. The owner's `tauri dev` also rebuilds and restarts on Rust edits, so their running app may already have the branch's code.
- **Port 8765 taken** (another chat's preview): the server reads `PORT`, so `PORT=8766 npm run preview` works.
- **Commands for the owner:** the desktop app's `!` shell doesn't load their profile, so cargo isn't on its PATH. Give them `cd ~/Code/UkeGeeks/ugs-ukegeeks-studio && PATH="$HOME/.cargo/bin:$PATH" npm run dev`.
- **Windows:** CI's `windows` job (UGS-0047) compiles and tests the Windows code and builds an unsigned installer (the run's Artifacts). It has never been *run* on Windows by a person yet.

## Tauri lessons (2.12.5; checked, don't relearn)

- **Page scripts:** `web/` is plain static files with no bundler. `app.withGlobalTauri` gives `window.__TAURI__.{core,dialog,fs,window,event}`, and the pages are ES modules.
- **Folder access:**
  - The Open dialog grants the picked folder plus the files directly in it, for one run of the app. That grant doesn't cover dotfiles on macOS, which is why temp files are `<song>.<hex>.ugs-tmp`.
  - The Save dialog grants just the chosen file. Writing next to such a file goes through Rust (`save_song_file`).
  - Recent folders are granted again at startup by `recent.rs`.
- **App commands:** commands the app defines itself (`#[tauri::command]`) need no capability for local pages. Plugin and core commands do. Check permission names in `~/.cargo/registry/src/*/tauri-plugin-*-2.*/permissions/` and the tauri crate's `permissions/`, rather than guessing.
- **No windows on a Mac:** `RunEvent::ExitRequested { code: None }` comes when the last window closes; `prevent_exit()` keeps the app running. `RunEvent::Reopen { has_visible_windows }` (Mac only) is the Dock icon click.
- **Quitting:** the built-in Quit item and Dock > Quit (NSApp `terminate:`) end the app with no event. Quit is therefore a custom item that asks the page first, and Dock > Quit is caught by adding `applicationShouldTerminate:` to tao's app delegate. `RunEvent::ExitRequested { code: None }` only comes when the last window closes.
- **Closing:** once a page listens with `onCloseRequested`, the window closes only through `destroy()`.
- **Dialogs:** `dialog.message()` with `buttons: { yes, no, cancel }` returns the clicked label, and Esc returns the cancel label. `dialog.ask` uses the `dialog:allow-message` permission.
- **The page's own `<dialog>`:** its `close` event can come late or not at all in a background page, so answer from submit, `cancel` and button clicks instead.
- **Printing:** `window.print()` on a Mac prints with zero margins, which printers clip. `print_page` opens WKWebView's print sheet with half-inch margins.
- **Unsaved changes:** the editor's `onChange` says when the song changed; the dirty check compares `editor.getSong()` with the text right after mount (not the file's: a text box turns Windows line endings into `\n`). No timer.
- **The editor's API only:** `editor.js` uses `mount()`'s `save`/`onChange`/`editMenu` options and `editor.getSong()`/`setSong()`/`save()`/`setEditMenu()`/`openChordBuilder()`. Don't reach into the editor's page; its markup changes between versions.
- **Menu:** it's built in `setup()` (so Open Recent can be rebuilt), and menu calls are safe from any thread.
- **Events to one window:** `emit_to(label, …)` still reaches every page that listens with a plain `listen()`, which hears events sent to any target. Listen with `{ target: { kind: 'AnyLabel', label } }` to get only your window's events (and still the global ones from `emit`).
- **Window URLs:** `WebviewUrl::App("editor.html?x=1")` keeps the query string (it's joined onto the app URL).
- **Opening files on a Mac:** `RunEvent::Opened` for the files a launch was for comes *before* the app has finished launching, so before `setup()` has managed any state: `app.state::<T>()` panics there, and a panic in that Apple Event handler aborts the app (SIGABRT in `NSAppleEventManager`). `open_files.rs` keeps such files until the end of `setup()`.
- **Testing a bundle with `open -a`:** macOS hands the file to a running app with the same bundle ID, the owner's `npm run dev` included. Test a copy with its own `CFBundleIdentifier` (PlistBuddy, then `codesign --force --deep -s -`), stop it by PID, and back up `recent.json` first, since an opened song joins Open Recent. Crash reports are in `~/Library/Logs/DiagnosticReports/ukegeeks-studio-*.ips`.
- **The owner's `tauri dev` watches `src-tauri/`:** Rust or `Cargo.toml` edits rebuild and restart their running app, and can end it (2026-11-27).
- **Rust dependencies:** `objc2`, `serde` and `serde_json` are direct dependencies, but Tauri already builds them, so they cost nothing extra.

## Disk

About 42 GB free on 2026-11-27, with `src-tauri/target/` at 5.1 GB (universal release builds keep both architectures). Incremental dev builds take seconds. Say so before release builds or new Rust targets, and offer `cargo clean` in `src-tauri/` when space gets tight.

## Working notes from the last session

- **Public repos, public info only** (the owner's rule): never commit passwords, app-specific passwords, private keys, `.p12`/`.p8` files or API keys. Keep the team ID, legal name and Apple ID email out of docs too (they're in every signed app, but not here); use example values like `you@example.com` and `ABCDE12345`. The owner keeps private release notes outside the repo; don't go looking for them.
- **No angle-bracket placeholders in commands for the owner:** `<your Apple ID email>` got pasted literally into a keychain item. Use realistic example values and say what to replace. And `~` doesn't expand inside double quotes: write `"$HOME/…"`.
- **Art from the owner:** strip Adobe's `<metadata>` (XMP, Content Credentials links) from SVGs before committing. Never use Apple's logo or installer art, the Windows logo, or a 2×2 red/green/blue/yellow grid; our own drawings in their spirit are fine.
- **Away mode:** when the owner says they're away and to keep going, stack branches, push them and open PRs **based on `main`** (a PR based on another branch got merged into that branch after it had landed, and its commit missed `main`). Otherwise the owner pushes.

- **Merges:** the owner sometimes pushes a finished branch straight to `main` instead of opening a PR (tasks 0016, 0017, 0022), and deletes branches after merging. So check `git fetch` and `gh pr list` before assuming what's merged, and cut each new branch from `origin/main`.
- **PR numbers** in BACKLOG.md and CHANGELOG.md are a guess (the next number) until GitHub assigns one; fix them when they turn out different.
- **Two open branches that both add a row to the board and a CHANGELOG entry** conflict; stack the second on the first and say which to merge first.

## Open threads

- **The Edit window in the real app** hasn't been tried by the owner: where it opens (beside the song window), Cmd+S and Cmd+Z in it, and closing either window. The preview (`npm run preview`) pairs one song tab with one `edit-window.html` tab; open the second by hand, since the browser pane opens no new tabs.

- **Set lists** (after Favorites): named lists in the player's own order. `favorites.json` already keeps lists; it needs making, renaming and reordering them, and a sidebar section.
- **Task 0019, first-run welcome/tour:** after Favorites, so it shows the app as it will be.
- **Duplicate a songbook** (on the board under Later): the owner floated it with a "?"; confirm what's meant first. Copying needs somewhere the app may write.
- **Not tried in the real app by the owner yet,** as far as this session knows: search, the songbook right-click menu, songbook names, staying open on a Mac, and Favorites. Ask how they went.
- **Phase 3:** add a song from a pasted songsheet, using the editor's `ugsEditorPlus.reformat`.
- **After the beta (Phase 5, Later):** signing and notarizing in GitHub Actions instead of on the owner's Mac; Windows signing. The owner has done Microsoft's identity check (likely a Partner Center account), so the **Microsoft Store** is worth scoping as the Windows route (MSIX signed by the Store, or a signed `.exe`/`.msi`; check the current rules first). Then Tauri's updater.
- **Phase 6, iPad:** needs full Xcode (only the Command Line Tools are installed), `tauri ios init`, an App Store Connect record and TestFlight, and real app changes: no menu bar, folders through the document picker with saved access, one window. Scope it as its own items after the beta.
- **Editor 2.2.0** (2026-11-29, song-editor#36; 2.1.0 was #35) has UGS-0042's Transpose fix and the hooks for UGS-0053 and UGS-0054 (`setOptions()`, `singleColumn`, `toolbar`, menus under their buttons). Studio is on it; the Songbook and the site are still on 2.0.0: bump them and sync and deploy the site when convenient.
- **The editor is Buz's again** (2026-11-11; `~/Code/UkeGeeks/ugs-editor`). UGS-0034 gave the editor a host API, published as 2.0.0-beta.1. UGS-0033 prefixed the editor's class names (`ugsEditor-…`) and scoped its DOM lookups, published as 2.0.0-beta.4. UGS-0039's hooks came in beta.6. All of it is 2.0.0 since UkeGeeks 2026.12 (UGS-0040), which Studio and the Songbook use.

## From the code review (2026-11-11, UGS-0032)

Done in UGS-0034: Studio no longer reaches into the editor's page, and song titles with entities are no longer rewritten on save (the editor's box keeps the exact text). Done in UGS-0032: the reorganisation above, the shared JSON store, lint and CI, and three bugs (a stale song list after a save renamed a file, names holding HTML entities, a parse cache that never hit). Still open, most important first:

- **The Windows menu and paths compile and pass their tests in CI (UGS-0047) but have never been run** by a person on Windows.
- **No type checking of the pages.** `// @ts-check` with a `jsconfig.json` and the Tauri API's types would catch wrong command arguments; the editor's 2.0 types (`@ukegeeks/song-editor/browser`) can be used too.
- **`cargo clippy` and `cargo fmt` aren't installed** on this machine (`rustup component add clippy rustfmt`), so neither has been run. The code uses 2-space indentation, which needs a `rustfmt.toml` (`tab_spaces = 2`, `max_width = 120`) before `cargo fmt` is safe to run.
- **`npm audit`** reports a moderate advisory in `minimatch`, which only ESLint (a dev tool) uses; it goes away when ESLint updates.
