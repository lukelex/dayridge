use super::relief::{Material::*, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:milford",
  base: [9., 62., 56.],
  shore: 0.73,
  snowline: 0.,
  ridges,
  render: super::Render {
    landmark: Some(((796., 91., 67., 657.), super::shore::Shore::boat)),
    mist: super::terrain::Mist::Spray,
    south: true,
    climate: super::season::Climate::Rainforest,
    layers: [
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      WOODS,
    ],
    folds: (0.59, 0.84),
    inversion: true,
    moon_trail: (0.43, 0.75),
    pigment: [16., 81., 98.],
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
      0 => 0.49 - 0.23 * edge + detail,
      1 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.39),
            (0.22, 0.32),
            (0.39, 0.645),
            (0.45, 0.478),
            (0.49, 0.45),
            (0.556, 0.246),
            (0.59, 0.181),
            (0.64, 0.384),
            (0.66, 0.416),
            (0.724, 0.681),
            (0.81, 0.39),
            (0.93, 0.31),
            (1., 0.22),
          ],
        ) + detail * 0.91
      }
      _ => {
        0.78 + 0.081 * (d - 2.)
          - 0.61 * super::smooth((0.465 - x) / 0.36)
          - 0.7 * super::smooth((x - 0.69) / 0.334)
          + detail * 0.66
      }
    }
  })
}
