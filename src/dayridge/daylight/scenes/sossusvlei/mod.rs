use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:sossusvlei",
  base: [132., 78., 64.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    south: true,
    climate: super::season::Climate::Desert,
    layers: [(Grass, [134., 54., 40.], [226., 134., 71.]); 5],
    roughness: 0.0014,
    focus: 0.32,
    artwork: super::Artwork::Dunes,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/sossusvlei.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    0.53 + 0.03 * d - 0.08 * edge + detail * 0.17
  })
}
