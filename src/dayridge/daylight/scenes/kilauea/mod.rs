use super::shore::*;

#[test]
fn fissures_stay_hot_when_the_crater_goes_dark() {
  let terrain = super::Terrain::Kilauea;
  let view = super::View::new(1600, 900, terrain);
  let lake = Shore::new(terrain, &view, 1600, [0.04; 3], 0., 0., 0.).unwrap();
  assert!((545..645).any(|y| {
    lake.sample(500, y as f64 / 900.).is_some_and(|c| c[0] > 190. && c[2] < 40.)
  }));
  assert_eq!(lake.sample(500, 0.41), None);
}

fn draw(s: &mut Shore) {
  s.tint(RED, [234., 48., 7.], 0.89);
  s.tint(STRAW, [255., 155., 32.], 1.);
  // Broken crust along the rim of the lava lake.
  for (x, y, w) in [(0., 45., 314.), (223., 68., 482.), (404., 14., 365.)] {
    let mut last = y;
    for i in 0..32 {
      let u = x + w * i as f64 / 32.;
      let v = u + w / 32.;
      let r = super::noise(u as u32);
      let next = y + 12. * r;
      let h = 2. + r * 7.;
      s.poly(&[(u, last), (u, last + h), (v, next + h), (v, next)], RED);
      if r > 0.32 {
        s.poly(&[(u, last), (u, last + 2.), (v, next + 1.), (v, next)], STRAW);
      }
      last = next;
    }
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:kilauea",
  base: [23., 21., 34.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    focus: 0.49,

    landmark: Some(((395.0, 774.0, 106.0, 648.0), draw)),
    layers: [
      (Crag, [37., 35., 56.], [121., 101., 91.]),
      (Crag, [37., 35., 56.], [121., 101., 91.]),
      (Crag, [37., 35., 56.], [121., 101., 91.]),
      (Scree, [40., 35., 49.], [100., 81., 84.]),
      (Crag, [23., 21., 34.], [86., 72., 71.]),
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
    super::terrain::profile(x, &[(0.0, 0.39), (0.48, 0.44), (0.71, 0.4), (1.0, 0.42)]),
    super::terrain::profile(
      x,
      &[(0.0, 0.45), (0.27, 0.49), (0.56, 0.47), (0.85, 0.49), (1.0, 0.44)],
    ),
    super::terrain::profile(x, &[(0.0, 0.52), (0.24, 0.57), (0.68, 0.55), (1.0, 0.51)]),
    super::terrain::profile(x, &[(0.0, 0.58), (0.36, 0.64), (0.66, 0.62), (1.0, 0.56)]),
    super::terrain::profile(x, &[(0.0, 0.66), (0.32, 0.79), (0.61, 0.75), (1.0, 0.64)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.25)
}
