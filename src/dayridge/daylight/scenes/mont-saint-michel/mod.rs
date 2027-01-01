use super::shore::*;

fn draw(s: &mut Shore) {
  s.tint(RED, [103., 98., 91.], 0.);
  s.tint(RUST, [65., 66., 75.], 0.);
  s.tint(STRAW, [175., 153., 122.], 0.);
  s.tint(WOOD, [109., 94., 81.], 0.);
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
  s.rect(246., 216., 69., 88., WOOD);
  for x in [247., 264., 281., 298.] {
    s.rect(x, 232., 4., 72., STRAW);
    s.rect(x + 5., 266., 7., 26., INK);
    s.poly(&[(x - 2., 300.), (x + 2., 328.), (x + 6., 300.)], SLATE);
  }
  s.poly(&[(233., 299.), (265., 334.), (280., 440.), (293., 335.), (325., 299.)], INK);
  for (x, y, w, h) in [
    (174., 159., 106., 88.),
    (278., 150., 109., 104.),
    (221., 131., 94., 62.),
    (119., 76., 76., 62.),
    (323., 65., 112., 59.),
  ] {
    s.rect(x, y, w, h, WOOD);
    s.poly(
      &[(x - 5., y + h), (x + 16., y + h + 31.), (x + w - 12., y + h + 31.), (x + w + 4., y + h)],
      SLATE,
    );
    for i in 0..6 {
      let u = x + w * i as f64 / 6.;
      s.rect(u, y, 5., h, STRAW);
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
  s.rect(29., 0., 497., 29., WOOD);
  for x in [47., 119., 239., 311., 427., 496.] {
    s.rect(x, 0., 27., 48., STRAW);
    s.rect(x + 16., 0., 11., 48., WOOD);
    s.poly(&[(x - 3., 48.), (x + 14., 77.), (x + 31., 48.)], INK);
    s.rect(x + 9., 28., 4., 10., LIGHT);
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
    moon_trail: (0.58, 1.1),
    landmark: Some(((694.0, 558.0, 442.0, 612.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Plain);
  }
  let heights = [
    super::terrain::profile(x, &[(0.0, 0.61), (0.45, 0.64), (1.0, 0.62)]),
    super::terrain::profile(x, &[(0.0, 0.64), (0.65, 0.65), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.65), (0.56, 0.66), (1.0, 0.65)]),
    super::terrain::profile(x, &[(0.0, 0.66), (0.45, 0.67), (1.0, 0.66)]),
    super::terrain::profile(x, &[(0.0, 0.67), (0.6, 0.68), (1.0, 0.67)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.05)
}
