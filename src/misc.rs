//! Small, dependency-free helpers: durations, sizes, strings, versions.

pub struct Misc;
#[allow(dead_code)]
impl Misc {
  pub fn format_duration(duration: std::time::Duration) -> String {
    let secs_in_hour = std::time::Duration::from_hours(1).as_secs();
    let total_secs = duration.as_secs();
    let hours = total_secs / secs_in_hour;
    let minutes = (total_secs % secs_in_hour) / 60;
    let seconds = total_secs % 60;
    let millis = duration.subsec_millis();

    format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
  }

  /// takes data in bytes and returns MB/s
  pub fn calculate_speed(data_b: u64, duration: std::time::Duration) -> f64 {
    // Convert Bytes (B) to Megabytes (MB)
    let data_mb = data_b / crate::consts::mem_size::MB as u64;

    // Convert Duration to seconds (as a floating-point number)
    let duration_secs = duration.as_secs_f64();

    // Calculate speed in MB/s
    data_mb as f64 / duration_secs
  }

  pub fn is_elevated() -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
      use windows::Win32::{Foundation::{CloseHandle, HANDLE}, Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation}, System::Threading::{GetCurrentProcess, OpenProcessToken}};

      unsafe {
        let mut h_token: HANDLE = HANDLE(std::ptr::null_mut());
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h_token).is_err() {
          return Err(format!("Failed to open process token: {}", std::io::Error::last_os_error()));
        }

        let mut elevation: TOKEN_ELEVATION = std::mem::zeroed();
        let mut ret_len: u32 = 0;
        if GetTokenInformation(
          h_token,
          TokenElevation,
          Some(&mut elevation as *mut _ as *mut _),
          std::mem::size_of::<TOKEN_ELEVATION>() as u32,
          &mut ret_len,
        ).is_err()
        {
          CloseHandle(h_token);
          return Err(format!("Failed to get token information: {}", std::io::Error::last_os_error()));
        }

        CloseHandle(h_token);
        Ok(elevation.TokenIsElevated != 0)
      }
    }

    #[cfg(target_os = "linux")]
    {
      Ok(unsafe { libc::geteuid() == 0 })
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
      Err(String::from("elevation is not known on this platform"))
    }
  }
}

/// `HH:MM:SS.mmm`.
pub fn format_duration(duration: std::time::Duration) -> String { Misc::format_duration(duration) }

/// Short human duration: `"2h 30m"`, `"45s"`. Negative or non-finite input is
/// clamped to zero rather than producing a nonsense unit.
pub fn format_duration_short(seconds: f64) -> String {
  let secs = if seconds.is_finite() && seconds > 0.0 { seconds as u64 } else { 0 };
  if secs >= 3600 {
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    if mins > 0 { format!("{hours}h {mins}m") } else { format!("{hours}h") }
  } else if secs >= 60 {
    let mins = secs / 60;
    let rem = secs % 60;
    if rem > 0 { format!("{mins}m {rem}s") } else { format!("{mins}m") }
  } else {
    format!("{secs}s")
  }
}

/// Human readable size with decimal (SI) units: `"1.5 MB"`, `"12 KB"`, `"0 B"`.
pub fn format_bytes(bytes: u64) -> String {
  const UNITS: &[(&str, u64)] = &[
    ("EB", 1000_u64.pow(6)),
    ("PB", 1000_u64.pow(5)),
    ("TB", 1000_u64.pow(4)),
    ("GB", 1000_u64.pow(3)),
    ("MB", 1000_u64.pow(2)),
    ("KB", 1000_u64),
    ("B", 1),
  ];

  for (unit, size) in UNITS {
    if bytes >= *size {
      let value = bytes as f64 / *size as f64;
      return if value >= 100.0 || *size == 1 { format!("{value:.0} {unit}") } else { format!("{value:.1} {unit}") };
    }
  }
  "0 B".to_string()
}

/// Human readable transfer rate: `"1.5 MB/s"`.
pub fn format_speed(bytes_per_sec: f64) -> String { format!("{}/s", format_bytes(if bytes_per_sec > 0.0 { bytes_per_sec as u64 } else { 0 })) }

