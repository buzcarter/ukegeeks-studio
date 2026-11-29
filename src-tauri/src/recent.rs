//! Recent songs: File > Open Recent, kept across launches in `recent.json` in the
//! app's config folder (~/Library/Application Support/org.ukegeeks.studio/ on a Mac).
//! Songbooks used to be listed too; they live in the Library now (library.rs), which
//! starts from them (`take_songbooks`).
//!
//! Folder access normally lasts one run of the app: the Open dialog adds the folder
//! to the fs plugin's scope. At startup the folders in this list are added again, so
//! a recent song opens without the dialog. Only folders the dialog already
//! allowed get into the list (`recent_add_song` checks), so the pages can't use
//! it to reach other folders. Clearing the menu takes the folders out of the list,
//! and the next launch no longer allows them.
//!
//! A song whose file isn't there (an unplugged drive, a folder moved away) stays in
//! the list but is left out of the menu, and shows again once the file is back; only
//! Clear Menu, or ten newer songs, take it out.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use tauri::menu::{IsMenuItem, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, State, Wry};
use tauri_plugin_fs::FsExt;

use crate::paths::{folder_name, same_path};
use crate::store;

const FILE: &str = "recent.json";

const MAX_ITEMS: usize = 10;

const SONG_ID: &str = "recent-song-";
const CLEAR_ID: &str = "recent-clear";

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct RecentSong {
  pub folder: String,
  pub filename: String,
  pub title: String,
  /// opened on its own (File > Open…): the app may read the file, not its folder
  #[serde(default)]
  pub single: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Recent {
  /// most recent first; only until the Library takes them (`take_songbooks`)
  #[serde(default)]
  pub songbooks: Vec<String>,
  #[serde(default)]
  pub songs: Vec<RecentSong>,
}

pub struct RecentState {
  list: Mutex<Recent>,
  menu: Mutex<Option<Submenu<Wry>>>,
}

/// Reads the list and allows its folders again. Songs whose files are missing stay
/// in it (the menu hides them), so an unplugged drive doesn't lose them.
pub fn load(app: &AppHandle) -> RecentState {
  let recent: Recent = store::read(app, FILE).unwrap_or_default();

  let scope = app.fs_scope();
  let folders = recent.songbooks.iter().chain(recent.songs.iter().filter(|s| !s.single).map(|s| &s.folder));
  for folder in folders {
    // as the Open dialog does: the folder and the files directly in it
    if let Err(err) = scope.allow_directory(folder, false) {
      eprintln!("[studio] can't allow recent folder {folder}: {err}");
    }
  }
  // songs opened on their own: just the file, as the Open dialog does
  for song in recent.songs.iter().filter(|s| s.single) {
    if let Err(err) = scope.allow_file(Path::new(&song.folder).join(&song.filename)) {
      eprintln!("[studio] can't allow recent song {}: {err}", song.filename);
    }
  }

  RecentState { list: Mutex::new(recent), menu: Mutex::new(None) }
}

/// The recent songbooks from before the Library, most recent first; they're taken
/// out of recent.json, so the Library starts from them only once.
pub fn take_songbooks(app: &AppHandle, state: &RecentState) -> Vec<String> {
  let mut recent = state.list.lock().unwrap();
  let songbooks = std::mem::take(&mut recent.songbooks);
  if !songbooks.is_empty() {
    store::write_or_log(app, FILE, &*recent);
  }
  songbooks
}

/// Labels for the menu; when two are the same, each gets its folder's name (or
/// for songbooks, the parent folder's) after a dash.
fn labels(names: &[String], extras: &[String]) -> Vec<String> {
  names
    .iter()
    .zip(extras)
    .map(|(name, extra)| {
      let twins = names.iter().filter(|other| *other == name).count() > 1;
      if twins { format!("{name} — {extra}") } else { name.clone() }
    })
    .collect()
}

/// The File > Open Recent submenu, filled in by `refresh_menu`.
pub fn build_submenu(app: &AppHandle, state: &RecentState) -> tauri::Result<Submenu<Wry>> {
  let submenu = Submenu::new(app, "Open Recent", true)?;
  *state.menu.lock().unwrap() = Some(submenu.clone());
  refresh_menu(app, state);
  Ok(submenu)
}

fn refresh_menu(app: &AppHandle, state: &RecentState) {
  let Some(submenu) = state.menu.lock().unwrap().clone() else { return };
  let recent = state.list.lock().unwrap().clone();
  if let Err(err) = fill_submenu(app, &submenu, &recent) {
    eprintln!("[studio] can't update Open Recent: {err}");
  }
}

/// The songs the menu shows, with their place in the list (their menu id): those
/// whose file is there now.
fn shown_songs(songs: &[RecentSong], exists: impl Fn(&RecentSong) -> bool) -> Vec<(usize, &RecentSong)> {
  songs.iter().enumerate().filter(|(_, song)| exists(song)).collect()
}

fn song_exists(song: &RecentSong) -> bool {
  Path::new(&song.folder).join(&song.filename).is_file()
}

fn fill_submenu(app: &AppHandle, submenu: &Submenu<Wry>, recent: &Recent) -> tauri::Result<()> {
  while submenu.remove_at(0)?.is_some() {}

  let mut items: Vec<Box<dyn IsMenuItem<Wry>>> = Vec::new();

  let shown = shown_songs(&recent.songs, song_exists);
  if !shown.is_empty() {
    let titles: Vec<String> = shown.iter().map(|(_, s)| s.title.clone()).collect();
    let folders: Vec<String> = shown.iter().map(|(_, s)| folder_name(&s.folder)).collect();
    for ((i, _), label) in shown.iter().zip(labels(&titles, &folders)) {
      items.push(Box::new(MenuItem::with_id(app, format!("{SONG_ID}{i}"), label, true, None::<&str>)?));
    }
    items.push(Box::new(PredefinedMenuItem::separator(app)?));
  }
  // hidden songs count too: Clear Menu forgets them as well
  let has_items = !recent.songs.is_empty();
  items.push(Box::new(MenuItem::with_id(app, CLEAR_ID, "Clear Menu", has_items, None::<&str>)?));

  for item in &items {
    submenu.append(item.as_ref())?;
  }
  Ok(())
}

fn update(app: &AppHandle, state: &RecentState, change: impl FnOnce(&mut Recent)) {
  {
    let mut recent = state.list.lock().unwrap();
    change(&mut recent);
    recent.songbooks.truncate(MAX_ITEMS);
    recent.songs.truncate(MAX_ITEMS);
    store::write_or_log(app, FILE, &*recent);
  }
  refresh_menu(app, state);
}

/// Handles an Open Recent item. Returns false for ids that aren't one.
pub fn on_menu_event(app: &AppHandle, id: &str) -> bool {
  let state = app.state::<RecentState>();
  let song = if id == CLEAR_ID {
    update(app, &state, |recent| *recent = Recent::default());
    return true;
  } else if let Some(i) = id.strip_prefix(SONG_ID).and_then(|i| i.parse::<usize>().ok()) {
    state.list.lock().unwrap().songs.get(i).cloned()
  } else {
    return false;
  };
  let Some(song) = song else { return true };
  // a recent song opens in its own window
  use crate::windows::{encode, open_song};
  let path = Path::new(&song.folder).join(&song.filename).to_string_lossy().into_owned();
  let url = if song.single {
    format!("editor.html?file={}", encode(&path))
  } else {
    format!("editor.html?folder={}&song={}", encode(&song.folder), encode(&song.filename))
  };
  if let Err(err) = open_song(app, &path, &url) {
    eprintln!("[studio] Open Recent: {err}");
  }
  true
}

/// The recent lists, for the pages.
#[tauri::command]
pub fn recent_list(state: State<RecentState>) -> Recent {
  state.list.lock().unwrap().clone()
}

/// Puts a song at the top of the list. Only a file directly in a folder the app may
/// already read, or (single) a file the app may read on its own.
#[tauri::command]
pub fn recent_add_song(
  app: AppHandle,
  state: State<RecentState>,
  folder: String,
  filename: String,
  title: String,
  single: bool,
) -> Result<(), String> {
  let bare = !filename.is_empty() && !filename.starts_with('.') && !filename.contains(['/', '\\']);
  let allowed = if single {
    app.fs_scope().is_allowed(Path::new(&folder).join(&filename))
  } else {
    app.fs_scope().is_allowed(&folder)
  };
  if !bare || !allowed {
    return Err(format!("not a song the app may open: {filename}"));
  }
  let title = if title.trim().is_empty() { "Untitled".into() } else { title };
  let song = RecentSong { folder, filename, title, single };
  update(&app, &state, |recent| {
    recent.songs.retain(|s| !(same_path(&s.folder, &song.folder) && s.filename == song.filename));
    recent.songs.insert(0, song);
  });
  Ok(())
}

/// A songbook song's file was renamed (right-click > Rename File…, UGS-0060): its
/// Open Recent item follows, keeping its place and title.
#[tauri::command]
pub fn recent_rename(app: AppHandle, state: State<RecentState>, folder: String, from: String, to: String) -> Result<(), String> {
  let bare = !to.is_empty() && !to.starts_with('.') && !to.contains(['/', '\\']);
  if !bare || !app.fs_scope().is_allowed(&folder) {
    return Err(format!("not a song the app may open: {to}"));
  }
  let known = state.list.lock().unwrap().songs.iter().any(|s| is_song(s, &folder, &from));
  if known {
    update(&app, &state, |recent| rename_song(recent, &folder, &from, &to));
  }
  Ok(())
}

/// A song of a songbook (not one opened on its own) by its folder and file
fn is_song(song: &RecentSong, folder: &str, filename: &str) -> bool {
  !song.single && same_path(&song.folder, folder) && song.filename == filename
}

/// `from` becomes `to`; an older item already called `to` goes (one item per file)
fn rename_song(recent: &mut Recent, folder: &str, from: &str, to: &str) {
  recent.songs.retain(|s| !is_song(s, folder, to));
  for song in recent.songs.iter_mut().filter(|s| is_song(s, folder, from)) {
    song.filename = to.to_string();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_renamed_song_keeps_its_place() {
    let mut recent = Recent { songbooks: vec![], songs: vec![song("a.cpm"), song("Rose.pdf"), song("c.cpm")] };
    rename_song(&mut recent, "/Volumes/Gig/songs/", "Rose.pdf", "Rose - Bette Midler.pdf");
    let names: Vec<&str> = recent.songs.iter().map(|s| s.filename.as_str()).collect();
    assert_eq!(names, ["a.cpm", "Rose - Bette Midler.pdf", "c.cpm"]);
    assert_eq!(recent.songs[1].title, "Rose.pdf", "the title stays");
  }

  #[test]
  fn a_song_opened_on_its_own_is_not_renamed() {
    let mut single = song("Rose.pdf");
    single.single = true;
    let mut recent = Recent { songbooks: vec![], songs: vec![single] };
    rename_song(&mut recent, "/Volumes/Gig/songs", "Rose.pdf", "Tulip.pdf");
    assert_eq!(recent.songs[0].filename, "Rose.pdf");
  }

  fn song(filename: &str) -> RecentSong {
    RecentSong { folder: "/Volumes/Gig/songs".into(), filename: filename.into(), title: filename.into(), single: false }
  }

  #[test]
  fn missing_songs_are_hidden_but_keep_their_menu_ids() {
    let songs = vec![song("a.cpm"), song("gone.cpm"), song("c.cpm")];
    let shown = shown_songs(&songs, |s| s.filename != "gone.cpm");
    let ids: Vec<usize> = shown.iter().map(|(i, _)| *i).collect();
    assert_eq!(ids, vec![0, 2]);
    assert_eq!(shown[1].1.filename, "c.cpm");
  }

  #[test]
  fn nothing_is_shown_while_the_drive_is_away() {
    let songs = vec![song("a.cpm"), song("b.cpm")];
    assert!(shown_songs(&songs, |_| false).is_empty());
  }
}
