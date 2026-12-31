use super::shore::*;

fn draw(s: &mut Shore) {
  s.poly(
    &[(211., 0.), (230., 91.), (221., 155.), (191., 195.), (236., 164.), (249., 86.), (248., 0.)],
    INK,
  );
  for (i, (x, y, w)) in [
    (85., 197., 78.),
    (167., 235., 108.),
    (264., 266., 93.),
    (347., 242., 92.),
    (425., 201., 96.),
    (117., 158., 68.),
    (324., 177., 85.),
  ]
  .into_iter()
  .enumerate()
  {
    let base = 95. + super::noise(i as u32) * 63.;
    let elbow = 0.58 * x + 96.;
    s.poly(&[(231., base), (elbow, y - 36.), (x, y), (elbow, y - 26.), (235., base + 15.)], INK);
    for j in 0..24 {
      let t = j as f64 / 12. - 1.;
      let u = x + t * (w - 21.);
      let v = y + (1. - t * t) * 26. + 12. * super::noise((31 * i + j) as u32);
      s.poly(
        &[
          (u - 22., v),
          (u - 11., v + 12.),
          (u + 11., v + 13.),
          (u + 23., v - 3.),
          (u + 7., y - 6.),
          (u - 9., y - 2.),
        ],
        if j % 5 == 0 { PINE } else { INK },
      );
    }
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:serengeti",
  base: [68., 50., 57.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Steppe,
    focus: 0.32,
    south: true,
    landmark: Some(((238.0, 524.0, 352.0, 712.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Grass, [103., 67., 65.], [232., 188., 99.]),
      (Grass, [103., 67., 65.], [232., 188., 99.]),
      (Grass, [103., 67., 65.], [232., 188., 99.]),
      (Grass, [68., 50., 57.], [204., 139., 52.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Plain);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[(0.0, 0.57), (0.23, 0.6), (0.65, 0.58), (0.79, 0.54), (1.0, 0.59)],
    ),
    super::terrain::profile(x, &[(0.0, 0.62), (0.41, 0.65), (1.0, 0.59)]),
    super::terrain::profile(x, &[(0.0, 0.65), (0.66, 0.68), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.69), (0.53, 0.72), (1.0, 0.67)]),
    super::terrain::profile(x, &[(0.0, 0.77), (0.36, 0.74), (1.0, 0.82)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.07)
}
