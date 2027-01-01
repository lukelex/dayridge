use super::{mix, noise, rgb, Canvas, Light};

pub(super) fn village(p: &mut Canvas, l: &Light) {
  let c = |hex, side| l.face(hex, side);
  let bark = c(0x623f32, 0.5);
  let ink = c(0x213849, 0.);
  p.ramp(
    c(0xffdc76, -0.55),
    c(0xfff1bc, -0.6),
    "M760 549 Q897 511 1043 518
    Q1158 517 1218 549Z",
  );
  p.ramp(
    c(0x8aca32, -0.52),
    c(0x147552, 0.53),
    "M775 540 Q822 512 873 521
    Q891 487 921 500 Q939 474 981 500 Q1040 501 1062 515 Q1099 507 1148 539Z",
  );
  for (x, h, lean, r) in [
    (876., 83., -36., 0.79),
    (1001., 134., 63., 1.13),
    (966., 163., 28., 1.23),
    (1024., 75., 39., 0.76),
    (1130., 99., 30., 0.85),
    (918., 112., -27., 0.91),
  ] {
    p.at(x, 530., lean / 36., h / 120.);
    p.path(bark, "M-3 1 Q2 -68 34 -120 L38 -119 Q9 -72 3 1Z");
    p.path(c(0xe6a849, -0.85), "M-2 0 Q4 -70 35 -119 L37 -119 Q10 -70 0 -10Z");
    for side in [-1., 1.] {
      let seed = (x + 17. * side) as u32;
      p.at(x + lean, 530. - h, r * side * (0.78 + 0.46 * noise(seed)), r * (0.65 + 0.6 * noise(seed + 136)));
      p.path(
        c(0x10503f, side),
        "M-3 2 Q21 -30 58 -2 L43 -5 42 -9 40 -5 32 -6
        Q63 -1 67 25 L59 15 56 15 53 8 52 14 42 8 39 2 39 8 28 4
        Q46 17 41 45 L35 35 35 28 31 32 27 22 27 17 24 22 21 14 12 9
        Q18 26 8 38 Q6 15 -3 2Z",
      );
      p.ramp(
        c(0xaad929, -0.3),
        c(0x359d32, side),
        "M-2 1 Q12 -36 36 -29
        L26 -23 23 -25 24 -21 17 -16 14 -19 14 -12 7 -6 Q32 -26 57 -3
        L48 -7 41 -6 39 -10 38 -7 22 -6 16 -2 Q57 -6 65 19
        L52 8 49 12 45 4 43 8 Q23 0 3 5Z",
      );
      p.path(c(0x74b624, side), "M0 1 Q37 -3 41 38 L35 24 32 27 28 15 24 19Z");
      if noise(seed + 3) > 0.49 {
        p.path(
          c(0x3a8b20, side),
          "M0 2 Q15 -39 62 -17 L47 -17 45 -22 43 -18
          27 -16 26 -20 22 -13 14 -10Z",
        );
      }
    }
    p.oval(bark, x + lean, 533. - h, 5. * r, 4. * r);
  }
  p.reset();
  p.path(bark, "M849 526 L1441 526 1441 531 849 529Z");
  for j in 0..19 {
    p.at(865. + j as f64 * 31., 549., 1., 1.);
    p.path(ink, "M0 0 L0 -22 3 -22 3 0Z");
  }
  for (x, scale) in [(916., 0.42), (979., 0.52), (1057., 0.61), (1156., 0.73), (1275., 0.85), (1420., 1.05)] {
    p.at(x, 549., scale, scale);
    p.path(
      ink,
      "M-58 -20 H65 V-14 H-58Z M-50 -18 H-45 V1 H-50Z M-27 -16 H-23 V0 H-27Z
      M26 -17 H30 V0 H26Z M55 -17 H59 V0 H55Z M-42 -55 H42 V-17 H-42Z",
    );
    p.path(c(0xc67731, -0.8), "M-41 -47 H5 V-21 H-41Z");
    p.path(c(0xffd070, -0.75), "M-41 -36 L4 -41 4 -21 -41 -21Z");
    p.path(c(0x8f4722, 0.6), "M7 -43 H41 V-21 H7Z");
    let window = mix(rgb(0xffbf4b), c(0x283c47, 0.), l.day);
    p.path(window, "M-33 -33 H-21 V-24 H-33Z M-15 -36 H-5 V-21 H-15Z M14 -37 H29 V-24 H14Z");
    p.path(bark, "M-28 -34 H-27 V-23 H-28Z M20 -38 H22 V-23 H20Z M34 -41 H37 V-20 H34Z");
    p.path(
      c(0x74402b, 0.6),
      "M-59 -40 L-35 -78 -17 -86 18 -82 56 -45 47 -43 44 -39 14 -46
      4 -42 -14 -40 -23 -42 -26 -39Z",
    );
    p.ramp(
      c(0xffdb69, -0.75),
      c(0xf18c27, -0.65),
      "M-63 -43 Q-45 -58 -33 -81
      Q-20 -84 -18 -89 L19 -84 Q7 -56 -7 -44 L-13 -45 -18 -42 -21 -44 -35 -42
      -37 -45 -40 -42 -55 -44 -59 -42Z",
    );
    p.ramp(
      c(0xba6425, 0.7),
      c(0x90422d, 0.7),
      "M-7 -44 Q8 -63 19 -84 Q36 -57 57 -44
      L44 -45 32 -49 19 -55 9 -48Z",
    );
    p.path(
      c(0xffdd72, -0.8),
      "M-47 -54 L-31 -78 -36 -65Z M-36 -54 L-19 -82 -26 -65Z
      M-27 -47 L-10 -75 -17 -58Z M-15 -46 L7 -78 -7 -52Z M15 -79 L20 -87 29 -71 19 -80Z
      M-61 -23 H66 V-20 H-61Z",
    );
    p.path(bark, "M-58 -32 H-18 V-30 H-58Z M17 -32 H64 V-30 H17Z");
    for j in [-57., -46., -34., -22., 18., 30., 41., 51., 62.] {
      p.at(x + j * scale, 549., scale, scale);
      p.path(bark, "M-1 -22 V-33 H1 V-22Z");
    }
  }
  // Small terns over the open part of the channel.
  p.record = false;
  for (x, y, s) in [(327., 304., 1.), (372., 278., 0.58), (280., 279., 0.42), (409., 300., 0.35)] {
    p.at(x, y, s, s);
    p.path(c(0x174376, 0.), "M-22 -7 Q-5 -7 0 1 Q7 -12 23 -11 Q8 -8 1 5 L-2 5 Q-6 -3 -22 -7Z");
    p.path(c(0xfffcde, -0.4), "M-22 -7 Q-5 -10 0 1 Q7 -12 23 -11 Q7 -9 0 3 Q-7 -6 -22 -7Z");
  }
  p.reset();
}

