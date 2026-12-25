//! Byte and hexadecimal helpers.
//!
//! Everything that turns bytes into hex text (or back) lives here so the
//! spelling of a hex string is decided in one place: uppercase digits, `0x`
//! accepted on input, never emitted on output.

/// `[0xDE, 0xAD]` -> `"DEAD"`, uppercase, no separators.
pub fn bytes_to_hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02X}")).collect() }

/// `[0xDE, 0xAD]` -> `"DE AD"`, uppercase, single space between bytes.
pub fn hex_pretty(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ") }

/// Parse hex bytes written as tokens: `"90 90 90"`, `"DEADBEEF"`, `"0xDE 0xAD"`.
///
/// Every token must contain an even number of hex digits, so a byte can never
/// be half-specified. An empty result is an error rather than an empty vector:
/// callers use this to decide whether to write at all.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, String> {
  let mut out: Vec<u8> = Vec::new();
  for tok in text.split_whitespace() {
    let t = tok.trim_start_matches("0x").trim_start_matches("0X");
    if t.is_empty() {
      continue;
    }
    if t.len() % 2 != 0 {
      return Err(format!("'{tok}': expected 2 hex digits per byte"));
    }
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
      let hi = (b[i] as char).to_digit(16).ok_or_else(|| format!("invalid hex digit in '{tok}'"))?;
      let lo = (b[i + 1] as char).to_digit(16).ok_or_else(|| format!("invalid hex digit in '{tok}'"))?;
      out.push(((hi << 4) | lo) as u8);
      i += 2;
    }
  }
  if out.is_empty() { Err("no hex bytes entered".into()) } else { Ok(out) }
}

/// Parse an address-like number: hexadecimal, with or without a `0x` prefix.
///
/// Returns `None` for anything that is not entirely hex digits, which is what
/// distinguishes "the user typed an address" from "the user typed nothing".
pub fn parse_u64(text: &str) -> Option<u64> {
  let text = text.trim();
  let digits = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")).unwrap_or(text);
  if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
    return None;
  }
  u64::from_str_radix(digits, 16).ok()
}

/// Render a value as fixed-width uppercase hex, grouped every `group` digits.
///
/// `format_hex(0xDEADBEEF, 8, 4)` -> `"DEAD BEEF"`. A `group` of `0` leaves the
/// digits ungrouped.
pub fn format_hex(value: u64, width: usize, group: usize) -> String {
  let digits = format!("{value:0width$X}");
  if group == 0 {
    return digits;
  }
  digits
    .chars()
    .enumerate()
    .map(|(i, c)| if i % group == 0 && i != 0 { format!(" {c}") } else { c.to_string() })
    .collect()
}

/// One line of a hexdump: absolute address, 16 bytes, printable ASCII.
///
/// `base` is the address of the first byte, so the offsets in the dump line up
/// with the address range the caller printed above it.
pub fn hexdump_line(offset: u64, chunk: &[u8]) -> String {
  let mut hex = String::new();
  let mut ascii = String::new();
  for &b in chunk {
    hex.push_str(&format!("{b:02X} "));
    ascii.push(if (0x20..0x7f).contains(&b) { b as char } else { '.' });
  }
  format!("  {offset:04x}: {hex:<48} {ascii}")
}

/// A whole buffer as hexdump lines, 16 bytes each, addresses starting at `base`.
pub fn hexdump(bytes: &[u8], base: u64) -> Vec<String> {
  bytes
    .chunks(16)
    .enumerate()
    .map(|(i, chunk)| hexdump_line(base.wrapping_add((i * 16) as u64), chunk))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hex_roundtrip() {
    let bytes = [0x00, 0x0A, 0xDE, 0xAD];
    assert_eq!(bytes_to_hex(&bytes), "000ADEAD");
    assert_eq!(hex_pretty(&bytes), "00 0A DE AD");
    assert_eq!(parse_hex(&hex_pretty(&bytes)).unwrap(), bytes);
    assert_eq!(parse_hex("0xDE 0xAD").unwrap(), [0xDE, 0xAD]);
  }

  #[test]
  fn parse_rejects_half_a_byte() {
    assert!(parse_hex("ABC").is_err());
    assert!(parse_hex("  ").is_err());
  }

  #[test]
  fn grouped_format() {
    assert_eq!(format_hex(0xDEADBEEF, 8, 4), "DEAD BEEF");
    assert_eq!(format_hex(0x1234, 8, 0), "00001234");
  }

  #[test]
  fn dump_uses_absolute_addresses() {
    let lines = hexdump(&[0x41, 0x00], 0x1000);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("  1000: 41 00 "));
    assert!(lines[0].ends_with("A."));
  }
}
