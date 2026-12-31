use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:kirkjufell",
  base: [25., 42., 56.],
  shore: 0.72,
  snowline: 0.39,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Polar,
    focus: 0.67,
    aurora: true,
    water: super::Water::Northern,
    moon_trail: (0.51, 1.2),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [39., 51., 77.], [137., 133., 118.]),
      (Grass, [38., 56., 59.], [144., 150., 94.]),
      (Grass, [25., 42., 56.], [112., 109., 73.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.41),
        (0.14, 0.45),
        (0.2, 0.39),
        (0.31, 0.49),
        (0.57, 0.56),
        (0.81, 0.48),
        (1.0, 0.42),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.48), (0.22, 0.51), (0.34, 0.55), (0.74, 0.59), (1.0, 0.47)],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.67),
        (0.35, 0.62),
        (0.51, 0.51),
        (0.59, 0.4),
        (0.63, 0.29),
        (0.66, 0.24),
        (0.69, 0.25),
        (0.72, 0.32),
        (0.75, 0.46),
        (0.8, 0.55),
        (1.0, 0.66),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.59), (0.34, 0.66), (0.55, 0.58), (0.65, 0.52), (0.77, 0.59), (1.0, 0.67)],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.62), (0.21, 0.67), (0.48, 0.71), (0.77, 0.66), (1.0, 0.61)],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.18)
}
