#[allow(dead_code)]
pub mod mem_size {
  // ------------------ byte ------------------
  pub const B: usize = 1;

  const SI: usize = 1000;
  const IEC: usize = 1024;

  // ------------------ decimal (SI) ------------------
  pub const KB: usize = SI;
  pub const MB: usize = SI * KB;
  pub const GB: usize = SI * MB;
  pub const TB: usize = SI * GB;
  pub const PB: usize = SI * TB;
  pub const EB: usize = SI * PB;
  // pub const ZIB: u128 = SI as u128 * EIB as u128;
  // pub const YIB: u128 = SI as u128 * ZIB;

  // ------------------ binary (IEC) ------------------
  pub const KIB: usize = IEC;
  pub const MIB: usize = IEC * KIB;
  pub const GIB: usize = IEC * MIB;
  pub const TIB: usize = IEC * GIB;
  pub const PIB: usize = IEC * TIB;
  pub const EIB: usize = IEC * PIB;
  // pub const ZIB: u128 = IEC as u128 * EIB as u128;
  // pub const YIB: u128 = IEC as u128 * ZIB;
}
