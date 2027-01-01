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
    pigment: [13., 65., 144.],
    moon_trail: (0.52, 1.29),
    landmark: Some(((26.0, 723.0, 352.0, 620.0), draw)),
    layers: [
      (Crag, [97., 98., 136.], [184., 156., 151.]),
      (Crag, [71., 70., 106.], [155., 133., 133.]),
      (Crag, [89., 57., 69.], [189., 137., 113.]),
      (Scree, [85., 56., 66.], [211., 155., 122.]),
      (Crag, [66., 44., 64.], [178., 117., 98.]),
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
        (0.0, 0.56),
        (0.34, 0.59),
        (0.55, 0.55),
        (0.7, 0.61),
        (0.91, 0.54),
        (1.0, 0.55),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.58),
        (0.49, 0.67),
        (0.67, 0.63),
        (0.82, 0.66),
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
  s.tint(SLATE, [145., 172., 202.], 0.);
  s.tint(RED, [26., 116., 195.], 0.);
  s.tint(RUST, [17., 56., 128.], 0.);
  s.tint(PINE, [57., 95., 63.], 0.);
  s.tint(WOOD, [174., 52., 104.], 0.);
  s.poly(&[(0., 177.), (0., 226.), (413., 89.), (619., 38.), (636., 0.), (450., 0.)], SLATE);
  for i in 0..39 {
    let x = (i % 13) as f64 * 47. + 22. * super::noise(i);
    let y = 209. - x * 0.31 - 34. * (i / 13) as f64 + 33. * super::noise(i + 56);
    let w = 43. + 47. * super::noise(i + 95);
    if y > 0. {
      house(s, x, y, w, 39. + 27. * super::noise(i + 7));
    }
  }
  for (x, y, r) in [(513., 62., 0.61), (285., 94., 1.0)] {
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
  }
  for (x, y, w) in [
    (119., 63., 98.),
    (212., 36., 71.),
    (442., 10., 103.),
    (504., 4., 91.),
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
}

fn house(s: &mut Shore, x: f64, y: f64, w: f64, h: f64) {
  s.rect(x, y, w, h, SLATE);
  s.rect(x + w * 0.24, y, w * 0.76, h, WHITE);
  s.rect(x + w * 0.24, y + h - 7., w * 0.76, 3., SLATE);
  s.rect(x - 2., y + h - 4., w + 5., 7., WHITE);
  s.rect(x + w * 0.38, y, 0.16 * w, h * 0.66, RUST);
  s.rect(x + w * 0.69, y + h * 0.36, w * 0.16, h * 0.28, LIGHT);
}