pub(super) fn canoe(p: &mut Canvas, l: &Light) {
  let c = |hex, side| l.face(hex, side);
  let foam = c(0xebffff, -0.2);
  let red = c(0xf3421e, -0.6);
  p.at(396., 642., 1., 1.);
  p.opacity = 0.75;
  p.path(
    c(0x074777, 0.),
    "M-78 -1 L54 -3 60 1 43 5 71 7 39 11 54 16 32 18 6 18 26 22
    -18 26 -59 21 -22 17 -62 14 -48 9 -102 6Z",
  );
  p.opacity = 0.54;
  p.path(
    c(0xde6030, 0.),
    "M-20 10 L38 7 -7 15 46 15 28 19 8 18 -28 22 -42 20Z
    M-37 26 L22 23 4 27 21 30 -25 30 -40 34 -59 31Z M-40 37 L-6 34 -19 39Z",
  );
  p.opacity = 1.;
  p.path(
    foam,
    "M-238 5 L-80 -6 -32 -2 14 -3 60 -10 95 -8 66 -6 58 -1 74 0 37 3 -19 1
    -76 3 -50 6 -181 14 -111 6 -142 3Z",
  );
  p.path(
    c(0x412845, 0.),
    "M-86 -23 Q-18 -10 72 -25 Q65 -8 39 0 L-46 0 Q-71 -5 -86 -23Z
    M-18 -12 L-7 -137 -4 -137 -14 -12Z",
  );
  p.path(c(0xe37522, -0.5), "M-84 -22 Q-26 -8 70 -24 L65 -18 Q-23 -5 -77 -17Z");
  p.path(c(0xffde75, 0.), "M-78 -14 L-49 -13 -39 -7 44 -10 61 -16 51 -10 -47 -4Z");
  p.path(
    c(0xfffae1, -0.5),
    "M-5 -122 Q41 -98 56 -36 L-12 -27 Q16 -69 -5 -122Z
    M-10 -110 L-21 -32 -68 -28 Q-37 -43 -10 -110Z",
  );
  p.ramp(c(0xff7123, -0.7), red, "M-5 -122 Q33 -103 51 -54 L-2 -44 Q11 -79 -5 -122Z");
  p.path(c(0xfbba38, -0.6), "M-5 -122 Q24 -101 32 -69 L3 -64 Q8 -95 -5 -122Z");
  p.path(c(0xdc321e, 0.39), "M28 -94 Q46 -74 56 -36 L-12 -27 -9 -34 42 -46Z");
  p.path(red, "M-5 -136 Q-20 -141 -32 -132 L-56 -134 Q-41 -122 -27 -126 Q-16 -133 -6 -126Z");
  p.path(
    c(0x683332, 0.4),
    "M-61 -14 L-77 6 -73 6 -57 -14Z M36 -13 L25 4 28 6 40 -13Z
    M-91 1 Q-57 8 48 1 L39 6 -76 9Z",
  );
  p.path(foam, "M-102 -1 L-72 3 -44 0 -66 6Z M28 6 Q49 -2 56 -8 L54 -3 72 -6 65 -2 98 0 48 1Z");
  for j in 0..12 {
    let r = noise(j + 14) * 2.1 + 0.4;
    p.oval(foam, 51. + noise(j + 334) * 39., -noise(j + 93) * 15., r, r);
  }
  p.reset();
}

