use super::{grain, mix, noise, render_rows, smooth, texture_line, Canvas, Light, BANK};

pub(super) fn paint(p: &mut Canvas, l: &Light, bank: usize, cx: f64, power: f64, alt: f64, drift: f64) {
  let far = l.tone(0x54d9ff, 0xffb686, 0xff8f5a, 0x4285ce);
  let deep = l.tone(0x0074d4, 0x715192, 0x694281, 0x092d71);
  let shoal = l.tone(0x16e4de, 0x5994ac, 0x6279a3, 0x0c608b);
  let shadow = l.tone(0x024ba1, 0x413872, 0x3e2d65, 0x061a43);
  let flash = l.tone(0xeaffff, 0xfff5c5, 0xffdf88, 0x96efff);
  let trail = super::super::cel::SunTrail::new(l, flash);
  let scale = p.scale;
  let width = p.width;
  let stride = width * 3;
  let step = 1. / scale;
  let edge: Vec<_> = (0..width)
    .map(|i| {
      let sand = (i as f64 * step + p.left - 800.) / 850.;
      1.03 - 0.62 * (sand * (2. - sand.abs())).powi(2)
    })
    .collect();
  let (land, water) = p.data.split_at_mut(bank * stride);
  render_rows(water, stride, |start, band| {
    for (i, line) in band.chunks_exact_mut(stride).enumerate() {
      let row = start + i;
      let y = row as f64 / scale;
      let depth = y / (900. - BANK);
      let mut season = l.season.water_line((BANK + y) / 900., [1.; 3]);
      let deep = season(mix(far, deep, (depth * 1.3).min(1.).sqrt()), 0.);
      let bloom = super::bloom((BANK + y) / 900., alt, l.moon);
      let phase = (y + drift * 900.) / (1.15 + 0.006 * y);
      let chop = noise(phase as u32 + 132);
      let mut wave = texture_line(phase);
      let stretch = 1. + smooth(y / 135.) * 0.85;
      let shift = (chop - 0.5) * (5. + 58. * depth);
      let spread = step / (12. + depth * 67.);
      let frequency = 1. / (13. + 65. * depth);
      let tint_strength = 0.065 + 0.55 * smooth(1. - y / 45.);
      let reflection = power * (0.24 + 0.73 * smooth((chop - 0.38) * 3.));
      for (j, (out, edge)) in line.chunks_exact_mut(3).zip(&edge).enumerate() {
        let x = j as f64 * step + p.left;
        let crest = wave(32768. + (x - 800.) * frequency);
        let ripple = (crest - 0.5) * (5. + 59. * depth) + shift;
        let dy = (y * stretch + ripple).max(0.);
        let offset = ((j as f64 + ripple * scale * 0.77) as usize).min(width - 1);
        let source = bank.saturating_sub(1 + (dy * scale) as usize);
        let reef = smooth((depth - edge + 0.28 + ripple * 0.0009) * 2.7);
        let mut c = mix(deep, shoal, reef * 0.91);
        let reflected = source >= p.skyline[offset];
        if reflected {
          let index = source * stride + offset * 3;
          let bank_color = std::array::from_fn(|k| land[index + k] as f64);
          let tint = mix(shadow, bank_color, tint_strength);
          c = mix(c, tint, 0.9 - reef * 0.5 - 0.27 * depth);
        }
        let dx = (j as f64 - cx) * spread;
        if alt > 0. && power > 0. && dx.abs() < 4.2 {
          c = trail.paint(c, power, dx, crest, chop, reflected && y < 28.);
        } else if alt <= 0. && power > 0. && dx.abs() < 7. {
          let sparkle = smooth((crest + chop * 0.32 - 0.54 - 0.1 * dx.abs()) * 9.);
          c = mix(c, flash, reflection * (0.36 + 0.64 * sparkle) / (1. + 0.5 * dx * dx));
        }
        if bloom > 0. {
          c = super::plankton(c, x / 1600., (BANK + y) / 900., crest, bloom);
        }
        let bias = 0.5 + grain(row, j);
        out.copy_from_slice(&c.map(|v| (v + bias) as u8));
      }
    }
  });
  // Bright windward lips over darker flats. Keep the channel mostly open.
  let first = (p.left / 1600.).floor() as i32;
  let last = ((1600. - p.left) / 1600.).ceil() as i32;
  for tile in first..last {
    for j in 0..125 {
      let n = (tile + 512).rem_euclid(32768) as u32 * 137 + j;
      let t = noise(n + 73).powi(2);
      let x = (tile as f64 + noise(n)) * 1600. - drift * 11000.;
      let y = BANK + 5. + t * 354.;
      let size = (0.22 + 1.46 * t) * (0.35 + noise(n + 306));
      let dir = if j % 3 == 0 { -1. } else { 1. };
      p.at(x, y, size * dir, size * (0.38 + 0.82 * noise(n + 23)));
      let white = j % 4 == 0;
      p.opacity = if white { 0.94 } else { 0.19 + 0.32 * noise(n + 755) };
      if j % 8 == 0 {
        p.path(flash, "M-48 3 Q-24 2 -13 -5 Q0 0 39 4 Q18 5 -13 -2 Q-19 2 -48 3Z");
      } else if j % 4 == 0 {
        p.path(flash, "M-30 3 L-12 1 2 -5 Q19 1 31 0 L3 -2 -8 2Z M21 3 L42 1 48 2Z");
      } else if j % 3 == 0 {
        p.path(flash, "M-41 -1 Q-8 3 8 -5 L29 0 10 -2 Q-12 5 -41 -1Z");
      } else {
        let color = if j % 2 == 0 { shoal } else { flash };
        p.path(color, "M-34 0 L-6 -2 14 0 36 1 5 2Z M-7 4 L20 4 5 5Z");
      }
    }
  }
  p.opacity = 1.;
  p.reset();
}
