use super::shore::*;

fn draw(s: &mut Shore) {
  s.tint(RED, [103., 98., 91.], 0.);
  s.tint(RUST, [65., 66., 75.], 0.);
  s.tint(STRAW, [218., 184., 134.], 0.);
  s.tint(WOOD, [147., 119., 98.], 0.);
  s.tint(SLATE, [54., 78., 101.], 0.);
  s.tint(PINE, [19., 62., 59.], 0.);
  s.tint(WHITE, [208., 190., 155.], 0.);
  s.poly(
    &[
      (0., 0.),
      (65., 58.),
      (144., 101.),
      (189., 177.),
      (306., 207.),
      (396., 162.),
      (462., 69.),
      (558., 0.),
    ],
    INK,
  );
  s.poly(&[(69., 37.), (154., 171.), (311., 221.), (435., 143.), (487., 37.)], PINE);
  for (x, y, w) in [(4., 4., 126.), (84., 48., 110.), (357., 44., 135.), (414., 2., 112.)] {
    s.poly(&[(x, y), (x + w * 0.29, y + 47.), (x + w * 0.38, y + 88.),
      (x + w * 0.71, y + 96.), (x + w, y + 7.)], SHALE);
    for j in 0..8 {
      let u = x + w * (0.12 + 0.078 * j as f64);
      let h = 26. + super::noise(j + x as u32) * 45.;
      s.poly(&[(u, y), (u + 12., y + h), (u + 21., y + h + 7.),
        (u + 13., y + 26.), (u + 18., y + 22.)], ROCK);
    }
  }
  for i in 0..20 {
    let x = 85. + i as f64 * 20.;
    let y = 176. - (x - 278.).abs() * 0.53;
    s.grove(x, y, 13. + super::noise(i) * 21., [PINE, LEAF, LIME]);
  }
  s.rect(246., 216., 69., 88., WOOD);
  for x in [247., 264., 281., 298.] {
    s.rect(x, 232., 4., 72., STRAW);
    s.rect(x + 5., 266., 7., 26., INK);
    s.poly(&[(x - 2., 300.), (x + 2., 328.), (x + 6., 300.)], SLATE);
  }
  s.poly(&[(233., 299.), (265., 334.), (280., 429.), (293., 335.), (325., 299.)], INK);
  s.poly(&[(238., 300.), (265., 334.), (280., 429.), (275., 329.), (268., 300.)], SLATE);
  s.line((280., 414.), (280., 438.), 2.5, GOLD);
  s.poly(&[(280., 428.), (271., 440.), (281., 436.), (287., 441.)], GOLD);
  for (x, y, w, h) in [
    (155., 145., 125., 83.),
    (278., 150., 109., 104.),
    (221., 131., 94., 62.),
    (119., 76., 76., 62.),
    (323., 65., 112., 59.),
  ] {
    s.rect(x, y, w, h, WOOD);
    s.rect(x, y, w * (0.6 + 0.23 * s.side), h, STRAW);
    s.poly(
      &[(x - 5., y + h), (x + 16., y + h + 31.), (x + w - 12., y + h + 31.), (x + w + 4., y + h)],
      SLATE,
    );
    for i in 0..6 {
      let u = x + w * i as f64 / 6.;
      s.rect(u, y, 5., h, WHITE);
      s.poly(&[(u - 6., y), (u, y + h * 0.8), (u + 5., y)], WHITE);
      s.rect(u + 7., y + h * 0.51, 5., h * 0.34, LIGHT);
      s.poly(&[(u + 6., y + h * 0.84), (u + 9., y + h * 0.94), (u + 13., y + h * 0.84)], INK);
      s.rect(u, y + h - 5., 5., 11., STRAW);
    }
  }
  for j in 0..34 {
    let x = 84. + super::noise(j) * 356.;
    let y = 63. + (1. - ((x - 251.) / 210.).abs()) * 58. + super::noise(j + 43) * 27.;
    let w = 16. + super::noise(j + 99) * 27.;
    s.rect(x, y, w, 21., if j % 3 == 0 { STRAW } else { WOOD });
    s.poly(&[(x - 2., y + 21.), (x + w * 0.42, y + 39.), (x + w + 3., y + 21.)], SLATE);
    s.rect(x + 5., y + 6., 4., 9., INK);
  }
  for (x, y, r) in [(111., 82., 0.54), (192., 101., 0.66), (276., 76., 0.7), (388., 64., 0.43)] {
    s.cabin(x, y, r);
  }
  for i in 0..20 {
    let x = 43. + i as f64 * 23.;
    let y = 16. + super::noise(i) * 36.;
    s.cabin(x, y, 0.28 + 0.21 * super::noise(i + 32));
  }
  for (x, y, r) in [(57., 71., 18.), (151., 96., 26.), (179., 89., 15.),
    (265., 72., 24.), (350., 121., 23.), (386., 109., 20.), (484., 62., 19.)] {
    s.grove(x, y, r, [PINE, LEAF, LIME]);
  }
  s.poly(&[(18., 8.), (29., 37.), (214., 29.), (393., 36.), (526., 27.),
    (541., 6.), (356., 1.), (210., 0.)], WOOD);
  s.poly(&[(29., 37.), (214., 29.), (393., 36.), (526., 27.), (391., 31.),
    (210., 24.), (28., 32.)], WHITE);
  for x in [47., 119., 224., 364., 427., 490.] {
    s.rect(x, 0., 27., 48., STRAW);
    s.rect(x + 16., 0., 11., 48., WOOD);
    s.poly(&[(x - 3., 48.), (x + 14., 77.), (x + 31., 48.)], INK);
    s.rect(x + 9., 28., 4., 10., LIGHT);
    s.rect(x - 2., 43., 31., 4., WHITE);
  }
  for i in 0..57 {
    let x = 4. + super::noise(i + 72) * 541.;
    let h = 2. + super::noise(i + 9) * 10.;
    s.poly(&[(x - 4., 0.), (x, h), (x + h, h * 0.82), (x + 17., 0.)], if i % 3 == 0 { ROCK } else { SHALE });
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:mont-saint-michel",
  base: [53., 71., 68.],
  shore: 0.68,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Heath,
    focus: 0.61,
    // The distant marsh is only a few pixels deep at gallery size.
    // Keep the channels sharp with the full-resolution ridge profiles.
    relief_samples: 275.,
    moon_trail: (0.58, 1.1),
    landmark: Some(((694.0, 558.0, 442.0, 612.0), draw)),
    layers: [
      (Marsh, [64., 102., 123.], [86., 132., 147.]),
      (Forest, [29., 76., 84.], [95., 140., 101.]),
      (Marsh, [65., 125., 69.], [157., 183., 71.]),
      (Marsh, [98., 152., 160.], [132., 188., 185.]),
      (Marsh, [72., 123., 72.], [196., 180., 101.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

#[test]
fn the_towers_meet_the_tidal_waterline() {
  let terrain = super::Terrain::MontSaintMichel;
  let view = super::View::new(1600, 900, terrain);
  let art = Shore::new(terrain, &view, 1600, [1.; 3], 1., 0., 0.).unwrap();
  for x in [754, 826, 931, 1071, 1134, 1197] {
    assert!(art.sample(x, LANDSCAPE.shore).is_some());
    assert!(art.sample(x, LANDSCAPE.shore + 0.002).is_none());
  }
}

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Plain);
  }
  let heights = [
    super::terrain::profile(x, &[(0., 0.59), (0.12, 0.61), (0.17, 0.604),
      (0.37, 0.64), (0.77, 0.64), (0.93, 0.60), (1., 0.603)]),
    super::terrain::profile(x, &[(0.0, 0.64), (0.65, 0.65), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.65), (0.56, 0.66), (1.0, 0.65)]),
    super::terrain::profile(x, &[(0.0, 0.66), (0.45, 0.67), (1.0, 0.66)]),
    super::terrain::profile(x, &[(0., 0.661), (0.12, 0.677), (0.23, 0.67),
      (0.31, 0.682), (0.8, 0.69), (0.91, 0.666), (1., 0.675)]),
  ];
  std::array::from_fn(|k| heights[k] + (super::texture(x * [47., 310., 70., 26., 39.][k], k as f64) - 0.5)
    * [0.009, 0.014, 0.004, 0.005, 0.006][k])
}
