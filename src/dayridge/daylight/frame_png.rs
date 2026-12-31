//! Scheduled wallpapers are transient. Encode the small horizontal RGB
//! differences directly, without searching for matching strings. Keep the
//! ordinary PNG compressor for exports and photographs.
use std::io::Write;

// RFC 1951 canonical codes, reversed for the low-bit-first bit stream.
fn codes<const N: usize>(lengths: &[u8; N]) -> [u32; N] {
  let mut table = [0; N];
  let mut next = 0u32;
  for n in 1..=11 {
    next <<= 1;
    for (i, &len) in lengths.iter().enumerate() {
      if len == n {
        table[i] = next.reverse_bits() >> (32 - n);
        next += 1;
      }
    }
  }
  debug_assert_eq!(next, 1 << 11);
  table
}

#[derive(Default)]
struct Bits {
  value: u64,
  len: u8,
}

impl Bits {
  fn push(&mut self, out: &mut Vec<u8>, value: u32, len: u8) {
    self.value |= (value as u64) << self.len;
    self.len += len;
    while self.len >= 8 {
      out.push(self.value as u8);
      self.value >>= 8;
      self.len -= 8;
    }
  }
}

pub(super) fn write<W: Write>(
  png: &mut png::Writer<W>, rgb: &[u8], stride: usize,
) -> Result<(), png::EncodingError> {
  let mut lengths = [11; 257];
  lengths[0] = 1;
  for i in 1..=7 {
    lengths[i] = [0, 3, 5, 6, 8, 8, 8, 8][i];
    lengths[256 - i] = lengths[i];
  }
  lengths[8..22].fill(10);
  let symbols = codes(&lengths);
  let mut out = vec![0x78, 0x01];
  let mut bits = Bits::default();
  // One final dynamic block: 257 literals including end-of-block, one
  // unused distance, and the first 18 code lengths in DEFLATE order.
  bits.push(&mut out, 5 | (14 << 13), 17);
  let mut alphabet = [0; 19];
  for n in [0, 1, 3, 5, 6, 8, 10, 11] {
    alphabet[n] = 3;
  }
  for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1] {
    bits.push(&mut out, alphabet[i] as u32, 3);
  }
  let header = codes(&alphabet);
  for n in lengths.into_iter().chain([1]) {
    bits.push(&mut out, header[n as usize], 3);
  }
  // Two residuals occupy at most 22 bits. Store the bit count above them.
  let mut pairs = vec![0u32; 65536];
  for (i, pair) in pairs.iter_mut().enumerate() {
    let (a, b) = (i & 255, i >> 8);
    *pair = symbols[a] | (symbols[b] << lengths[a]) | (u32::from(lengths[a] + lengths[b]) << 24);
  }
  let mut sum = simd_adler32::Adler32::new();
  let mut row = vec![1; stride + 1];
  let mut packed = vec![0; row.len() * 2 + 8];
  for src in rgb.chunks_exact(stride) {
    row[1..4].copy_from_slice(&src[..3]);
    for i in 3..stride {
      row[i + 1] = src[i].wrapping_sub(src[i - 3]);
    }
    sum.write(&row);
    let mut chunks = row.chunks_exact(4);
    let mut pos = 0;
    for chunk in &mut chunks {
      let a = pairs[u16::from_le_bytes([chunk[0], chunk[1]]) as usize];
      let b = pairs[u16::from_le_bytes([chunk[2], chunk[3]]) as usize];
      let word = u64::from(a & 0xffffff) | (u64::from(b & 0xffffff) << (a >> 24));
      bits.value |= word << bits.len;
      bits.len += ((a >> 24) + (b >> 24)) as u8;
      // Overwrite the incomplete byte on the next iteration.
      packed[pos..pos + 8].copy_from_slice(&bits.value.to_le_bytes());
      pos += usize::from(bits.len / 8);
      bits.value >>= bits.len & !7;
      bits.len &= 7;
    }
    out.extend_from_slice(&packed[..pos]);
    for &v in chunks.remainder() {
      bits.push(&mut out, symbols[v as usize], lengths[v as usize]);
    }
    if out.len() >= 65536 {
      png.write_chunk(png::chunk::IDAT, &out)?;
      out.clear();
    }
  }
  bits.push(&mut out, symbols[256], lengths[256]);
  if bits.len != 0 {
    out.push(bits.value as u8);
  }
  out.extend_from_slice(&sum.finish().to_be_bytes());
  png.write_chunk(png::chunk::IDAT, &out)
}

#[test]
fn round_trip_residuals_and_chunk_boundaries() {
  for width in [1, 2, 3, 4, 1025] {
    let data: Vec<u8> = (0..width * 3 * 128)
      .map(|i| (super::noise(i) * 256.) as u8)
      .collect();
    let mut image = Vec::new();
    let mut encoder = png::Encoder::new(&mut image, width, 128);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    write(&mut writer, &data, width as usize * 3).unwrap();
    writer.finish().unwrap();
    let mut decoded = vec![0; data.len()];
    let mut reader = png::Decoder::new(image.as_slice()).read_info().unwrap();
    reader.next_frame(&mut decoded).unwrap();
    assert_eq!(decoded, data);
  }
}
