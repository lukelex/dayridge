use super::shore::*;

fn draw(s: &mut Shore) {
  s.tint(RED, [238., 182., 119.], 0.);
  s.tint(RUST, [174., 86., 54.], 0.);
  for (x, h) in [(21., 81.), (39., 101.), (194., 76.), (210., 94.), (233., 60.)] {
    s.poly(&[(x, h), (x + 8., 27.), (x + 4., 0.), (x - 6., 0.), (x - 9., 32.)], PINE);
  }
  s.cabin(61., 0., 1.16);
  s.cabin(141., 0., 0.54);
}
use super::relief::Material::*;

pub(super) fn rows(x: f64, y: f64, flower: f64, side: f64) -> f64 {
  let distance = (y - 0.54).max(0.04);
  let lane = ((x - 0.62) * 3.6 / distance + 0.04 * flower).rem_euclid(1.) - 0.5;
  let crown = super::smooth((0.42 - lane.abs()) * 9.);
  crown * (0.51 + flower * 0.42 + side * lane * 0.36)
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:provence",
  base: [56., 41., 74.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Cropland,
    focus: 0.62,

    landmark: Some(((880.0, 245.0, 113.0, 570.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Forest, [36., 53., 46.], [119., 117., 68.]),
      (Lavender, [56., 41., 74.], [179., 131., 212.]),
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
    super::terrain::profile(
      x,
      &[(0.0, 0.49), (0.28, 0.43), (0.51, 0.49), (0.77, 0.42), (1.0, 0.47)],
    ),
    super::terrain::profile(x, &[(0.0, 0.51), (0.3, 0.54), (0.66, 0.48), (1.0, 0.52)]),
    super::terrain::profile(x, &[(0.0, 0.53), (0.42, 0.58), (0.73, 0.52), (1.0, 0.57)]),
    super::terrain::profile(x, &[(0.0, 0.57), (0.42, 0.61), (0.77, 0.56), (1.0, 0.62)]),
    0.63 + 0.025 * (6. * x).sin(),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.1)
}