/// Thousands separators: `1234567` -> `"1,234,567"`.
pub fn format_count(count: u64) -> String {
  let digits = count.to_string();
  let mut out = String::with_capacity(digits.len() + digits.len() / 3);
  for (i, ch) in digits.chars().rev().enumerate() {
    if i > 0 && i % 3 == 0 {
      out.push(',');
    }
    out.push(ch);
  }
  out.chars().rev().collect()
}

/// Fraction as a percentage with one decimal: `0.125` -> `"12.5%"`.
pub fn format_percent(value: f64) -> String { format!("{:.1}%", value * 100.0) }

/// Shorten `text` to at most `max_chars` characters, ending with `…`.
///
/// Counts characters, not bytes, so a multi-byte character is never split in
/// half (which would panic on the string slice).
pub fn truncate_preview(text: &str, max_chars: usize) -> String {
  let count = text.chars().count();
  if count <= max_chars {
    return text.to_string();
  }
  if max_chars == 0 {
    return String::new();
  }
  let mut out: String = text.chars().take(max_chars - 1).collect();
  out.push('…');
  out
}

/// Reduce `name` to characters that are safe in a file name.
///
/// Every other character becomes `_`; leading and trailing underscores are
/// trimmed; the result is capped at `max_len` characters. An all-unsafe name
/// becomes `fallback` (the caller decides what that should be).
pub fn sanitize_filename(name: &str, max_len: usize, fallback: &str) -> String {
  let mut out: String = name
    .chars()
    .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '_' })
    .collect();
  while out.chars().count() > max_len {
    out.pop();
  }
  let trimmed = out.trim_matches('_').to_string();
  if trimmed.is_empty() { fallback.to_string() } else { trimmed }
}

/// Compare dotted numeric versions (`"1.2.10"` vs `"1.2.9"`).
///
/// Non-numeric components count as zero, and the shorter side is padded, so
/// `"1.2"` equals `"1.2.0"`.
pub fn version_cmp(current: &str, latest: &str) -> std::cmp::Ordering {
  let parse = |v: &str| -> Vec<u32> { v.split('.').map(|s| s.parse().unwrap_or(0)).collect() };
  let mut a = parse(current.trim_start_matches('v'));
  let mut b = parse(latest.trim_start_matches('v'));
  let len = a.len().max(b.len());
  a.resize(len, 0);
  b.resize(len, 0);
  a.cmp(&b)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sizes_use_decimal_units() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1_500), "1.5 KB");
    assert_eq!(format_bytes(150_000_000), "150 MB");
  }

  #[test]
  fn durations_stay_readable() {
    assert_eq!(format_duration_short(0.0), "0s");
    assert_eq!(format_duration_short(59.9), "59s");
    assert_eq!(format_duration_short(90.0), "1m 30s");
    assert_eq!(format_duration_short(9000.0), "2h 30m");
  }

  #[test]
  fn preview_never_splits_a_character() {
    assert_eq!(truncate_preview("hello", 10), "hello");
    assert_eq!(truncate_preview("héllo wörld", 5), "héll…");
  }

  #[test]
  fn filenames_are_reduced_and_trimmed() {
    assert_eq!(sanitize_filename("my scan: 01", 50, "scan"), "my_scan__01");
    assert_eq!(sanitize_filename("///", 50, "scan"), "scan");
    assert_eq!(sanitize_filename("abcdef", 4, "x"), "abcd");
  }

  #[test]
  fn versions_pad_the_shorter_side() {
    use std::cmp::Ordering::*;
    assert_eq!(version_cmp("1.2", "1.2.0"), Equal);
    assert_eq!(version_cmp("1.2.9", "1.2.10"), Less);
    assert_eq!(version_cmp("v2.0", "1.9"), Greater);
  }

  #[test]
  fn counts_are_grouped() {
    assert_eq!(format_count(0), "0");
    assert_eq!(format_count(1234567), "1,234,567");
  }
}
