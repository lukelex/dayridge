use super::relief::{Material::*, ROCK};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:lofoten",
  base: [22., 54., 80.],
  shore: 0.69,
  snowline: 0.32,
  ridges,
  render: super::Render {
    landmark: Some(((883., 654., 117., 621.), super::shore::Shore::cabins)),
    climate: super::season::Climate::Polar,
    layers: [
      ROCK,
      ROCK,
      ROCK,
      (Grass, [28., 46., 58.], [140., 132., 78.]),
      (Grass, [28., 46., 58.], [140., 132., 78.]),
    ],
    folds: (0.60, 1.42),
    aurora: true,
    moon_trail: (0.57, 1.26),
    pigment: [16., 81., 98.],
    water: super::Water::Northern,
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
    match k {
      0 => 0.445 - 0.21 * edge + detail,
      1 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.19),
            (0.09, 0.24),
            (0.15, 0.21),
            (0.26, 0.48),
            (0.35, 0.55),
            (0.44, 0.37),
            (0.51, 0.29),
            (0.542, 0.204),
            (0.568, 0.213),
            (0.596, 0.116),
            (0.617, 0.124),
            (0.648, 0.207),
            (0.66, 0.28),
            (0.702, 0.29),
            (0.75, 0.393),
            (0.78, 0.362),
            (0.87, 0.46),
            (0.94, 0.29),
            (1., 0.32),
          ],
        ) + detail * 0.92
      }
      2 => {
        0.74 - 0.64 * super::smooth((0.39 - x) / 0.45) - 0.29 * super::smooth((x - 0.53) / 0.44)
          + detail * 0.7
      }
      3 => {
        0.77 - 0.37 * super::smooth((0.3 - x) / 0.4) - 0.22 * super::smooth((x - 0.43) / 0.49)
          + detail * 0.53
      }
      _ => {
        0.73 - 0.092 * super::smooth((x - 0.45) / 0.38) - 0.1 * super::smooth((0.28 - x) / 0.4)
          + detail * 0.29
      }
    }
  })
}
