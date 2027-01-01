use super::Brush;

pub(super) fn land(b: &mut Brush) {
  b.wash(
    0x688baa,
    0xdacbc6,
    0.,
    "M-3200 394H-241Q105 318 471 391L726 357 963 407 1487 319 1880 405H4800V940H-3200Z",
  );
  b.wash(
    0xa4be32,
    0x597030,
    -0.42,
    "M-3200 462H-119Q280 419 768 459Q1314 335 1801 465H4800V940H-3200Z",
  );
  b.grove(-23., 503., 34., -1., 0.58, 25);
  b.grove(1125., 476., 32., 1., 0.61, 18);
  b.fill(0x713650, 0., "M-3200 544H4800V940H-3200Z");
  for i in -36..=36 {
    let d = i as f64;
    b.at(990. + d * 24., 543., 1., 1.);
    let x = d * 152. + 17. * (d * 2.).sin();
    b.fill(0x562284, 0.6, &format!("M-12 0H11L{} 382H{}Z", x + 69., x - 67.));
    b.wash(
      0xe392ff,
      0x9222df,
      -0.7,
      &format!("M-10 0H6L{} 382H{}Z", x + 25., x - 64.),
    );
    // Flowers overlap the furrows, growing larger towards the viewer.
    for j in 1..24 {
      let t = (j as f64 / 24.).powi(2);
      let u = 990. + d * 24. + t * x;
      if u < b.canvas.left - 90. || u > b.canvas.left + b.canvas.width as f64 / b.canvas.scale + 90. {
        continue;
      }
      let seed = ((i + 36) * 24 + j) as u32;
      let s = (0.14 + t) * (0.56 + super::noise(seed));
      b.at(u - t * 43., 543. + t * 383., s, s);
      b.fill(
        0x9c44db,
        -0.6,
        "M-33 6Q-32 -11 -13 -12Q-4 -34 8 -18Q21 -28 33 -9L58 2 26 5 15 0 -16 8Z",
      );
      b.fill(
        0xf7afff,
        -0.9,
        "M-31 0Q-32 -11 -13 -12Q-4 -34 8 -18L-2 -19 -4 -9 -16 -7Z",
      );
    }
  }
  b.reset();
}

pub(super) fn near(b: &mut Brush) {
  for i in 0..140 {
    let x = i as f64 * 12.;
    let s = super::noise(i) * 0.91 + 0.45;
    b.at(x, 927., s, s);
    b.canvas.turn(39. * super::noise(i + 77) - 20.);
    b.fill(0x205742, 0.3, "M-1 0V-71H2V0Z");
    b.fill(
      [0x731bb4, 0xa334ea, 0xd678ff][i as usize % 3],
      -0.6,
      "M-3 -57L-9 -69 -4 -68 -8 -82 -5 -81 0 -102 6 -82 4 -81 9 -73 5 -71 8 -65Z",
    );
  }
  b.reset();
}
