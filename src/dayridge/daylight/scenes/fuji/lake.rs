use super::{grain, mix, noise, render_rows, smooth, texture_line, Canvas, Light};

pub(super) fn paint(p: &mut Canvas, l: &Light, bank: usize, cx: f64, power: f64, sun: bool, drift: f64) {
  let stride = p.width * 3;
  let (world, water) = p.data.split_at_mut(stride * bank);
  let far = l.tone(0x66d8f6, 0xffbd91, 0xff896c, 0x518bd2);
  let near = l.tone(0x1397d4, 0x52549d, 0x39387d, 0x0a2558);
  let flash = l.tone(0xe6ffff, 0xffebaf, 0xffca78, 0x9bd8fc);
  let trail = super::super::cel::SunTrail::new(l, flash);
  let step = 1. / p.scale;
  let height = (p.height - bank).max(1);
  render_rows(water, stride, |start, band| {
    for (i, line) in band.chunks_exact_mut(stride).enumerate() {
      let y = start + i;
      let depth = (y as f64 + 0.5) / height as f64;
      let u = y as f64 * step + drift * 900.;
      let mut chop = texture_line(100. + u * 0.53);
      let mut swell = texture_line(100. + u * 0.18);
      let k = step / (10. + depth * 62.);
      let width = step / (15. + depth * 77.);
      let base = mix(far, near, smooth(depth * 1.15));
      // Compress the reflected cone into the short band of open water.
      // The sky picks up more of the local water color near the viewer.
      let distance = (y as f64 + 0.5) * 2.14;
      let amount = (2. + 16. * depth) * p.scale;
      let reflect = 0.73 - 0.34 * depth;
      for (j, pixel) in line.chunks_exact_mut(3).enumerate() {
        let t = 32768. + (j as f64 + (p.left - 800.) * p.scale) * k;
        let a = chop(t) - 0.5;
        let b = swell(t * 0.51) - 0.5;
        let wave = a + b * 0.69;
        let d = (distance + wave * amount * 2.).clamp(0., (bank - 1) as f64);
        let row = bank - 1 - d as usize;
        let offset = row * stride + 3 * j;
        let image = std::array::from_fn(|n| world[offset + n] as f64);
        let blend = if row < p.skyline[j] { 0.64 * reflect } else { reflect };
        let mirror = mix(base, image, blend);
        let mut c = mirror.map(|v| v * (1. + 0.072 * b));
        if wave > 0.29 {
          c = mix(c, flash, 0.26 * smooth((wave - 0.29) * 17.));
        } else if wave < -0.36 {
          c = mix(c, near, 0.25 * smooth((-wave - 0.36) * 24.));
        }
        let dx = (j as f64 - cx) * width;
        if sun && power > 0. && dx.abs() < 4.2 {
          c = trail.paint(c, power, dx, a + 0.5, b + 0.5, depth < 0.08 && row >= p.skyline[j]);
        } else if !sun && power > 0. && dx.abs() < 3. {
          let flicker = 0.13 + 0.87 * smooth(0.64 + 3.7 * a + 1.8 * b);
          c = mix(c, [204., 235., 255.], power * flicker * smooth(1. - dx.abs() / 3.) / (1. + dx * dx));
        }
        let bias = 0.5 + grain(y, j);
        pixel.copy_from_slice(&c.map(|v| (v + bias) as u8));
      }
    }
  });
  // Broken reflections and a handful of glints, spread in world space.
  let x0 = (p.left / 800.).floor() as i32;
  let x1 = ((p.left + p.width as f64 * step) / 800.).ceil() as i32;
  for tile in x0..x1 {
    for i in 0..18 {
      let n = (tile + 512).rem_euclid(32768) as u32 * 103 + i;
      let x = tile as f64 * 800. + noise(n) * 800.;
      let z = noise(n + 30);
      let size = (0.42 + z) * (0.38 + noise(n + 72));
      p.at(x, 652. + z * 240. + drift * 800., size, size);
      p.opacity = 0.36 + 0.48 * noise(n + 16);
      p.path(flash, "M-49 0 L-9 -1 5 -2.2 14 -1 45 0 0 1Z M-6 4 L8 3 27 4Z");
      if noise(n + 14) > 0.83 {
        p.path(flash, "M0 -10 Q1 -1 7 -1 Q1 0 0 9 Q-1 0 -9 -1 Q-1 -1 0 -10Z");
      }
    }
  }
  p.reset();
  p.opacity = 1.;
  boat(p, l);
}

fn boat(p: &mut Canvas, l: &Light) {
  let hull = l.face(0x922f3b, 0.3);
  let red = l.face(0xf25239, -0.7);
  let ink = l.face(0x212641, 0.5);
  let wood = l.face(0xffb855, -0.8);
  let foam = l.tone(0xebffff, 0xffdfa7, 0xffb573, 0x7ea4dc);
  p.at(501., 744., 0.88, 0.88);
  p.opacity = 0.66;
  p.path(
    ink,
    "M-78 0 L55 0 68 5 35 6 61 9 16 10 32 13 -45 11 -31 7 -76 4Z
    M-10 17 H20 L-1 20 19 24 -13 23 2 20Z M-19 29 L2 28 12 30Z",
  );
  p.path(red, "M-78 4 L61 3 41 6 -18 7Z M-52 9 H5 L-25 11Z M12 12 L52 10 38 13Z");
  p.opacity = 1.;
  p.path(ink, "M-92 -19 Q-47 -10 34 -16 L76 -22 56 -2 Q18 5 -64 -1Z");
  p.path(hull, "M-85 -15 Q-28 -8 75 -20 L54 -3 Q-4 3 -64 -2Z");
  p.path(red, "M-92 -19 Q-15 -11 76 -22 L71 -15 Q-9 -5 -82 -11Z");
  p.path(wood, "M-84 -18 Q-36 -12 74 -22 Q51 -16 -45 -14Z M-73 -8 Q-3 -4 69 -13 L66 -11 Q15 -3 -70 -6Z");
  p.path(
    ink,
    "M-13 -15 L-8 -29 -2 -33 -2 -40 H10 L9 -31 17 -25 22 -22 30 -23
    31 -20 17 -16 9 -19 10 -14Z M-4 -34 Q-9 -44 1 -46 Q10 -50 11 -40 L9 -32Z",
  );
  p.path(l.face(0x297197, -1.), "M-13 -16 L-8 -29 -2 -33 7 -30 2 -29 0 -25 9 -23 5 -21 -6 -22Z");
  p.path(wood, "M-13 -38 L4 -50 22 -38 Q2 -35 -13 -38Z M9 -37 L12 -37 11 -32 8 -32Z");
  p.path(ink, "M25 -22 Q63 -77 118 -66 Q60 -75 27 -21Z");
  p.path(ink, "M117 -66 Q126 -25 147 1 Q125 -25 118 -66Z");
  p.path(
    foam,
    "M-164 3 Q-123 2 -85 -3 L-47 0 -19 1 -90 2Z M5 1 Q61 0 69 -6 L73 -4
    85 -7 75 -2 115 0Z M-123 9 L-76 6 -34 8Z M47 10 L102 6 122 8Z",
  );
  p.reset();
}
