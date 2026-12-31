use super::relief::{ROCK, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:arashiyama",
  base: [42., 83., 48.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Bamboo,
    layers: [ROCK, ROCK, WOODS, WOODS, WOODS],
    roughness: 0.0014,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/arashiyama.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  std::array::from_fn(|k| {
    let d = k as f64;
    let u = x + 12.;
    let grain = super::texture(u * 53., d) - 0.5;
    let hill = (x * (7. + d) + d * 2.4).sin();
    0.31 + 0.088 * d + 0.092 * hill + grain * 0.084
  })
}