pub(super) fn garden(p: &mut Canvas, l: &Light) {
  let c = |hex, side| l.face(hex, side);
  let dark = c(0x073e37, 0.32);
  let edge = p.left;
  let m = (1. - 0.001 * edge.max(0.)).min(1.);
  for side in [1., -1.] {
    let x = if side > 0. { edge } else { 1600. - edge };
    let f = if side > 0. { m } else { m * 0.78 };
    p.at(x, 900., side * f, f);
    p.ramp(
      c(0x78c519, 0.),
      dark,
      "M-10 -172 Q63 -173 131 -104 Q216 -88 271 -44
      Q383 -40 417 12 L-18 14Z",
    );
    for j in 0..38 {
      let n = j + if side < 0. { 477 } else { 160 };
      let u = noise(n + 30) * 355.;
      let v = -126. * (1. - u / 361.).powi(2) + 12. + noise(n + 84) * 40.;
      let s = (0.6 + noise(n + 24) * 0.83) * f;
      let h = s * (0.57 + noise(n + 19) * 0.53);
      let d = if j % 4 == 0 { -1. } else { 1. };
      p.at(x + side * u * f, 900. + v * f, s * side * d, h);
      let bright = noise(n) * 0.78 + 0.22;
      let green = mix(c(0x148832, 0.), c(0xa3da13, -0.5), bright);
      p.ramp(
        green,
        dark,
        "M0 0 Q5 -80 75 -89 Q43 -73 49 -57 L35 -56 44 -52
        Q40 -14 0 0Z M0 0 Q-46 -42 -33 -92 Q-27 -77 -11 -72 L-10 -59 -6 -68 Q25 -43 0 0Z
        M0 0 Q-11 -92 19 -126 Q39 -61 0 0Z",
      );
      p.ramp(
        mix(green, c(0xe4fc45, -0.5), 0.53),
        green,
        "M0 -9 Q12 -69 75 -89
        Q29 -84 12 -62Z M2 -11 Q-7 -78 19 -126 Q9 -91 2 -11Z M-33 -92 Q-44 -57 -6 -14Z",
      );
      p.path(c(0x0b6235, 0.3), "M1 -10 Q22 -68 55 -76 Q29 -62 1 -10Z");
    }
    for j in 0..9 {
      let r = (0.6 + noise(91 + j) * 0.62) * f;
      p.at(x + side * f * (8. + 25. * j as f64), 906. + 32. * noise(j + 533), side * r, r);
      p.ramp(
        c(0x328c1d, -0.5),
        dark,
        "M-27 0 L-65 -58 Q-22 -47 -14 -29
        Q-27 -69 -18 -79 Q4 -56 4 -22 Q29 -58 68 -53 Q40 -36 24 0Z",
      );
      p.ramp(
        c(0x9ace18, -0.35),
        c(0x24701c, 0.),
        "M-65 -58 Q-31 -54 -14 -29 Q-41 -47 -65 -58Z
        M-18 -79 Q-7 -43 -13 -20 Q-22 -64 -18 -79Z M4 -22 Q24 -59 68 -53 Q37 -51 4 -22Z",
      );
    }
    // Frangipani: five overlapping petals and a saffron throat.
    for (a, b, r) in [
      (76., -87., 1.24),
      (117., -55., 0.76),
      (193., -101., 0.74),
      (213., -85., 0.42),
      (268., -22., 0.93),
      (303., -51., 0.41),
    ] {
      if side < 0. && (a == 117. || a == 193.) {
        continue;
      }
      let b = if side < 0. { b * 0.64 } else { b };
      p.at(x + side * a * f, 900. + b * f, side * r * f, r * f);
      p.oval(dark, -1., 4., 17., 11.);
      let flower = c(0xfffdec, -0.3);
      for j in 0..5 {
        let a = j as f64 * std::f64::consts::TAU / 5. + r;
        p.oval(flower, 9. * a.cos(), 7.5 * a.sin(), 7., 6.4);
      }
      p.oval(c(0xffbd19, -0.55), 0., 0., 5.4, 4.2);
      p.oval(c(0xffed36, -0.55), 1., -1., 3., 2.);
    }
  }
  p.reset();
}
