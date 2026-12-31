use super::relief::{ROCK, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:zhangjiajie",
  base: [12., 68., 76.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    layers: [ROCK, ROCK, WOODS, WOODS, WOODS],
    artwork: super::Artwork::Pillars,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/zhangjiajie.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  std::array::from_fn(|k| {
    let h = super::ridge(x, k as u32);
    h + 0.04
  })
}
