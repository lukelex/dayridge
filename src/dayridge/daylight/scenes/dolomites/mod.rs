use super::relief::{Material::*, ROCK, WOODS};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:dolomites",
  base: [22., 62., 59.],
  shore: 1.,
  snowline: 0.13,
  ridges,
  render: super::Render {
    landmark: Some(((186., 390., 158., 709.), super::shore::Shore::lodge)),
    layers: [
      ROCK,
      (Crag, [72., 61., 80.], [236., 184., 138.]),
      (CliffBase, [93., 90., 98.], [213., 188., 156.]),
      WOODS,
      (Grass, [63., 89., 47.], [201., 196., 101.]),
    ],
    folds: (0.5, 0.32),
    inversion: true,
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
      1 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.45),
            (0.22, 0.37),
            (0.273, 0.472),
            (0.296, 0.268),
            (0.33, 0.221),
            (0.35, 0.143),
            (0.376, 0.127),
            (0.389, 0.216),
            (0.404, 0.16),
            (0.428, 0.394),
            (0.441, 0.255),
            (0.479, 0.192),
            (0.525, 0.099),
            (0.556, 0.11),
            (0.571, 0.218),
            (0.583, 0.17),
            (0.596, 0.405),
            (0.635, 0.264),
            (0.663, 0.216),
            (0.703, 0.288),
            (0.722, 0.423),
            (0.77, 0.51),
            (1., 0.3),
          ],
        ) + detail * 0.84
      }
      0 => 0.54 - 0.264 * edge + detail,
      2 => 0.643 - 0.111 * edge + detail * 0.45 + 0.043 * (x * 27.).sin(),
      3 => 0.765 - 0.186 * x + detail * 0.42 - super::texture(x * 480., 2.) * 0.024,
      _ => 0.70 + 0.17 * x + 0.036 * (x * 10.).sin() + detail * 0.15,
    }
  })
}
