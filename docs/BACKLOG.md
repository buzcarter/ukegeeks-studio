# Backlog

One backlog for every UkeGeeks repo (Studio, the song editor, Song Formatter, the ACE extension, the Songbook, the website). Each item has one number, `UGS-NNNN`, that never changes when items are reordered, and says which repo(s) it touches. Work goes one item at a time, in order, unless a partner has taken an item (see "Agent collaboration" in [CLAUDE.md](../CLAUDE.md)).

An item's branch is `feature/ugs-NNNN_short-name` (or `bugfix/ugs-NNNN_…`), in whichever repo the work lands. Its PR updates this file (Doing → Done, with the PR number). The why behind the choices is in [DECISIONS.md](DECISIONS.md); the bigger phases in [ROADMAP.md](ROADMAP.md).

The next free number is **UGS-0062**.

## Doing

- **UGS-0061** (studio): the second beta, 0.2.0-beta.2: UGS-0052 to UGS-0060 for testers. This PR sets the version and writes the tester notes ([release-notes/v0.2.0-beta.2.md](release-notes/v0.2.0-beta.2.md)); the owner then builds (`npm run release:mac`, the `.exe` from CI) and creates the pre-release, as [RELEASING.md](RELEASING.md) "Publishing a beta" says.

## Next (in order; rearrange freely)

The editor is Buz's again (2026-11-11), so its items are ordered here with Studio's, by what unblocks the app.

| ID | Repos | What | Depends on |
|---|---|---|---|
| UGS-0019 | studio | A first-run welcome or short tour, so a new player gets the most out of the app | |
| UGS-0027 | editor | Data-driven menus: build the toolbar and its drop-down menus from a data model (items, labels, icons, actions) instead of fixed markup | |

## Later

