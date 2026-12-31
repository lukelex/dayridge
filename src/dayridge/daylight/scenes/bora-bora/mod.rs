use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:bora-bora",
  base: [9., 94., 77.],
  shore: 0.61,
  snowline: 0.,
  ridges,
  render: super::Render {
    landmark: Some(((877., 610., 91., 549.), super::shore::Shore::bungalows)),
    south: true,
    climate: super::season::Climate::Tropical,
    layers: [
      (Crag, [25., 59., 74.], [135., 158., 95.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
    ],
    folds: (0.42, 0.72),
    haze_by_layer: [0.13, 0.14, 0.09, 0.04, 0.01],
    moon_trail: (0.60, 1.12),
    pigment: [47., 204., 180.],
    water: super::Water::Reef(0.71),
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    match k {
      0 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.66),
            (0.22, 0.52),
            (0.38, 0.32),
            (0.41, 0.19),
            (0.46, 0.21),
            (0.51, 0.37),
            (0.58, 0.30),
            (0.64, 0.46),
            (0.8, 0.63),
            (1., 0.66),
          ],
        ) + detail * 0.48
      }
      _ => {
        0.65 + d * 0.041
          - (0.345 - d * 0.032) * super::smooth(1. - (x - 0.43 - d * 0.033).abs() / 0.49)
          + detail * (0.78 - d * 0.14)
      }
    }
  })
}
