use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:bagan",
  base: [35., 39., 44.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    focus: 0.39,
    haze_by_layer: [0.56, 0.45, 0.31, 0.16, 0.04],
    landmark: Some(((0., 1600., 548., 900.), draw)),
    relief_samples: 405.,
    layers: [
      (Crag, [93., 89., 125.], [146., 126., 147.]),
      (Forest, [84., 91., 98.], [163., 141., 88.]),
      (Forest, [54., 81., 66.], [158., 148., 63.]),
      (Grass, [72., 100., 55.], [191., 164., 61.]),
      (Grass, [49., 90., 53.], [161., 161., 48.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    let mut hills = super::terrain::extend(x, ridges, super::terrain::Edge::Plain);
    let fade = super::smooth((x - x.clamp(0., 1.)).abs() * 14.);
    hills[0] += fade * (0.064 * (super::texture(x * 11. + 64., 7.) - 0.5)
      + 0.04 * (super::texture(x * 61. + 512., 2.) - 0.5));
    return hills;
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.49),
        (0.18, 0.44),
        (0.28, 0.47),
        (0.38, 0.45),
        (0.65, 0.51),
        (0.84, 0.42),
        (1.0, 0.39),
      ],
    ),
    super::terrain::profile(x, &[(0.0, 0.57), (0.25, 0.54), (0.73, 0.56), (1.0, 0.5)]),
    super::terrain::profile(x, &[(0.0, 0.59), (0.28, 0.62), (0.69, 0.58), (1.0, 0.61)]),
    super::terrain::profile(x, &[(0.0, 0.69), (0.38, 0.66), (0.68, 0.7), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.73), (0.25, 0.78), (0.61, 0.74), (1.0, 0.71)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.19
    + (super::texture(87. * x, k as f64) - 0.5) * if k == 0 { 0.025 } else { 0.011 })
}

// Old Bagan from the viewing mound. Each receding belt has its own brick tone.
fn draw(s: &mut Shore) {
  s.tint(RED, [186., 89., 49.], 0.);
  s.tint(RUST, [109., 52., 46.], 0.);
  s.tint(PINE, [26., 61., 49.], 0.);
  s.tint(LEAF, [86., 126., 43.], 0.);
  s.tint(LIME, [184., 175., 53.], 0.);
  s.tint(ROCK, [105., 118., 68.], 0.);
  s.tint(SHALE, [57., 88., 62.], 0.);
  s.tint(SLATE, [146., 105., 87.], 0.);
  s.tint(WHITE, [244., 192., 84.], 0.);
  for i in 0..(s.margin / 82.).ceil() as u32 {
    for (x, seed) in [(-47. - i as f64 * 82., i), (1650. + i as f64 * 82., i + 521)] {
      let u = x + 46. * (super::noise(seed + 33) - 0.5);
      stupa(s, u, 342. + 21. * super::noise(seed), 0.13 + 0.25 * super::noise(seed + 77), WOOD, RUST);
    }
  }
  for i in 0..43 {
    let x = 32. + i as f64 * 36. + super::noise(i) * 29.;
    let r = 0.055 + 0.19 * super::noise(i + 62).powi(3);
    stupa(s, x, 358. + super::noise(i + 91) * 18., r, SLATE, WOOD);
  }
  belt(s, 352., 14., [SHALE, ROCK, OCHRE]);
  for (x, y, r) in [
    (147., 83., 0.46),
    (791., 81., 0.59),
    (875., 79., 0.29),
    (596., 91., 0.72),
    (660., 87., 0.22),
  ] {
    stupa(s, x + 192., y + 227., r, OCHRE, WOOD);
  }
  belt(s, 293., 25., [SHALE, ROCK, LIME]);
  for i in 0..42 {
    let x = 26. + super::noise(i + 31) * 1550.;
    let y = 223. + 41. * super::noise(i + 21);
    let r = 11. + 28. * super::noise(i + 521);
    s.grove(x, y, r, [SHALE, LEAF, LIME]);
  }
  for (x, r) in [(314., 0.43), (413., 0.4), (538., 0.37), (231., 0.29)] {
    stupa(s, x + 192., 253., r, RED, RUST);
  }
  stupa(s, 638., 236., 0.98, RED, RUST);
  stupa(s, 910., 227., 0.64, RUST, INK);
  belt(s, 201., 32., [PINE, LEAF, LIME]);
  for i in 0..40 {
    let x = super::noise(i + 457) * 1599.;
    let y = 153. + super::noise(i + 810) * 41.;
    s.poly(&[(x - 124., y), (x, y + 5.), (x + 97., y + 2.), (x + 21., y - 2.)], LEAF);
  }
  // A sunlit track winds behind the nearest stand of toddy palms.
  s.poly(&[(525., 0.), (795., 105.), (1010., 149.), (870., 185.), (1087., 151.),
    (862., 95.), (731., 0.)], OCHRE);
  s.poly(&[(621., 0.), (839., 98.), (1046., 149.), (846., 88.), (693., 0.)], GOLD);
  for (x, y, h) in [(221., 116., 152.), (267., 124., 107.), (1174., 86., 160.),
    (1271., 62., 242.), (1346., 43., 192.), (1434., 92., 104.)] {
    let u = x + 0.08 * h;
    let v = y + h;
    s.line((x, y), (u, v), h * 0.047, INK);
    s.line((x - 2., y), (u - 2., v), h * 0.013, WOOD);
    s.poly(&[(x - 8., y), (x + 6., y + 2.), (x + 114. * s.side, y - 17.)], PINE);
    s.grove(x, y - 4., h * 0.16, [PINE, LEAF, LIME]);
    for j in 0..17 {
      let a = j as f64 * 2.4;
      let r = h * (0.12 + 0.13 * super::noise(x as u32 + j));
      let p = |t: f64, w: f64| (u + r * (t * a.cos() - w * a.sin()),
        v + r * (t * a.sin() + w * a.cos() - t * t * 0.38));
      s.poly(&[p(0., 0.), p(0.68, 0.22), p(1., 0.16), p(0.88, 0.),
        p(1., -0.12), p(0.65, -0.23)], if j % 4 == 0 { LEAF } else { PINE });
    }
  }
  for i in 0..56 {
    let x = super::noise(i + 80) * 1600.;
    let y = (x - 620.).abs() * 0.15 - super::noise(i + 201) * 108.;
    s.grove(x, y, 35. + super::noise(i + 441) * 49., [INK, PINE, LEAF]);
  }
  for i in 0..(s.margin / 38.).ceil() as u32 + 1 {
    for x in [-24. - i as f64 * 38., 1624. + i as f64 * 38.] {
      let h = super::texture(x * 0.005 + 12., 7.) * 122.;
      s.grove(x, h, 53., [INK, PINE, LEAF]);
      s.grove(x, h - 72., 71., [INK, PINE, LEAF]);
    }
  }
}

