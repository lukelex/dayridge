use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:salar-de-uyuni",
  base: [37., 35., 56.],
  shore: 0.51,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Arid,
    focus: 0.62,
    south: true,
    pigment: [166., 187., 203.],
    moon_trail: (0.51, 1.6),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [37., 35., 56.], [121., 101., 91.]),
      (Crag, [37., 35., 56.], [121., 101., 91.]),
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
      &[
        (0.0, 0.48),
        (0.23, 0.47),
        (0.39, 0.49),
        (0.53, 0.45),
        (0.61, 0.39),
        (0.64, 0.4),
        (0.72, 0.46),
        (1.0, 0.49),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.46), (0.12, 0.45), (0.34, 0.49), (0.63, 0.47), (1.0, 0.49)],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.49), (0.48, 0.5), (0.63, 0.46), (0.76, 0.49), (1.0, 0.48)],
    ),
    super::terrain::profile(x, &[(0.0, 0.5), (0.62, 0.49), (1.0, 0.5)]),
    super::terrain::profile(x, &[(0.0, 0.51), (0.34, 0.5), (1.0, 0.51)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.06)
}
