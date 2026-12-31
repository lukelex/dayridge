use super::relief::Material::*;

#[test]
fn opposite_sun_directions_swap_the_lit_slopes() {
  let light = |x, side| drift(x, 1, 0.04, side);
  assert!(light(0., 1.) > light(0., -1.));
  assert!(light(0.24, 1.) < light(0.24, -1.));
}

pub(super) fn drift(x: f64, k: usize, depth: f64, side: f64) -> f64 {
  let slope = match k {
    1 => (13. * x).cos(),
    2 => -(9. * x).cos(),
    3 => -(7. * x).sin(),
    _ => (5. * x).sin(),
  };
  0.58 + 0.31 * slope * side + 0.09 * super::smooth(depth * 8.)
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:white-sands",
  base: [131., 140., 166.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Desert,
    focus: 0.4,

    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Gypsum, [131., 140., 166.], [255., 245., 220.]),
      (Gypsum, [131., 140., 166.], [255., 245., 220.]),
      (Gypsum, [131., 140., 166.], [255., 245., 220.]),
      (Gypsum, [131., 140., 166.], [255., 245., 220.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  let u = x.clamp(0., 1.);
  let heights = [
    super::terrain::profile(
      u,
      &[(0.0, 0.49), (0.21, 0.44), (0.49, 0.51), (0.74, 0.43), (1.0, 0.48)],
    ),
    0.55 + 0.038 * (13. * x).sin(),
    0.62 - 0.054 * (9. * x).sin(),
    0.71 + 0.084 * (7. * x).cos(),
    0.87 - 0.09 * (5. * x).cos(),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(u, k, (2. * u - 1.).abs()) * 0.035)
}
