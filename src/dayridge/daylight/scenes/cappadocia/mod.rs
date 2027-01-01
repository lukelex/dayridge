use super::shore::*;

fn draw(s: &mut Shore) {
  for (x, y, r, ink) in [
    (93., 80., 1.22, RED),
    (302., 203., 0.57, SLATE),
    (414., 12., 0.42, RUST),
    (535., 107., 0.29, STRAW),
    (226., 22., 0.24, WHITE),
  ] {
    let mut last = (0., 19.);
    for (width, h) in
      [(13., 20.), (36., 52.), (48., 79.), (46., 99.), (37., 114.), (19., 124.), (0., 127.)]
    {
      for (a, b, c) in [(-1., 1., ink), (-0.66, -0.38, STRAW), (0.12, 0.42, WHITE)] {
        let point = |f: f64, (w, v): (f64, f64)| (x + f * w * r, y + v * r);
        let top = (width, h);
        s.poly(&[point(a, last), point(b, last), point(b, top), point(a, top)], c);
      }
      for i in -4..=4 {
        let t = i as f64 * 0.22;
        s.line(
          (x + t * last.0 * r, y + last.1 * r),
          (x + t * width * r, y + h * r),
          1.25 * r,
          if t * s.side > 0.28 { STRAW } else { WOOD },
        );
      }
      last = (width, h);
    }
    for dx in [-6., 5.] {
      s.rect(x + dx * r, y + 7. * r, r, 14. * r, INK);
    }
    s.rect(x - 7. * r, y, 14. * r, 9. * r, WOOD);
    s.rect(x - 8. * r, y + 7. * r, 16. * r, 2. * r, INK);
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:cappadocia",
  base: [83., 57., 66.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Steppe,
    focus: 0.58,

    landmark: Some(((463.0, 578.0, 291.0, 433.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Scree, [117., 83., 100.], [233., 183., 144.]),
      (Crag, [147., 102., 103.], [255., 214., 166.]),
      (Crag, [108., 72., 77.], [225., 164., 118.]),
      (Grass, [83., 57., 66.], [201., 145., 93.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let heights = [
    super::terrain::profile(x, &[(0.0, 0.44), (0.23, 0.48), (0.63, 0.42), (1.0, 0.46)]),
    super::terrain::profile(x, &[(0.0, 0.48), (0.32, 0.57), (0.75, 0.5), (1.0, 0.47)]),
    super::terrain::profile(
      x,
      &[(0.0, 0.57), (0.2, 0.65), (0.45, 0.56), (0.69, 0.61), (1.0, 0.51)],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.65),
        (0.15, 0.72),
        (0.21, 0.51),
        (0.22, 0.49),
        (0.24, 0.61),
        (0.27, 0.55),
        (0.32, 0.7),
        (0.348, 0.58),
        (0.355, 0.577),
        (0.369, 0.67),
        (0.385, 0.53),
        (0.396, 0.52),
        (0.412, 0.65),
        (0.49, 0.75),
        (0.54, 0.64),
        (0.562, 0.54),
        (0.572, 0.54),
        (0.59, 0.65),
        (0.62, 0.58),
        (0.66, 0.41),
        (0.68, 0.4),
        (0.73, 0.61),
        (0.78, 0.5),
        (0.84, 0.67),
        (1.0, 0.58),
      ],
    ),
    super::terrain::profile(x, &[(0.0, 0.68), (0.45, 0.82), (0.7, 0.71), (1.0, 0.65)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.25)
}
