use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:gasadalur",
  base: [24., 35., 48.],
  shore: 0.76,
  snowline: 0.14,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Heath,
    focus: 0.67,
    pigment: [23., 68., 93.],
    moon_trail: (0.58, 1.13),
    landmark: Some(((738.0, 517.0, 301.0, 684.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [49., 66., 87.], [127., 133., 113.]),
      (Grass, [23., 64., 53.], [152., 187., 73.]),
      (Crag, [25., 39., 54.], [104., 89., 73.]),
      (Crag, [24., 35., 48.], [80., 72., 62.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.61),
        (0.18, 0.6),
        (0.38, 0.56),
        (0.53, 0.4),
        (0.63, 0.32),
        (0.69, 0.36),
        (0.85, 0.25),
        (1.0, 0.26),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.69),
        (0.2, 0.65),
        (0.34, 0.59),
        (0.43, 0.49),
        (0.51, 0.27),
        (0.54, 0.25),
        (0.64, 0.27),
        (0.69, 0.33),
        (0.79, 0.42),
        (0.91, 0.34),
        (1.0, 0.32),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.78),
        (0.25, 0.77),
        (0.32, 0.58),
        (0.43, 0.46),
        (0.56, 0.45),
        (0.73, 0.51),
        (0.89, 0.44),
        (1.0, 0.45),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.78),
        (0.26, 0.77),
        (0.32, 0.61),
        (0.46, 0.54),
        (0.65, 0.55),
        (0.71, 0.57),
        (0.82, 0.51),
        (1.0, 0.49),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.79),
        (0.33, 0.77),
        (0.39, 0.65),
        (0.54, 0.59),
        (0.64, 0.61),
        (0.73, 0.63),
        (0.79, 0.57),
        (1.0, 0.54),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.22)
}

const CABINS: [(f64, f64, f64); 6] = [
  (28., 252., 0.38),
  (83., 251., 0.53),
  (147., 247., 0.41),
  (208., 236., 0.58),
  (313., 230., 0.43),
  (418., 245., 0.56),
];

// The village is on a sloping shelf. Keep both ends of each foundation
// below the grass crest, even where the pasture dips toward the stream.
fn foundation(x: f64, y: f64, r: f64) -> f64 {
  let pasture = (0..=8)
    .map(|i| ridges((738. + x + 11. * r * i as f64) / 1600.)[2])
    .fold(0., f64::max);
  y.min(684. - 900. * pasture - 6.)
}

#[test]
fn cabins_stand_on_grass_above_the_cliff() {
  for (x, y, r) in CABINS {
    let floor = (684. - foundation(x, y, r)) / 900.;
    for i in 0..=44 {
      let profile = ridges((738. + x + 2. * r * i as f64) / 1600.);
      assert!(profile[2] < floor && floor < profile[3], "cabin at {x}");
    }
  }
}

// Múlafossur drops from the pasture into the Atlantic.
fn draw(s: &mut Shore) {
  s.tint(RED, [193., 90., 64.], 0.);
  s.tint(RUST, [136., 66., 52.], 0.);
  s.tint(WHITE, [222., 238., 231.], 0.);
  s.tint(SLATE, [123., 165., 176.], 0.);
  for (x, y, r) in CABINS {
    let y = foundation(x, y, r);
    s.poly(&[(x, y), (x + 81. * r, y), (x + 95. * r, y - 4.), (x - 4., y - 2.)], PINE);
    s.cabin(x, y, r);
    s.rect(x + 5. * r, y + 29. * r, 67. * r, 4. * r, PINE);
    s.rect(x + 54. * r, y + 37. * r, 6. * r, 15. * r, INK);
  }
  s.poly(&[(248., 195.), (282., 195.), (297., 145.), (316., 0.), (252., 0.), (252., 94.)], INK);
  for i in 0..18 {
    let x = 251. + super::noise(i) * 24.;
    let dx = -8. + super::noise(i + 21) * 26.;
    let h = 174. + super::noise(i + 38) * 14.;
    s.poly(
      &[
        (x, h),
        (x + 3., h),
        (x + 8., h - 26.),
        (x + dx + 7., 4.),
        (x + dx, 3.),
        (x + 3., h - 29.),
      ],
      if i % 3 == 0 { WHITE } else { SLATE },
    );
  }
  for i in 0..32 {
    let x = 225. + super::noise(i + 12) * 90.;
    let h = 2. + super::noise(i + 86) * 14.;
    s.poly(&[(x - 13., 0.), (x, h), (x + 21., 0.)], if i % 4 == 0 { WHITE } else { SLATE });
  }
  for i in 1..420 {
    let t = super::noise(i);
    let x = 271. + (super::noise(i + 421) - 0.5) * (38. + 104. * t * t);
    let y = (1. - t) * 74. * super::noise(i + 850);
    s.rect(x, y, 0.8 + t * 3., 1.4, if i % 3 == 0 { WHITE } else { SLATE });
  }
}
