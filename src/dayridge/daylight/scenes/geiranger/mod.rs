use super::relief::{Material::*, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:geiranger",
  base: [14., 57., 68.],
  shore: 0.72,
  snowline: 0.25,
  ridges,
  render: super::Render {
    landmark: Some(((832., 96., 48., 648.), super::shore::Shore::ship)),
    mist: super::terrain::Mist::Cascade,
    climate: super::season::Climate::Polar,
    layers: [
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      (Crag, [21., 45., 64.], [100., 134., 103.]),
      WOODS,
    ],
    folds: (0.4, -0.36),
    focus: 0.32,
    inversion: true,
    moon_trail: (0.43, 0.75),
    pigment: [16., 81., 98.],
    water: super::Water::Channel,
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
    {
      // Successive headlands alternate across the narrow channel.
      let side = if k % 2 == 0 { x } else { 1. - x };
      let inlet = super::smooth((side - 0.32 + 0.079 * d) / 0.37);
      0.17
        + 0.085 * d
        + 0.46 * inlet
        + 0.062 * hill
        + 0.034 * grain
        + 0.09 * (super::texture(u * 11., d) - 0.5)
    }
  })
}
