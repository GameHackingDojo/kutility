pub struct Update;
#[allow(dead_code)]
impl Update {
  pub fn check_for_update(url: impl AsRef<str>) -> Result<bool, String> {
    let current_version = env!("CARGO_PKG_VERSION");
    let url = url.as_ref();

    let client = reqwest::blocking::Client::new();
    let response = client.get(url).header("User-Agent", "Rust-Reqwest").send().map_err(|e| format!("{}{}", ("Failed to send request: "), e))?;

    if !response.status().is_success() {
      return Err(format!("{}{:?}", ("Failed to fetch latest release: "), response.status()));
    }

    let json: serde_json::Value = response.json().map_err(|e| format!("{}{}", ("Failed to parse JSON: "), e))?;
    let tag_name = json["tag_name"]
      .as_str()
      .unwrap_or_else(|| {
        println!("{}", ("No tag_name found in JSON."));
        ""
      })
      .to_string();

    if tag_name.is_empty() {
      return Ok(false);
    }

    let update_available = match Self::compare_versions(&current_version, &tag_name) {
      core::cmp::Ordering::Less => {
        println!("{}{}", ("A new version is available: "), tag_name);
        true
      }
      core::cmp::Ordering::Equal => {
        println!("{}", ("You are using the latest version."));
        false
      }
      core::cmp::Ordering::Greater => {
        println!("{}", ("You are using a newer version than the latest release."));
        false
      }
    };

    Ok(update_available)
  }

  fn compare_versions(current: &str, latest: &str) -> core::cmp::Ordering {
    let separator = (".").chars().next().unwrap(); // Convert to `char`

    let mut current_parts: Vec<u32> = current.split(separator).map(|s| s.parse().unwrap_or(0)).collect();
    let mut latest_parts: Vec<u32> = latest.split(separator).map(|s| s.parse().unwrap_or(0)).collect();

    // Normalize length by padding with zeros
    while current_parts.len() < latest_parts.len() {
      current_parts.push(0);
    }
    while latest_parts.len() < current_parts.len() {
      latest_parts.push(0);
    }

    current_parts.cmp(&latest_parts)
  }

  pub fn download_latest_version(file_name: impl AsRef<str>, url: impl AsRef<str>) -> Result<String, String> {
    let asset_name = file_name.as_ref();
    let url = url.as_ref();

    // Create a reqwest client
    let client = reqwest::blocking::Client::new();

    // Send a GET request to the GitHub API to fetch the latest release
    let response: reqwest::blocking::Response = client.get(url).header("User-Agent", "Rust-Reqwest").send().map_err(|e| format!("{}{}", ("Failed to send request: "), e))?;

    // Ensure the request was successful
    if !response.status().is_success() {
      return Err(format!("{}{:?}", ("Failed to fetch latest release: "), response.status()));
    }

    // Parse the JSON response
    let json: serde_json::Value = response.json().map_err(|e| format!("{}{}", ("Failed to parse JSON: "), e))?;

    let tag_name = json["tag_name"]
      .as_str()
      .unwrap_or_else(|| {
        println!("{}", ("No tag_name found in JSON."));
        ""
      })
      .to_string();

    // println!("{}{}", ("JSON Response: "), json);
    // println!("{}{}", ("Looking for asset: "), asset_name);

    // Find the asset download URL
    let assets = &json["assets"];
    // let download_url = assets.as_array().and_then(|arr| arr.iter().find(|&asset| asset[("name")].as_str() == Some(&asset_name))).and_then(|asset| asset[("browser_download_url")].as_str()).ok_or(("Asset not found"))?;

    let download_url = assets.as_array().and_then(|arr| arr.iter().find(|asset| asset["name"].as_str().map(|name| name.to_lowercase() == asset_name.to_lowercase()).unwrap_or(false))).and_then(|asset| asset["browser_download_url"].as_str()).ok_or("Asset not found")?;

    // Download the asset
    let mut response = client.get(download_url).header("User-Agent", "Rust-Reqwest").send().map_err(|e| format!("{}{}", ("Failed to download asset: "), e))?;

    // Self::swap_files().unwrap();

    // Write the file to disk
    let mut file = std::fs::File::create(&asset_name).map_err(|e| format!("{}{}", ("Failed to create file: "), e))?;
    std::io::copy(&mut response, &mut file).map_err(|e| format!("{}{}", ("Failed to write file: "), e))?;

    Ok(format!("Downloaded {} v{} successfully!", &asset_name, tag_name))
  }

  pub fn swap_files(old_name: impl AsRef<str>) -> Result<(), String> {
    let cur_path = std::env::current_exe().unwrap();
    let old_path = cur_path.with_file_name(old_name.as_ref());
    if let Err(e) = std::fs::rename(&cur_path, &old_path) {
      return Err(format!("Failed to rename file, error: {}", e));
    };

    Ok(())
  }

  #[cfg(target_os = "windows")]
  pub fn restart_program() -> Result<(), String> {
    use std::{os::windows::process::CommandExt, process::{Command, Stdio}};
    let exe_path = std::env::current_exe().expect("Failed to get current executable path");

    // On Windows, we need to create a detached process
    let mut cmd = Command::new(exe_path);

    // Detach the child process so it survives parent termination
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(0x00000008); // CREATE_NEW_PROCESS_GROUP

    match cmd.spawn() {
      Ok(_) => std::process::exit(0),
      Err(e) => return Err(format!("Failed to restart: {}", e)),
    }
  }

  #[cfg(target_os = "windows")]
  pub fn delete_self() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::{env, fs, process::{Command, Stdio}, thread, time::Duration};

    let exe_path = env::current_exe().expect("Failed to get current executable path");
    let exe_path_str = exe_path.to_str().expect("Invalid executable path");
    let current_pid = std::process::id();

    // Create a batch script that will delete the executable after a delay
    let batch_script = format!(
      "@echo off\n\
             taskkill /PID {} /F >nul 2>&1\n\
             timeout /t 1 /nobreak >nul\n\
             del \"{}\"\n\
             del \"%~f0\"", // Delete the batch script itself
      current_pid, exe_path_str
    );

    // Write the batch script to a temporary file
    let temp_dir = env::temp_dir();
    let batch_file = temp_dir.join("delete_self.bat");

    if let Err(e) = fs::write(&batch_file, batch_script) {
      return Err(format!("Failed to create batch script: {}", e));
    }

    // Execute the batch script in a detached process
    let mut cmd = Command::new("cmd.exe");
    cmd.arg("/C").arg(&batch_file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(0x00000008); // CREATE_NEW_PROCESS_GROUP

    match cmd.spawn() {
      Ok(_) => {
        // Give the batch script a moment to start
        thread::sleep(Duration::from_millis(100));
        Ok(())
      }
      Err(e) => Err(format!("Failed to start deletion process: {}", e)),
    }
  }
}
