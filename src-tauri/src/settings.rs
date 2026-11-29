//! The app's settings, kept in `settings.json` in the app's config folder (next to
//! recent.json) and read and written by the pages through `settings_get` and
//! `settings_set`. The Settings window (web/settings.html) is opened from the menu:
//! UkeGeeks Studio > Settings… on a Mac, File > Settings… on Windows (Cmd/Ctrl+,).
//!
//! When the settings change, every window gets a `studio://settings` event with
//! them, so the song list can list the songs again and song windows redraw.
//!
//! `songsheet` holds how songs are shown: its fields are named as the editor's options
//! (`@ukegeeks/song-editor`'s `ugsEditorPlus.options`), so the pages pass it to the
//! editor as it is, with `mount()` and `editor.setOptions()`.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::store;

const FILE: &str = "settings.json";

const SETTINGS_EVENT: &str = "studio://settings";
pub const SETTINGS_WINDOW: &str = "settings";

/// Song file extensions the song list may show. ".txt" also covers the Songbook's
/// ".cpm.txt" (the pages add it). The rest are ChordPro's other common extensions
/// (chordpro.org); ".cho" is ChordPro's recommended default.
pub(crate) const KNOWN_EXTENSIONS: [&str; 8] = [".cpm", ".txt", ".cho", ".crd", ".chopro", ".chord", ".chordpro", ".pro"];

/// How song files are named from their title and artist (the pages build the names).
const FILE_NAMINGS: [&str; 3] = ["title-artist", "title", "artist-title"];

/// Song Formatter's own list of chords "everyone knows" (its settings.commonChords).
const COMMON_CHORDS: &str = "A, B, C, D, E, F, G, Am";
/// Longer than any list of chord names anyone types
const MAX_COMMON_CHORDS: usize = 500;
/// The editor's page widths: a sheet of paper, or the whole window
const PAPERS: [&str; 3] = ["screen", "letter", "a4"];

/// How songs are shown: the editor's Options menu, moved to Settings (UGS-0053).
/// The defaults are the editor's (and Song Formatter's), except `paper`: a song
/// window fills itself rather than showing the edge of a sheet of paper.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Songsheet {
  /// chord names in the lyrics without their [brackets]
  pub hide_chord_enclosures: bool,
  /// reference diagrams in A–Z order, not the song's
  pub sort_alphabetical: bool,
  /// no reference diagrams for the chords in common_chords
  pub ignore_common_chords: bool,
  /// "A, B, C": the chords ignore_common_chords leaves out
  pub common_chords: String,
  /// one column, whatever the song's {column_break}s say
  pub single_column: bool,
  /// page width, one of PAPERS: "screen" (the window's), "letter" or "a4" (a sheet's)
  pub paper: String,
}

impl Default for Songsheet {
  fn default() -> Self {
    Songsheet {
      hide_chord_enclosures: true,
      sort_alphabetical: false,
      ignore_common_chords: false,
      common_chords: COMMON_CHORDS.into(),
      single_column: false,
      paper: PAPERS[0].into(),
    }
  }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
  /// which song files the list shows, from KNOWN_EXTENSIONS
  pub song_extensions: Vec<String>,
  /// select the Library's last-used songbook when the app starts
  pub reopen_last_songbook: bool,
  /// how new songs are named: one of FILE_NAMINGS
  pub file_naming: String,
  /// list PDF songsheets in songbooks too (shown as they are, not edited)
  pub pdf_songs: bool,
  /// how songs are shown (the editor's options)
  pub songsheet: Songsheet,
}

impl Default for Settings {
  fn default() -> Self {
    Settings {
      song_extensions: vec![".cpm".into()],
      reopen_last_songbook: true,
      file_naming: FILE_NAMINGS[0].into(),
      pdf_songs: true,
      songsheet: Songsheet::default(),
    }
  }
}

