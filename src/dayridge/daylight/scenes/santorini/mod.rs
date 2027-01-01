use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:santorini",
  base: [66., 44., 64.],
  shore: 0.69,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Arid,
    focus: 0.33,
    relief_samples: 465.,
    pigment: [13., 65., 144.],
    moon_trail: (0.52, 1.29),
    landmark: Some(((0., 808., 411., 621.), draw)),
    haze_by_layer: [0.46, 0.27, 0.14, 0.07, 0.02],
    layers: [
      (Caldera, [81., 100., 152.], [132., 155., 186.]),
      (Caldera, [53., 67., 112.], [159., 131., 137.]),
      (Caldera, [71., 43., 67.], [201., 129., 83.]),
      (Caldera, [66., 43., 62.], [182., 102., 73.]),
      (Caldera, [42., 40., 58.], [136., 78., 61.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

// Ash and lava beds dip together around the rim of the caldera.
pub(super) fn beds(x: f64, y: f64, depth: f64, side: f64, fold: f64, chip: f64) -> f64 {
  let bed = (y + 0.054 * x + 0.014 * fold + 0.004 * chip) * 18.;
  let edge = bed.fract();
  let face = super::cel::bands(fold + side * (chip - 0.5) + 0.21 * (chip - 0.5));
  if depth < 0.009 + 0.006 * chip {
    0.78 + 0.22 * face
  } else if edge < 0.22 {
    0.09 + 0.24 * face
  } else {
    0.18 + 0.49 * face + 0.22 * super::smooth((edge - 0.72) * 6.)
  }
}

#[test]
fn ash_cap_stays_above_the_lava_beds() {
  for side in [-1., 0., 1.] {
    let bed = |depth| beds(0.7, 0.57, depth, side, 0.5, 0.5);
    assert!(bed(0.004) > bed(0.04));
  }
}

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.56),
        (0.34, 0.59),
        (0.55, 0.56),
        (0.61, 0.576),
        (0.63, 0.614),
        (0.7, 0.63),
        (0.79, 0.596),
        (0.816, 0.552),
        (0.87, 0.543),
        (0.91, 0.54),
        (1.0, 0.55),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.58),
        (0.49, 0.67),
        (0.61, 0.676),
        (0.68, 0.716),
        (0.82, 0.688),
        (0.892, 0.637),
        (0.914, 0.601),
        (1.0, 0.61),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.31),
        (0.15, 0.42),
        (0.29, 0.51),
        (0.42, 0.64),
        (0.55, 0.71),
        (1.0, 0.72),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.46),
        (0.2, 0.51),
        (0.35, 0.63),
        (0.45, 0.72),
        (1.0, 0.74),
      ],
    ),
    super::terrain::profile(x, &[(0.0, 0.54), (0.16, 0.6), (0.32, 0.69), (1.0, 0.74)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.16)
}

