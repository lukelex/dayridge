use super::relief::{ROCK, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "",
  base: [12., 68., 76.],
  shore: 0.69,
  snowline: 0.31,
  ridges,
  render: super::Render {
    landmark: Some(((1090., 516., 198., 621.), super::shore::Shore::pines_right)),
    layers: [ROCK, ROCK, WOODS, WOODS, WOODS],
    haze_by_layer: [0.2, 0.14, 0.09, 0.04, 0.01],
    inversion: true,
    moon_trail: (0.38, 0.61),
    pigment: [32., 171., 169.],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    match k {
      0 => 0.34 - 0.16 * super::smooth(1. - (x - 0.51).abs() / 0.28) + detail,
      1 => {
        0.61 - 0.455 * super::smooth((0.6 - x) / 0.48) - 0.46 * super::smooth((x - 0.52) / 0.32)
          + detail
      }
      _ => {
        0.752 + 0.048 * (d - 2.) - (0.78 - 0.13 * d) * edge + detail * 0.57
          - 0.023 * super::texture(x * 512., d)
      }
    }
  })
}
