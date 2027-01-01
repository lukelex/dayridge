use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:mount-bromo",
  base: [16., 30., 42.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Rainforest,
    focus: 0.42,
    folds: (0.405, 0.94),
    south: true,
    inversion: true,
    mist: super::terrain::Mist::Low,
    haze_by_layer: [0.64, 0.44, 0.16, 0.36, 0.02],
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Scree, [47., 44., 65.], [175., 137., 110.]),
      (Crag, [27., 39., 52.], [152., 127., 81.]),
      (Scree, [73., 69., 87.], [181., 160., 141.]),
      (Forest, [16., 30., 42.], [69., 91., 67.]),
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
      &[(0.0, 0.44), (0.29, 0.42), (0.49, 0.38), (0.68, 0.19), (0.83, 0.36), (1.0, 0.41)],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.48),
        (0.26, 0.54),
        (0.47, 0.47),
        (0.57, 0.38),
        (0.64, 0.39),
        (0.68, 0.48),
        (0.84, 0.53),
        (1.0, 0.42),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.68),
        (0.2, 0.63),
        (0.3, 0.52),
        (0.36, 0.407),
        (0.385, 0.349),
        (0.399, 0.355),
        (0.425, 0.342),
        (0.438, 0.36),
        (0.49, 0.49),
        (0.6, 0.61),
        (1.0, 0.72),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.57), (0.2, 0.67), (0.52, 0.71), (0.84, 0.62), (1.0, 0.52)],
    ) + 0.021 * (super::texture((x + 1.) * 90., 7.) - 0.5),
    super::terrain::profile(
      x,
      &[(0.0, 0.71), (0.29, 0.84), (0.61, 0.79), (0.82, 0.7), (1.0, 0.61)],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.25)
}
