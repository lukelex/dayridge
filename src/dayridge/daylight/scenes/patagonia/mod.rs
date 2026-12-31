use super::relief::{Material::*, ROCK};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:patagonia",
  base: [38., 58., 78.],
  shore: 0.76,
  snowline: 0.21,
  ridges,
  render: super::Render {
    south: true,
    climate: super::season::Climate::Steppe,
    layers: [
      ROCK,
      (Crag, [43., 48., 82.], [194., 161., 141.]),
      (CliffBase, [64., 68., 91.], [179., 163., 151.]),
      (Grass, [37., 45., 64.], [156., 124., 76.]),
      (Grass, [37., 45., 64.], [156., 124., 76.]),
    ],
    folds: (0.5, 0.32),
    inversion: true,
    moon_trail: (0.48, 0.86),
    pigment: [48., 143., 162.],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  std::array::from_fn(|k| {
    let d = k as f64;
    let u = x + 12.;
    let grain = super::texture(u * 53., d) - 0.5;
    let hill = (x * (7. + d) + d * 2.4).sin();
    match k {
      1 => {
        let peaks = super::terrain::profile(
          x.clamp(0., 1.),
          &[
            (0., 0.49),
            (0.25, 0.42),
            (0.316, 0.366),
            (0.349, 0.26),
            (0.367, 0.25),
            (0.404, 0.382),
            (0.431, 0.417),
            (0.447, 0.215),
            (0.469, 0.127),
            (0.477, 0.09),
            (0.493, 0.11),
            (0.518, 0.284),
            (0.54, 0.174),
            (0.569, 0.153),
            (0.591, 0.284),
            (0.609, 0.18),
            (0.649, 0.208),
            (0.679, 0.4),
            (0.8, 0.48),
            (1., 0.42),
          ],
        );
        peaks + grain * 0.041 + 0.018 * (super::texture(u * 250., d) - 0.5)
      }
      _ => {
        0.334
          + 0.114 * d
          + hill * 0.052
          + grain * 0.036
          + 0.077 * (super::texture(u * 13., d) - 0.5)
          + if k >= 3 {
            0.11 * super::smooth(1. - (x - 0.52).abs() * 2.6)
          } else {
            0.
          }
      }
    }
  })
}