impl Settings {
  /// Known extensions only, in KNOWN_EXTENSIONS order, at least one; a known naming.
  fn cleaned(mut self) -> Self {
    let wanted: Vec<String> = self.song_extensions.iter().map(|ext| ext.to_lowercase()).collect();
    self.song_extensions = KNOWN_EXTENSIONS
      .iter()
      .filter(|ext| wanted.iter().any(|w| w == *ext))
      .map(|ext| ext.to_string())
      .collect();
    if self.song_extensions.is_empty() {
      self.song_extensions = Settings::default().song_extensions;
    }
    if !FILE_NAMINGS.contains(&self.file_naming.as_str()) {
      self.file_naming = FILE_NAMINGS[0].into();
    }
    let chords = self.songsheet.common_chords.trim();
    self.songsheet.common_chords = chords.chars().take(MAX_COMMON_CHORDS).collect();
    if !PAPERS.contains(&self.songsheet.paper.as_str()) {
      self.songsheet.paper = PAPERS[0].into();
    }
    self
  }
}

pub struct SettingsState(Mutex<Settings>);

pub fn load(app: &AppHandle) -> SettingsState {
  let settings: Settings = store::read(app, FILE).unwrap_or_default();
  SettingsState(Mutex::new(settings.cleaned()))
}

#[tauri::command]
pub fn settings_get(state: State<SettingsState>) -> Settings {
  state.0.lock().unwrap().clone()
}

/// Saves new settings and tells every window. Returns them as kept (cleaned up).
#[tauri::command]
pub fn settings_set(app: AppHandle, state: State<SettingsState>, settings: Settings) -> Result<Settings, String> {
  let settings = settings.cleaned();
  store::write(&app, FILE, &settings)?;
  *state.0.lock().unwrap() = settings.clone();
  if let Err(err) = app.emit(SETTINGS_EVENT, &settings) {
    eprintln!("[studio] can't send the new settings: {err}");
  }
  Ok(settings)
}

/// Shows the Settings window, opening it if needed.
pub fn show_window(app: &AppHandle) {
  if let Some(window) = app.get_webview_window(SETTINGS_WINDOW) {
    let _ = window.unminimize();
    let _ = window.set_focus();
    return;
  }
  let built = WebviewWindowBuilder::new(app, SETTINGS_WINDOW, WebviewUrl::App("settings.html".into()))
    .title("Settings")
    .inner_size(520.0, 840.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .build();
  if let Err(err) = built {
    eprintln!("[studio] can't open Settings: {err}");
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_old_settings_file_gets_the_songsheet_defaults() {
    let old = r#"{"songExtensions":[".cpm"],"reopenLastSongbook":false,"fileNaming":"title","renameWithTitle":true}"#;
    let settings: Settings = serde_json::from_str(old).unwrap();
    assert!(!settings.reopen_last_songbook);
    assert_eq!(settings.songsheet, Songsheet::default());
    // renameWithTitle (Studio no longer renames files itself) is read and dropped
    assert!(!serde_json::to_string(&settings).unwrap().contains("renameWithTitle"));
  }

  #[test]
  fn the_songsheet_uses_the_editors_option_names() {
    let json = serde_json::to_value(Settings::default()).unwrap();
    let sheet = json["songsheet"].as_object().unwrap();
    let mut names: Vec<&str> = sheet.keys().map(String::as_str).collect();
    names.sort();
    assert_eq!(names, ["commonChords", "hideChordEnclosures", "ignoreCommonChords", "paper", "singleColumn", "sortAlphabetical"]);
  }

  #[test]
  fn the_common_chords_are_trimmed_and_kept_short() {
    let mut settings = Settings::default();
    settings.songsheet.common_chords = format!("  C, G {}", "x".repeat(MAX_COMMON_CHORDS));
    let cleaned = settings.cleaned();
    assert!(cleaned.songsheet.common_chords.starts_with("C, G"));
    assert_eq!(cleaned.songsheet.common_chords.chars().count(), MAX_COMMON_CHORDS);
  }

  #[test]
  fn an_unknown_paper_is_the_window() {
    let mut settings = Settings::default();
    settings.songsheet.paper = "legal".into();
    assert_eq!(settings.cleaned().songsheet.paper, "screen");
  }
}
