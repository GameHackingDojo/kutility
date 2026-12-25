#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileDir {
  File,
  Directory,
}

#[allow(dead_code)]
impl FileDir {
  pub fn what(path: impl AsRef<std::path::Path>) -> Result<FileDir, Box<dyn std::error::Error>> {
    let path = path.as_ref();
    if !path.exists() {
      return Err("Invalid path".into());
    }

    if path.is_file() {
      Ok(FileDir::File)
    } else if path.is_dir() {
      Ok(FileDir::Directory)
    } else {
      Err("".into())
    }
  }

  /// deletes given PathBuf whather it's file or directory
  pub fn del_path(path: impl AsRef<std::path::Path>) -> Result<(), String> {
    let path = path.as_ref();
    if path.is_file() {
      if let Err(e) = std::fs::remove_file(path) {
        return Err(format!("File can't be deleted\n{}", e));
      }
    } else if path.is_dir() {
      if let Err(e) = std::fs::remove_dir_all(path) {
        return Err(format!("Directory can't be deleted\n{}", e));
      }
    }

    Ok(())
  }

  pub fn size(path: impl AsRef<std::path::Path>, follow_links: bool, ignore_errors: bool) -> Result<u64, Box<dyn std::error::Error>> {
    let mut total_size = 0;
    let mut walker = walkdir::WalkDir::new(path);

    if !follow_links {
      walker = walker.follow_links(false);
    }

    for entry in walker.into_iter() {
      match entry {
        Ok(entry) => {
          if entry.file_type().is_file() {
            match entry.metadata() {
              Ok(metadata) => total_size += metadata.len(),
              Err(e) if !ignore_errors => return Err(e.into()),
              _ => continue,
            }
          }
        }
        Err(e) if !ignore_errors => return Err(e.into()),
        _ => continue,
      }
    }

    Ok(total_size)
  }

  pub fn path_list(dir: impl AsRef<std::path::Path>) -> Result<Vec<std::path::PathBuf>, String> {
    let dir = dir.as_ref();

    if !dir.exists() {
      return Err("Directory doesn't exist".into());
    } else if !dir.is_dir() {
      return Err("Path is not a directory".into());
    }

    let mut files = Vec::new();
    // Don't follow symlinks by default    // Skip entries with errors
    for entry in walkdir::WalkDir::new(dir).follow_links(false).into_iter().filter_map(|e| e.ok()) {
      if entry.file_type().is_file() {
        files.push(entry.into_path());
      }
    }

    Ok(files)
  }

  /// Create `dir` and every missing parent. The directory existing is success.
  pub fn ensure_dir(dir: impl AsRef<std::path::Path>) -> Result<std::path::PathBuf, String> {
    let dir = dir.as_ref();
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    Ok(dir.to_path_buf())
  }

  /// Per-user cache directory for `app`, following the platform convention:
  /// `XDG_CACHE_HOME` on Linux, `LOCALAPPDATA` on Windows, `~/Library/Caches`
  /// on macOS. The directory is not created.
  pub fn cache_dir(app: impl AsRef<str>) -> Result<std::path::PathBuf, String> {
    let app = app.as_ref();

    #[cfg(target_os = "linux")]
    {
      let base = std::env::var("XDG_CACHE_HOME").map(std::path::PathBuf::from).or_else(|_| std::env::var("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))).map_err(|_| String::from("Failed to get the cache directory"))?;
      return Ok(base.join(app));
    }

    #[cfg(target_os = "windows")]
    {
      let base = std::env::var("LOCALAPPDATA").map(std::path::PathBuf::from).map_err(|_| String::from("Failed to get the cache directory"))?;
      return Ok(base.join(app));
    }

    #[cfg(target_os = "macos")]
    {
      let base = std::env::var("HOME").map(|h| std::path::PathBuf::from(h).join("Library").join("Caches")).map_err(|_| String::from("Failed to get the cache directory"))?;
      return Ok(base.join(app));
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
      return Err(String::from("Failed to get the cache directory"));
    }
  }

  pub fn config_dir() -> Result<std::path::PathBuf, String> {
    #[cfg(target_os = "linux")]
    {
      // Use XDG_CONFIG_HOME or default to ~/.config
      if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
        return Ok(std::path::PathBuf::from(xdg_config));
      }
      if let Ok(home) = std::env::var("HOME") {
        return Ok(std::path::PathBuf::from(home).join(".config"));
      }
    }

    #[cfg(target_os = "windows")]
    {
      if let Ok(appdata) = std::env::var("LOCALAPPDATA") {
        return Ok(std::path::PathBuf::from(appdata));
      }
      // Fallback to APPDATA if LOCALAPPDATA not available
      if let Ok(appdata) = std::env::var("APPDATA") {
        return Ok(std::path::PathBuf::from(appdata));
      }
    }

    #[cfg(target_os = "macos")]
    {
      if let Ok(home) = std::env::var("HOME") {
        return Ok(std::path::PathBuf::from(home).join("Library").join("Application Support"));
      }
    }

    // Fallback
    Err(String::from("Failed to get the config directory"))
  }
}