- Editor: the rest of its TypeScript roadmap, in order: `noUnusedLocals`, ES modules (the sources are still plain scripts joined in a fixed order), dropping LESS.
- **UGS-0028** (studio, editor): Studio adds and changes editor menus through an API (needs UGS-0027).
- Editor: replace the pseudo-select pickers (`<li><a href="#12">`, about 44 anchors) with real controls (`<select>`, radio groups or a keyboard-friendly listbox). Add `aria-expanded` to the toolbar once menu state is tracked in one place (UGS-0027). Needs a look in a browser: the look changes.
- Duplicate a songbook (owner's "Duplicate(?)", 2026-11-07): copy its songs to a new folder the player picks. Not yet: the app may only write where it's pointed, so it needs its own "where does the copy go" step; confirm what's wanted first.
- Set lists (after Favorites, UGS-0018): named lists of songs from any songbook, in an order of the player's own ("Tuesday jam", "Open mic"), in the sidebar under Favorites. `favorites.json` already keeps lists; this adds making, renaming and reordering them.
- Phase 3: add a song from a pasted songsheet.
- Phase 4: make the songbook (one PDF), and a Songbook menu with it.
- **UGS-0057** (studio): PDF songs through pdf.js (Mozilla's PDF reader, Apache-2.0, about 2–3 MB) instead of the web view's own viewer: the same on every platform (Android's web view shows no PDFs at all), search inside PDFs made from text (scanned ones have none: say only their titles are searched), and titles and artists from the PDF's own metadata when its file name has none. After UGS-0056; about 1.5–2 days.
- **UGS-0058** (studio; with Phase 4): PDF songs in the songbook PDF beside the ChordPro ones, merged with a PDF library (pdf-lib in JavaScript, or lopdf in Rust). About a day on top of Phase 4.
- **UGS-0055** (editor, studio; with Phase 4): paper size and orientation, portrait or landscape, as one setting for the on-screen sheet, Print and the songbook PDF. On screen it's two more of the editor's `paper` widths (landscape Letter and A4) and a choice in Settings > Songsheet. Printing is the real work: the print CSS has to ask for the orientation (`@page { size: landscape }`), and the Mac's WebKit and Windows' WebView2 need checking, so the screen never shows landscape while the printout comes out portrait. Until then, landscape is the Print dialog's choice.
- Phase 5, after the first beta (UGS-0048): signing and notarizing in GitHub Actions (certificates as secrets) instead of on the owner's Mac; Windows signing (scope the Microsoft Store first, since the owner has done Microsoft's identity check; Azure Trusted Signing is the other route); Tauri's updater.
- Phase 6: iPad, with toolbar buttons for what the menus do.

## Done

| ID | Repos | What | PR |
|---|---|---|---|
| UGS-0060 | studio | Right-click a song (ChordPro or PDF, in a songbook, All Songs, Favorites or search): Open, Rename File… and Show in Finder (Explorer on Windows). Rename File… changes only the file's name: its extension stays, letters files can't hold are dropped, another file's name (ignoring case) is refused, a star and its Open Recent item follow it; an open song comes forward and is asked to be closed first | this PR |
| UGS-0059 | studio | Only the player renames song files: saving no longer renames a song's file when its title or artist changed, and Settings loses "Rename a song's file when its title or artist changes" (a songbook may hold versions of a song in other keys or arrangements under names of their own). New songs are still named by "Name song files". Renaming is the player's, with UGS-0060 | this PR |
| UGS-0056 | studio | Songbooks of ChordPro and PDF songs (step 1 of 3; UGS-0057 and UGS-0058 are the rest). PDF songs are listed in songbooks, All Songs and Favorites with a "PDF" tag, merged in by title; their titles and artists come from the file name, read as Settings names files ("Title - Artist.pdf"); search finds them by title and artist. Opening one shows it in its own window (pdf.html) in the web view's own PDF viewer, with a bar to star it, show its songbook and open it in the system's PDF app (also File > Print…). Settings > Song files has a `.pdf` box (on by default). Not for PDFs: editing, transposing, Songsheet options, Open Recent, opening from Finder | this PR |
| UGS-0054 | editor, studio | Editor 2.2.0: toolbar menus open under their buttons (they had fixed positions, so with 2.1.0's `toolbar` option the menus after a hidden item pointed at nothing; the unused `.hasSongbookLink` positions are gone), and `toolbar: { logo: false }`. Studio moves to 2.2.0 and leaves out the "Uke Geeks Song-a-Matic" title | song-editor#36, this PR |
| UGS-0053 | editor, studio | The editor's Options move to Settings. Editor 2.1.0 adds opt-in hooks: `editor.setOptions()`, a `singleColumn` option (ignore `{column_break}`) and `mount()`'s `toolbar` option; it also releases UGS-0042. Studio moves to 2.1.0, adds Settings > Songsheet (page width, the window's by default: no paper edge; hide chord brackets, one column, diagrams A to Z, no diagrams for common chords and their list; kept as `songsheet` in settings.json, named as the editor's options), applies it when a song opens and to open songs when it changes, and leaves out the toolbar's Options and "?" (its links move to the Help menu). [DECISIONS.md](DECISIONS.md) "Studio and the editor: hooks only" lists every hook Studio uses and what it means for iPad and Android | song-editor#35, this PR |
| UGS-0052 | studio | Library polish: the song list scrolls on its own (the header, sidebar and search box stay put; the sidebar scrolls only when it overflows); a ☆ shows only while the pointer is on its song, a ★ always, both hanging in the left margin so titles line up with the search box; a search that finds nothing in a songbook or Favorites offers "Search all songs.", which selects All Songs and runs the same search; song windows lose the songbook bar in the lower right (the title names it), keeping only the few-second "Saved…" message | this PR |
| UGS-0051 | studio | A new [HANDOFF.md](HANDOFF.md) for after Phase 5's first pass: the published beta and how to make the next one, the code map, tests and disk brought up to date, working notes (public info only, no pasteable placeholders, art and logo rules, away mode), what comes after the beta | this PR |
| UGS-0048 | studio | Phase 5, the first beta for testers: version 0.2.0-beta.1, tester notes ([release-notes/v0.2.0-beta.1.md](release-notes/v0.2.0-beta.1.md)) and how to publish a beta ([RELEASING.md](RELEASING.md)); published by the owner on 2026-11-27 as the [v0.2.0-beta.1](https://github.com/buzcarter/ukegeeks-studio/releases/tag/v0.2.0-beta.1) pre-release, with the signed `.dmg` and the unsigned `.exe` | #37 |
| UGS-0050 | studio | The README for testers: the app icon, Download for macOS and Download for Windows buttons (the Scriptasaurus climbing out of a cardboard box with a down arrow; our own drawings, since Apple's and Microsoft's logos and installer art are theirs), a Library screenshot, then installing, what it does (with screenshots), Getting started; building from source comes last. Screenshots in `docs/images/`, 880px wide | #38, and the buttons' PR |
| UGS-0046 | studio | Mac signing and notarization: `npm run release:mac` finds the Developer ID certificate, builds the universal app and `.dmg`, has Tauri sign (hardened runtime), notarize and staple the app, notarizes and staples the `.dmg`, then checks both (`codesign`, `spctl`: "Notarized Developer ID", `stapler`). The password stays in the keychain. One-time setup in [RELEASING.md](RELEASING.md); the first real run passed on 2026-11-27 | #35, #36 |
| UGS-0047 | studio | Windows CI: a `windows-latest` job runs `cargo test` and builds an unsigned NSIS installer (`UkeGeeks Studio_<version>_x64-setup.exe`, about 3 MB), kept as the run's `ukegeeks-studio-windows` artifact. The Windows code (menus, paths, single-instance) compiled and its 19 tests passed on the first run, with no warnings | #34 |
| UGS-0045 | studio | Double-clicking a song opens it: `.cpm` belongs to Studio (its own type, `org.ukegeeks.cpm`, a kind of plain text), and `.cho`, `.chopro`, `.chordpro`, `.chord`, `.crd` list it under Open With. On a Mac `RunEvent::Opened` (files sent before the app has started wait for `setup()`); on Windows and Linux the command line, and a second launch hands its files to the running app (tauri-plugin-single-instance). Each song opens on its own, as with File > Open… | #33 |
| UGS-0044 | studio | The Mac bundle: `npm run build:mac` makes a universal (Apple Silicon + Intel) `UkeGeeks Studio.app` and `.dmg` (about 25 MB and 9 MB), ad-hoc signed with the hardened runtime until UGS-0046; Music category, macOS 11 or later, copyright and licence. `tauri.conf.json` also lists NSIS for Windows (UGS-0047) | #32 (merged into #31's branch after #31 had landed, so it reached `main` with #33) |
| UGS-0043 | studio | App icon: the Maestro Saurus, drawn from the favicon's SVG (`src-tauri/icons/source/maestro-saurus.svg`) by `npm run icons`. On a Mac, on cream inside Apple's rounded-square grid (macOS 26 puts other shapes in a grey tile); on Windows (`icon.ico`), the art full-bleed. A cream tile was the owner's pick over pale wood and white | #31 |
| UGS-0049 | formatter | Default branch renamed `master` → `main` on GitHub (2026-11-27); CI (`runTests.yml`) and the demo deploy (`publishDemo.yml`) follow it, and so do the README and Studio's `CLAUDE.md` | song-formatter#42 |
| UGS-0042 | editor | Transpose keeps text typed since the last Update (the Edit Song box or Fullscreen); each choice still counts from the original key. Unreleased: Studio gets it with the next editor release | song-editor#34 |
| UGS-0041 | studio | Rough edges: window titles, Open Recent and the unsaved-changes question show a song's title decoded (`Rock & Roll`, not `Rock &amp; Roll`); Open Recent hides songs on an unplugged drive instead of forgetting them; the Edit window has a help panel (shortcuts and snippets, with Mac keys on a Mac) | #29 |
| UGS-0040 | all | **UkeGeeks 2026.12**: Song Formatter 1.0.0 and Song Editor 2.0.0 (stable, npm `latest`), Songbook 2.0.0, Studio 0.1.0 (one version in package.json, Cargo and Tauri), ukegeeks.org re-synced. Also lands three Studio commits #26 missed: the move to editor beta.6 (without it `main` declared beta.4, which has no `setEditMenu()`) and two docs fixes | song-formatter#40, song-editor#32, UkeGeeks#42, #27 |
| UGS-0035 | songbook | The Songbook on Song Editor 2.x: beta.6, its login page, New Song dialog and PHP song page on the `ugsEditor-` class names, the Edit Song box keeping a song's exact text, and the package renamed `@ukegeeks/songbook` | UkeGeeks#40, #41 |
| UGS-0039 | editor, studio | Edit is Studio's own menu (Edit Song, Define Chords, Open Songbook, Favorite), through new editor hooks that change nothing for other pages: `editMenu`, `setSong()`, `openChordBuilder()`. Edit Song opens the Ace editor in a window of its own, and the songsheet follows as you type except mid-command (an open `[` or `{`). The corner ☆ is gone. Studio is on `@ukegeeks/song-editor` 2.0.0-beta.6, the release with these hooks | song-editor#30 (and #31, the version bump), #26 |
| UGS-0038 | editor | Chord Builder: clicking a chord's mini-diagram opens that chord; the builder on its own bundle, tested part by part (2.0.0-beta.5) | song-editor#28 |
| UGS-0037 | studio | The search box searches only what the sidebar has selected: the open songbook, Favorites (starred songs), or All Songs (every songbook). Its placeholder and results say which | #26 |
| UGS-0036 | studio | A song window has no Close button in its corner bar (the red button and Cmd+W close it), and its title reads "Title - Artist (Songbook)" | #25 |
| UGS-0033 | editor, studio | Keep the editor inside its own box: its 75 generic class names (`.overlay`, `.isHidden`, `.active`…) start with `ugsEditor-`, and its DOM lookups stay inside the mounted element. Published as `@ukegeeks/song-editor` 2.0.0-beta.4 (the same code as beta.2; there is no beta.3). Studio uses none of the old names, so its half was a check: the pages, the menus, the Chord Builder, Fullscreen and Save work on it, and only three CSS comments needed the new names | song-editor#26 (and #27, the version bump), #25 |
| UGS-0034 | editor, studio | A host API on `mount()`: `editor.save()` and an `onChange` option, published as `@ukegeeks/song-editor` 2.0.0-beta.1 (with UGS-0025's breaking markup). Studio's editor page uses it and no longer clicks `#saveBtn`, reads Ace or polls for "Edited" | song-editor#25, #23, and the version bump's PR |
| UGS-0032 | studio | Code review, reorganisation and fixes: shared modules in `web/js/lib/`, `lib.rs` split up, one safe store for the JSON files, ESLint and CI, a stale song list after a rename, names holding HTML entities. What's left is in [HANDOFF.md](HANDOFF.md), "From the code review" | #22 |
| UGS-0030 | editor | `noUncheckedIndexedAccess` on, and the 107 errors it showed fixed | song-editor#24 |
| UGS-0024 | studio | Songbook feedback: top-bar actions collapsed into a + menu, the New Song filename shown and customizable, the songbook list refreshes when songs are created | #21 |
| UGS-0031 | studio | Library sidebar feedback (2026-11-09 user test): All Songs, "!" for unreadable folders, Open Folder / Change Folder… / Bundle all as PDF (disabled) in the right-click menu, no +/− buttons, confirm before removing | #20 |
| UGS-0029 | editor | The same agent-collaboration and never-push rules in the editor's `CLAUDE.md`, so a partner's Claude sees them | song-editor#23 |
| UGS-0026 | studio | This shared backlog and the agent-collaboration rules | #20 |
| UGS-0025 | editor | Editor cleanup: no `ugs`/`ugsEditorPlus` prefixes, the page HTML in `src/templates/editor.html`, action controls and toolbar as `<button>`s, no `hgroup`. Breaking, so it ships as 2.0.0 (version and changelog not yet bumped) | song-editor#21 |
| UGS-0018 | studio | Favorites: a ☆ on every song (list, search results, song windows); Favorites at the top of the sidebar lists starred songs from every songbook. Kept in `favorites.json` as lists, ready for set lists | #20 |
| UGS-0023 | studio | A new handoff after the Library (docs/HANDOFF.md) | #19 |
| UGS-0017 | studio | Search the Library by title, artist or lyrics: a search box above the song list (Cmd+F), across every songbook | pushed to `main` |
| UGS-0022 | studio | A songbook's right-click menu: Open, New Song… (in that songbook), Rename…, Remove from Library | pushed to `main` |
| UGS-0021 | studio | Songbook names: asked when a folder is added (folders are often just "songs" or "cpm"), Rename… in the sidebar | #18 |
| UGS-0020 | studio | On a Mac, the app stays running when its last window closes; clicking the Dock icon brings back the Library (elsewhere it still quits) | #17 |
| UGS-0013 | studio | The Library: songbook folders in a sidebar beside the song list (`library.json`); Add Songbook to Library… replaces Open Songbook…; Open Recent lists songs only. Printing a whole songbook stays in Phase 4 | #16 |
| UGS-0016 | studio | Each song in its own window: several songs open at once, to compare and copy between; a song from outside the Library opens the same way | pushed to `main`; fixes #15 |
| UGS-0015 | studio | CHANGELOG.md, a new handoff (docs/HANDOFF.md), `npm run preview` (the pages in a browser with a fake Tauri) | #14 |
| UGS-0014 | studio | Unsaved changes asks Save & … (Save & Close, Save & Quit, Save & Open…), Discard Edits, or Continue Editing (Esc); a failed save stays on the song | #10 |
| UGS-0012 | studio | The Song-a-Matic's faux-wood look for the app's own pages and dialogs (`web/css/wood.css`) | #13 |
| UGS-0011 | studio | File names follow song titles: a naming setting, and saving a song whose title or artist changed renames its file (never over another) | #12 |
| UGS-0010 | studio | File > Print… (Cmd+P): one song, with the editor's print styles; half-inch margins on a Mac | #11 |
| UGS-0009 | studio | File > New Song… (Cmd+N) and a New Song… button on the song list: title and artist, then "Title - Artist.cpm" in the open songbook | #9 |
| UGS-0008 | studio | File > Open… for one song on its own; Save As switches to the new file | #8 |
| UGS-0007 | studio | Settings window (Cmd+,): song file types, reopening the last songbook | #7 |
| UGS-0006 | studio | Menus for 1.0: View, Help, Windows layout; DECISIONS.md | #6 |
| UGS-0005 | studio | File > Open Recent, kept across launches | #5 |
| UGS-0004 | studio | App menu; Save As; Quit asks about unsaved changes | #4 |
| UGS-0003 | studio | `.cpm` songs; unsaved changes ("Edited", ask before closing) | #3 |
| UGS-0002 | studio | Mac prototype: open a folder, list, edit, save | #2 |
| UGS-0001 | studio | Project notes: README, CLAUDE.md, roadmap, handoff | #1 |

UGS-0001 to UGS-0008 were numbered afterwards, by their PRs. Everything above was numbered per repo before this file existed; those numbers are now the UGS numbers.