// Oia's white terraces descend toward the caldera.
fn draw(s: &mut Shore) {
  s.tint(WHITE, [255., 249., 230.], 0.);
  s.tint(SLATE, [126., 164., 215.], 0.);
  s.tint(RED, [26., 116., 195.], 0.);
  s.tint(RUST, [17., 56., 128.], 0.);
  s.tint(PINE, [57., 95., 63.], 0.);
  s.tint(WOOD, [174., 52., 104.], 0.);
  s.tint(ROCK, [125., 75., 66.], 0.);
  s.tint(SHALE, [62., 48., 67.], 0.);
  s.tint(OCHRE, [193., 117., 79.], 0.);
  s.poly(&[(-310., 0.), (-234., 39.), (-187., 114.), (-127., 149.), (-92., 232.),
    (0., 315.), (450., 149.), (620., 74.), (720., 22.), (747., 0.)], SHALE);
  s.poly(&[(-228., 39.), (-175., 108.), (-23., 208.), (34., 171.),
    (-65., 110.), (-84., 79.), (-141., 89.)], ROCK);
  s.poly(&[(-251., 16.), (-173., 60.), (-98., 63.), (-26., 96.),
    (-69., 60.), (-158., 41.)], OCHRE);
  for i in 0..8 {
    let x = -171. + i as f64 * 23.;
    let y = 223. + 0.65 * x;
    house(s, x, y, 45., 43. + 36. * super::noise(i + 12));
    s.grove(x, y - 12., 14., [PINE, LEAF, LIME]);
  }
  for i in 0..24 {
    let x = 30. * i as f64;
    let y = 264. - 0.34 * x;
    let h = y * (0.55 + 0.45 * super::noise(i + 109));
    s.poly(&[(x, y), (x + 34., y - 8.), (x + 67., y - h), (x + 24., y - h * 0.84)], ROCK);
    s.poly(&[(x, y), (x + 23., y - h * 0.81), (x + 4., y - h * 0.61)], OCHRE);
  }
  s.poly(&[(0., 96.), (197., 77.), (263., 53.), (358., 52.), (455., 22.),
    (581., 21.), (389., 12.), (314., 37.), (218., 42.), (91., 78.), (0., 72.)], ROCK);
  s.poly(&[(0., 96.), (197., 77.), (263., 53.), (180., 68.), (88., 77.)], OCHRE);
  for i in 0..17 {
    let x = i as f64 * 16.;
    let y = 62. - i as f64 * 3.;
    s.rect(x, y, 17., 4., STRAW);
    s.rect(x, y - 4., 4., 6., ROCK);
  }
  for i in 0..11 {
    let x = i as f64 * 32.;
    house(s, x, 280. - 0.36 * x, 49., 37. + super::noise(i + 60) * 28.);
  }
  for i in 0..39 {
    let x = (i % 13) as f64 * 47. + 22. * super::noise(i);
    let y = 239. - x * 0.31 - 37. * (i / 13) as f64 + 33. * super::noise(i + 56);
    let w = 43. + 47. * super::noise(i + 95);
    if y > 36. {
      house(s, x, y, w, 39. + 27. * super::noise(i + 7));
    }
  }
  for (x, y, r) in [(513., 89., 0.68), (285., 114., 1.12)] {
    house(s, x - 67. * r, y, 144. * r, 96. * r);
    s.rect(x - 49. * r, y + 95. * r, 98. * r, 29. * r, WHITE);
    for j in -2..=2 {
      s.rect(
        x + (j as f64 * 18. - 3.) * r,
        y + 100. * r,
        6. * r,
        17. * r,
        RUST,
      );
    }
    // Nested half circles leave a dark strip on the seaward side.
    for (dx, w, ink) in [(0., 56., RUST), (-10., 46., RED)] {
      let mut arc = vec![];
      for j in 0..=24 {
        let a = std::f64::consts::PI * j as f64 / 24.;
        arc.push((x + (dx + w * a.cos()) * r, y + (124. + 58. * a.sin()) * r));
      }
      s.poly(&arc, ink);
    }
    s.rect(x - 2. * r, y + 180. * r, 4. * r, 25. * r, WHITE);
    s.rect(x - 10. * r, y + 196. * r, 20. * r, 4. * r, WHITE);
    s.poly(&[(x - 47. * r, y + 132. * r), (x - 37. * r, y + 157. * r),
      (x - 14. * r, y + 173. * r), (x - 29. * r, y + 151. * r)], SLATE);
  }
  for (x, y, w) in [
    (119., 111., 98.),
    (212., 82., 71.),
    (442., 47., 103.),
    (533., 35., 91.),
  ] {
    house(s, x, y, w, 48.);
    for j in 0..9 {
      s.rect(x + w * j as f64 / 9., y + 50., 1.5, 10., RUST);
    }
    s.rect(x, y + 59., w, 1.4, RUST);
    // Bougainvillea spills down the terrace corners.
    for i in 0..92 {
      let n = x as u32 * 103 + i;
      let t = super::noise(n);
      let dx = (super::noise(n + 99) - 0.5) * (34. - 27. * t);
      s.rect(x + dx + 4., y + 54. - t * 40., 4., 3., if i % 3 == 0 { PINE } else { WOOD });
    }
  }
  for i in 0..24 {
    let x = super::noise(i + 89) * 674.;
    let y = 132. - 0.15 * x - 18. * super::noise(i + 36);
    s.grove(x, y, 7. + super::noise(i + 27) * 15., [PINE, LEAF, LIME]);
  }
  for i in 0..16 {
    let x = i as f64 * 43.;
    let h = (9. + super::noise(i + 24) * 17.) * (1.2 - x / 1000.);
    s.poly(&[(x, 0.), (x + 27., h), (x + 47., h * 0.68), (x + 81., 0.)], INK);
  }
}

fn house(s: &mut Shore, x: f64, y: f64, w: f64, h: f64) {
  s.rect(x, y, w, h, SLATE);
  s.rect(x + w * 0.24, y, w * 0.76, h, WHITE);
  s.rect(x + w * 0.24, y + h - 7., w * 0.76, 3., SLATE);
  s.rect(x - 2., y + h - 4., w + 5., 7., WHITE);
  s.rect(x + w * 0.38, y, 0.16 * w, h * 0.66, RUST);
  s.rect(x + w * 0.69, y + h * 0.36, w * 0.16, h * 0.28, LIGHT);
}
