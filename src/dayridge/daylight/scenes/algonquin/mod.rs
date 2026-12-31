use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:algonquin",
  base: [12., 62., 48.],
  shore: 0.65,
  snowline: 0.,
  ridges,
  render: super::Render {
    landmark: Some(((67., 431., 229., 585.), super::shore::Shore::pines_left)),
    layers: [(Forest, [14., 41., 48.], [96., 129., 77.]); 5],
    moon_trail: (0.31, 0.54),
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
    {
      let bank = 0.445 + 0.063 * d + 0.035 * hill + grain * 0.028;
      let tree = u * (330. - d * 58.);
      let center = 0.25 + 0.5 * super::noise(tree.floor() as u32 + 83 * k as u32);
      let tip = (1. - (tree.fract() - center).abs() * 2.9).max(0.);
      let pine = tip * (0.016 + d * 0.014) * super::noise(tree.floor() as u32 + 701 * k as u32);
      bank - pine
        + if k == 4 {
          0.108
            - 0.158 * super::smooth((x - 0.673) / 0.22)
            - 0.135 * super::smooth((0.32 - x) / 0.22)
        } else {
          0.
        }
    }
  })
}
