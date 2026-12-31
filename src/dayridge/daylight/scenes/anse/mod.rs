use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:anse",
  base: [12., 68., 76.],
  shore: 0.56,
  snowline: 0.,
  ridges,
  render: super::Render {
    south: true,
    climate: super::season::Climate::Tropical,
    layers: [(Forest, [9., 64., 64.], [99., 158., 85.]); 5],
    focus: 0.12,
    lightning_x: Some(0.42),
    moon_trail: (0.57, 1.26),
    pigment: [47., 204., 180.],
    water: super::Water::Reef(0.52),
    haze: 0.14,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/anse.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    0.515 + 0.033 * d + 0.32 * (x - 0.47).abs() + 0.29 * detail
  })
}
