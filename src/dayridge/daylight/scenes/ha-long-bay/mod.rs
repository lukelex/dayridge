use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:ha-long-bay",
  base: [17., 42., 55.],
  shore: 0.67,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    focus: 0.55,
    folds: (0.56, 0.08),
    mist: super::terrain::Mist::Low,
    pigment: [24., 128., 111.],
    haze_by_layer: [0.66, 0.49, 0.32, 0.16, 0.04],
    moon_trail: (0.56, 1.4),
    landmark: Some(((765.0, 182.0, 160.0, 603.0), draw)),
    layers: [
      (Crag, [70., 102., 121.], [145., 171., 161.]),
      (Crag, [48., 84., 94.], [115., 150., 137.]),
      (Crag, [37., 68., 81.], [81., 123., 103.]),
      (Crag, [25., 52., 62.], [99., 125., 89.]),
      (Forest, [12., 41., 46.], [81., 115., 66.]),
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
        (0.0, 0.47),
        (0.15, 0.43),
        (0.26, 0.52),
        (0.34, 0.41),
        (0.46, 0.53),
        (0.58, 0.47),
        (0.7, 0.56),
        (0.85, 0.39),
        (1.0, 0.44),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.51),
        (0.2, 0.56),
        (0.27, 0.42),
        (0.33, 0.39),
        (0.36, 0.48),
        (0.41, 0.62),
        (0.57, 0.58),
        (0.61, 0.42),
        (0.64, 0.4),
        (0.66, 0.36),
        (0.71, 0.41),
        (0.74, 0.59),
        (1.0, 0.54),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.55),
        (0.11, 0.51),
        (0.15, 0.35),
        (0.19, 0.3),
        (0.22, 0.34),
        (0.25, 0.59),
        (0.29, 0.62),
        (0.42, 0.6),
        (0.44, 0.49),
        (0.49, 0.47),
        (0.52, 0.63),
        (0.78, 0.62),
        (1.0, 0.45),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.43),
        (0.08, 0.49),
        (0.12, 0.61),
        (0.28, 0.63),
        (0.31, 0.51),
        (0.35, 0.48),
        (0.39, 0.54),
        (0.4, 0.66),
        (0.57, 0.68),
        (0.71, 0.63),
        (0.75, 0.32),
        (0.78, 0.27),
        (0.82, 0.3),
        (0.85, 0.44),
        (0.86, 0.57),
        (1.0, 0.51),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.32),
        (0.05, 0.4),
        (0.08, 0.63),
        (0.14, 0.68),
        (0.75, 0.69),
        (0.87, 0.64),
        (0.91, 0.43),
        (0.96, 0.36),
        (1.0, 0.37),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.39)
}

// A two-masted junk in the channel seen from Ti Top island.
fn draw(s: &mut Shore) {
  s.tint(RED, [168., 67., 37.], 0.);
  s.tint(RUST, [101., 41., 29.], 0.);
  s.poly(&[(0., 25.), (47., 16.), (141., 16.), (181., 29.), (159., 1.), (24., 1.)], INK);
  s.rect(19., 14., 118., 15., WOOD);
  s.rect(14., 28., 132., 3., INK);
  s.line((13., 13.), (154., 12.), 2., STRAW);
  for i in 0..9 {
    s.rect(25. + 12. * i as f64, 18., 7., 7., LIGHT);
  }
  for (x, r) in [(39., 0.67), (96., 1.)] {
    s.rect(x, 23., 3., 130. * r, INK);
    let p = |a: f64, b: f64| (x + r * a, 28. + b * r);
    s.line(p(0., 122.), (x - 36., 29.), 1., INK);
    s.line(p(0., 122.), (x + 73., 25.), 1., INK);
    s.poly(&[p(-8., 12.), p(2., 122.), p(49., 103.), p(68., 57.), p(62., 8.)], RED);
    for j in 0..6 {
      let y = 14. + j as f64 * 17.;
      let w = 66. - (y - 56.).abs() * 0.29;
      s.line(p(0., y + 1.), p(w, y - 3.), 1.3 * r, STRAW);
      s.poly(&[p(-4., y), p(w, y - 4.), p(w, y - 7.), p(-4., y - 2.)], RUST);
    }
  }
}
