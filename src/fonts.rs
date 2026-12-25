//! Installing a font archive that is bundled with the application.
//!
//! The archive is a zstd-compressed tar of font files. Where it comes from and
//! where it goes are the caller's business; this module only knows how to
//! unpack it once and how to make GTK's text stack see the result on each
//! platform:
//!
//! * Unix — fontconfig, by writing a `conf.d` snippet and refreshing the cache.
//! * Windows — Pango's DirectWrite font map, which ignores fontconfig, by
//!   handing each file to `pango_font_map_add_font_file`.

use std::path::Path;
#[cfg(target_os = "windows")]
use gtk4 as gtk;

/// Unpack `archive` (a zstd-compressed tar) into `dir`, unless `marker` already
/// exists there.
///
/// Returns whether this call did the extraction. The marker is written last, so
/// an interrupted extraction is retried rather than treated as done.
pub fn extract_bundle(archive: &[u8], dir: impl AsRef<Path>, marker: &str) -> Result<bool, String> {
  let dir = dir.as_ref();
  std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
  if dir.join(marker).exists() {
    return Ok(false);
  }

  let decoded = zstd::decode_all(archive).map_err(|e| format!("could not decompress the font archive: {e}"))?;
  let mut tar = tar::Archive::new(&decoded[..]);
  tar.unpack(dir).map_err(|e| format!("could not unpack into {}: {e}", dir.display()))?;
  std::fs::write(dir.join(marker), "").map_err(|e| format!("could not write {}: {e}", dir.join(marker).display()))?;
  Ok(true)
}

/// Make the fonts in `dir` visible to fontconfig.
///
/// Writes `conf_dir/conf_name` pointing at `dir` and refreshes the font cache.
/// Errors are reported through the return value; a machine with no fontconfig
/// simply gets `Ok(())` and no fonts, which is indistinguishable in practice
/// from any other failure to register.
#[cfg(not(target_os = "windows"))]
pub fn register_with_fontconfig(dir: impl AsRef<Path>, conf_dir: impl AsRef<Path>, conf_name: &str) -> Result<(), String> {
  let dir = dir.as_ref();
  let conf_dir = conf_dir.as_ref();
  std::fs::create_dir_all(conf_dir).map_err(|e| format!("could not create {}: {e}", conf_dir.display()))?;

  let conf = format!(
    r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>{}</dir>
</fontconfig>
"#,
    dir.display()
  );
  std::fs::write(conf_dir.join(conf_name), conf).map_err(|e| format!("could not write {}: {e}", conf_dir.join(conf_name).display()))?;
  let _ = std::process::Command::new("fc-cache").arg(dir).spawn();
  Ok(())
}

/// Register every `.ttf` in `dir` with the Pango font map GTK is using.
///
/// On Windows GTK uses Pango's DirectWrite backend, which ignores fontconfig
/// entirely, so [`register_with_fontconfig`] never makes a bundled family
/// selectable there. `pango_font_map_add_font_file` adds the files to the map
/// for the lifetime of the process.
#[cfg(target_os = "windows")]
pub fn register_with_pango(widget: &impl gtk::prelude::IsA<gtk::Widget>, dir: impl AsRef<Path>) -> Result<(), String> {
  use gtk::prelude::{FontMapExt, ObjectType, WidgetExt};

  // `pango_font_map_add_font_file` was added in Pango 1.56. pango-sys only
  // binds it behind its `v1_56` feature, which would raise the minimum Pango
  // version for every platform, so declare it directly. It is referenced only
  // here (Windows), where GTK links Pango 1.58+.
  unsafe extern "C" {
    fn pango_font_map_add_font_file(fontmap: *mut std::ffi::c_void, filename: *const std::ffi::c_char, error: *mut *mut std::ffi::c_void) -> std::ffi::c_int;
  }

  let map = widget.pango_context().font_map().ok_or_else(|| String::from("no Pango font map; bundled fonts left unregistered"))?;
  let raw = map.as_ptr() as *mut std::ffi::c_void;

  let dir = dir.as_ref();
  let entries = std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
  for entry in entries.flatten() {
    let path = entry.path();
    if !path.extension().map(|x| x.eq_ignore_ascii_case("ttf")).unwrap_or(false) {
      continue;
    }
    let Ok(cpath) = std::ffi::CString::new(path.to_string_lossy().as_bytes()) else { continue };
    unsafe { pango_font_map_add_font_file(raw, cpath.as_ptr(), std::ptr::null_mut()) };
  }
  map.changed();
  Ok(())
}
