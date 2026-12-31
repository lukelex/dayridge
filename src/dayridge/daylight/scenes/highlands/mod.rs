use super::relief::{Material::*, ROCK};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:highlands",
  base: [75., 87., 48.],
  shore: 0.74,
  snowline: 0.,
  ridges,
  render: super::Render {
    landmark: Some(((350., 302., 125., 666.), super::shore::Shore::castle)),
    mist: super::terrain::Mist::Low,
    climate: super::season::Climate::Heath,
    layers: [
      ROCK,
      (Grass, [47., 54., 57.], [176., 149., 78.]),
      (Grass, [47., 54., 57.], [176., 149., 78.]),
      (Grass, [47., 54., 57.], [176., 149., 78.]),
      (Grass, [47., 54., 57.], [176., 149., 78.]),
    ],
    inversion: true,
    moon_trail: (0.48, 0.86),
    pigment: [38., 80., 77.],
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
      0 => 0.35 - 0.15 * super::smooth(1. - (x - 0.699).abs() / 0.26) + grain * 0.031 + hill * 0.05,
      4 => 0.799 - 0.088 * super::smooth(1. - (x - 0.312).abs() / 0.24) + grain * 0.019,
      _ => {
        0.36 + 0.095 * d + 0.088 * hill + 0.06 * (super::texture(u * 9., d) - 0.5) + grain * 0.02
      }
    }
  })
}
