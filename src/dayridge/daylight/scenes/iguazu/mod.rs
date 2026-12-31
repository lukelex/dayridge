use super::relief::Material::*;
use super::smooth;

pub(super) fn moonbow(altitude: f64, moonlight: f64) -> f64 {
  smooth((moonlight - 0.74) / 0.23)
    * smooth((altitude - 24.) / 9.)
    * smooth((48. - altitude) / 9.)
}

#[test]
fn spray_needs_bright_oblique_moonlight() {
  assert_eq!(moonbow(36., 1.), 1.);
  assert_eq!(moonbow(36., 0.5), 0.);
  assert_eq!(moonbow(70., 1.), 0.);
  assert_eq!(moonbow(10., 1.), 0.);
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:iguazu",
  base: [12., 68., 76.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    south: true,
    climate: super::season::Climate::Tropical,
    layers: [(Forest, [9., 64., 64.], [99., 158., 85.]); 5],
    roughness: 0.012,
    artwork: super::Artwork::Falls,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/iguazu.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    0.355 + 0.034 * d - 0.025 * edge + detail * 0.24
  })
}
