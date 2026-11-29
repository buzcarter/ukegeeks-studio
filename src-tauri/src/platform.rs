//! What each OS does its own way.

use std::process::Command;

/// Opens a web address in the default browser, or a folder in Finder (Explorer, the
/// file manager). Callers pass fixed addresses or folders of the Library, never text
/// straight from a page.
pub fn open(target: &str) -> std::io::Result<()> {
  let opener = if cfg!(target_os = "macos") {
    "open"
  } else if cfg!(target_os = "windows") {
    "explorer"
  } else {
    "xdg-open"
  };
  Command::new(opener).arg(target).spawn().map(|_| ())
}

/// Shows a file selected in Finder (Explorer, the file manager): a song of the Library,
/// never a path straight from a page.
pub fn reveal(path: &std::path::Path) -> std::io::Result<()> {
  if cfg!(target_os = "macos") {
    Command::new("open").arg("-R").arg(path).spawn().map(|_| ())
  } else if cfg!(target_os = "windows") {
    // one argument: "/select," and the path, together
    let mut select = std::ffi::OsString::from("/select,");
    select.push(path);
    Command::new("explorer").arg(select).spawn().map(|_| ())
  } else {
    let folder = path.parent().unwrap_or(path);
    Command::new("xdg-open").arg(folder).spawn().map(|_| ())
  }
}