#[test]
fn palms_and_groves_continue_past_the_original_frame() {
  let terrain = super::Terrain::Bagan;
  let view = super::View::new(3200, 900, terrain);
  let art = Shore::new(terrain, &view, 3200, [1.; 3], 1., 0., 0.).unwrap();
  for col in [740, 2460] {
    assert!((510..770).any(|y| art.sample(col, y as f64 / 900.).is_some()));
  }
}

#[test]
fn temple_door_keeps_its_position_at_high_resolution() {
  let terrain = super::Terrain::Bagan;
  for (w, h) in [(1920, 1080), (3840, 2160), (5120, 1440)] {
    let view = super::View::new(w, h, terrain);
    let art = Shore::new(terrain, &view, w as usize, [1.; 3], 1., 0., 0.).unwrap();
    let col = ((638. / 1600. - view.left) * w as f64 / view.span) as usize;
    assert_eq!(art.sample(col, 636. / 900.), Some(super::cel::pigment([23., 32., 43.])));
  }
}

fn belt(s: &mut Shore, y: f64, size: f64, inks: [u8; 3]) {
  let count = (s.margin / (0.8 * size)).ceil() as i32;
  for i in -count..(2020. / size) as i32 + count {
    let n = (i + y as i32).unsigned_abs();
    let x = size * (0.8 * i as f64 + super::noise(n));
    let lift = size * (super::texture(x * 0.006 + 12., y) - 0.5) + 9. * (x * 0.009 + y).sin();
    s.grove(x, y + lift, size * (0.63 + super::noise(n + 812)), inks);
  }
}

fn stupa(s: &mut Shore, x: f64, y: f64, r: f64, face: u8, shade: u8) {
  let p = |a: f64, b: f64| (x + r * a, y + r * b);
  for (w, h, b) in [
    (101., 32., 0.),
    (83., 54., 32.),
    (63., 16., 86.),
    (52., 14., 102.),
  ] {
    s.rect(x - w * r, y + b * r, 2. * w * r, h * r, shade);
    s.rect(x - w * r, y + b * r, (1.15 + 0.37 * s.side) * w * r, h * r, face);
    if r > 0.35 {
      for j in -3..=3 {
        let u = w * j as f64 / 4.;
        s.rect(x + u * r, y + (b + 3.) * r, 4. * r, (h - 7.) * r, shade);
      }
      s.rect(x - w * r, y + (b + h - 7.) * r, 1.12 * w * r, 2. * r, GOLD);
    }
    s.rect(
      x - (w + 5.) * r,
      y + (b + h - 5.) * r,
      (2. * w + 10.) * r,
      5. * r,
      shade,
    );
  }
  for side in [-1., 1.] {
    let a = side * 72.;
    s.poly(&[p(a - 13., 84.), p(a, 151.), p(a + 13., 84.)], shade);
    s.poly(
      &[
        p(0., 114.),
        p(side * 50., 114.),
        p(side * 32., 149.),
        p(side * 15., 175.),
        p(side * 8., 207.),
        p(0., 229.),
      ],
      if side < 0. { face } else { shade },
    );
  }
  s.poly(&[p(-10., 198.), p(0., 268.), p(10., 198.)], OCHRE);
  for i in 0..7 {
    let w = (18. - i as f64 * 2.) * r;
    s.rect(x - w, y + (198. + i as f64 * 8.) * r, w * 2., 5. * r, STRAW);
  }
  s.poly(&[p(-6., 249.), p(0., 313.), p(6., 249.)], WHITE);
  s.poly(
    &[
      p(-26., 1.),
      p(-26., 64.),
      p(0., 98.),
      p(26., 64.),
      p(26., 1.),
    ],
    face,
  );
  s.poly(
    &[
      p(-11., 0.),
      p(-11., 39.),
      p(0., 57.),
      p(11., 39.),
      p(11., 0.),
    ],
    INK,
  );
}
