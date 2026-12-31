use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:reynisfjara",
  base: [30., 38., 53.],
  shore: 0.62,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tundra,
    layers: [
      (Crag, [19., 29., 47.], [114., 112., 108.]),
      (Crag, [19., 29., 47.], [114., 112., 108.]),
      (Basalt, [17., 22., 38.], [99., 103., 116.]),
      (Basalt, [17., 22., 38.], [99., 103., 116.]),
      (Basalt, [17., 22., 38.], [99., 103., 116.]),
    ],
    haze_by_layer: [0.33, 0.13, 0.09, 0.04, 0.01],
    focus: 0.32,
    pigment: [48., 76., 99.],
    water: super::Water::Surf,
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Beach);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    match k {
      0 => 0.68 - 0.32 * x.powi(5) + detail * 0.3,
      1 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.71),
            (0.382, 0.64),
            (0.411, 0.554),
            (0.428, 0.549),
            (0.449, 0.365),
            (0.46, 0.405),
            (0.469, 0.368),
            (0.483, 0.501),
            (0.494, 0.488),
            (0.518, 0.308),
            (0.526, 0.314),
            (0.54, 0.488),
            (0.582, 0.594),
            (0.619, 0.642),
            (0.676, 0.653),
            (0.712, 0.562),
            (0.725, 0.434),
            (0.736, 0.453),
            (0.748, 0.57),
            (0.761, 0.58),
            (0.77, 0.66),
            (1., 0.71),
          ],
        ) + detail * 0.48
      }
      _ => {
        let column = (x * 64. + 0.35 * super::texture(71. * x, d)).floor();
        0.13
          + 0.12 * (d - 2.)
          + 0.024 * column
          + 0.083 * super::noise(column as u32 + k as u32 * 91)
          + detail * 0.47
      }
    }
  })
}
