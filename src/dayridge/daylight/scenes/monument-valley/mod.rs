use super::relief::Material::*;

// Nearly level sediment beds cross the vertical fractures of both Mittens.
pub(super) fn sandstone(x: f64, y: f64, depth: f64, side: f64, chip: f64) -> f64 {
  let u = x + 12.;
  let face = super::texture(u * 39., y * 2.8);
  let bed = (y * 51. + 0.18 * face + 0.09 * chip).fract();
  let sun = super::smooth((face - 0.5) * side * 4. + 0.5);
  let ledge = super::smooth((bed - 0.83) * 8.);
  0.19 + 0.47 * sun + 0.15 * chip + 0.12 * ledge - 0.12 * super::smooth(depth * 6.)
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:monument-valley",
  base: [104., 56., 52.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Arid,
    focus: 0.32,

    layers: [
      (Crag, [115., 62., 73.], [229., 145., 98.]),
      (Sandstone, [113., 50., 66.], [225., 129., 77.]),
      (Sandstone, [98., 40., 59.], [220., 113., 65.]),
      (CliffBase, [134., 61., 54.], [243., 148., 85.]),
      (Grass, [104., 56., 52.], [212., 138., 81.]),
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
    super::terrain::profile(x, &[(0.0, 0.55), (0.39, 0.52), (0.65, 0.54), (1.0, 0.5)]),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.62),
        (0.48, 0.56),
        (0.53, 0.48),
        (0.54, 0.43),
        (0.57, 0.42),
        (0.58, 0.49),
        (0.67, 0.57),
        (0.73, 0.52),
        (0.74, 0.37),
        (0.81, 0.36),
        (0.83, 0.4),
        (0.84, 0.51),
        (1.0, 0.63),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.68),
        (0.13, 0.57),
        (0.2, 0.48),
        (0.209, 0.406),
        (0.214, 0.398),
        (0.217, 0.321),
        (0.23, 0.318),
        (0.24, 0.3),
        (0.25, 0.28),
        (0.3, 0.29),
        (0.304, 0.34),
        (0.309, 0.346),
        (0.31, 0.45),
        (0.33, 0.44),
        (0.34, 0.34),
        (0.35, 0.35),
        (0.36, 0.49),
        (0.43, 0.57),
        (0.62, 0.65),
        (1.0, 0.61),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.67), (0.25, 0.55), (0.46, 0.67), (0.8, 0.57), (1.0, 0.65)],
    ),
    super::terrain::profile(x, &[(0.0, 0.71), (0.43, 0.8), (0.71, 0.73), (1.0, 0.68)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.14)
}
