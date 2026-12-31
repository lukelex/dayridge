use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:rio-de-janeiro",
  base: [27., 52., 46.],
  shore: 0.73,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    south: true,
    focus: 0.61,
    sky_spans: true,
    moon_trail: (0.48, 1.07),
    pigment: [23., 111., 137.],
    landmark: Some(((135., 1220., 400., 657.), draw)),
    layers: [
      (Crag, [73., 89., 128.], [168., 163., 179.]),
      (Forest, [48., 77., 97.], [99., 129., 133.]),
      (Crag, [52., 62., 82.], [147., 133., 125.]),
      (Forest, [30., 57., 54.], [102., 131., 66.]),
      (Forest, [27., 52., 46.], [72., 96., 44.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return extend(x, ridges, Edge::Plain);
  }
  let heights = [
    profile(
      x,
      &[
        (0.0, 0.381),
        (0.16, 0.433),
        (0.27, 0.417),
        (0.48, 0.554),
        (0.75, 0.512),
        (0.96, 0.571),
        (1.0, 0.555),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.485),
        (0.2, 0.549),
        (0.32, 0.479),
        (0.54, 0.611),
        (0.8, 0.586),
        (1.0, 0.636),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.671),
        (0.36, 0.682),
        (0.48, 0.585),
        (0.53, 0.445),
        (0.56, 0.341),
        (0.59, 0.303),
        (0.62, 0.296),
        (0.65, 0.317),
        (0.69, 0.392),
        (0.74, 0.591),
        (0.8, 0.684),
        (1.0, 0.759),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.576),
        (0.16, 0.519),
        (0.24, 0.531),
        (0.35, 0.621),
        (0.53, 0.661),
        (0.63, 0.537),
        (0.71, 0.484),
        (0.77, 0.492),
        (0.83, 0.568),
        (0.92, 0.704),
        (1.0, 0.756),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.623),
        (0.19, 0.607),
        (0.37, 0.705),
        (0.61, 0.643),
        (0.79, 0.624),
        (0.88, 0.687),
        (1.0, 0.747),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.02, 0.019, 0.012, 0.021, 0.027][k]
  })
}

// The cableway runs from Morro da Urca to the summit of Sugarloaf.
fn draw(s: &mut Shore) {
  s.tint(WHITE, [221., 207., 178.], 0.);
  s.tint(SLATE, [89., 111., 133.], 0.);
  for layer in 0..2 {
    for i in 0..61 {
      let seed = i + layer * 80;
      let x = i as f64 * 19. + super::noise(seed) * 14.;
      let h =
        (1. - x / 1350.) * (17. + 66. * super::noise(seed + 220)) * (1. - 0.46 * layer as f64);
      let w = 12. + super::noise(seed + 41) * 23.;
      s.rect(x, 0., w, h, if i % 3 == 0 { STRAW } else { WHITE });
      s.rect(x, 0., w * 0.28, h, SLATE);
      for j in 1..(h / 8.) as u32 {
        s.rect(
          x + w * 0.38,
          8. * j as f64,
          w * 0.5,
          3.,
          if j % 3 == 0 { LIGHT } else { SLATE },
        );
      }
    }
  }
  for i in 0..33 {
    let x = i as f64 * 36.;
    let h = 9. + super::noise(i + 15) * 18.;
    s.rect(x, 0., 2., h, INK);
    for j in 0..7 {
      let a = j as f64 * 0.52;
      s.line((x, h), (x + a.cos() * 10., h + 7. * a.sin() - 3.), 3., PINE);
    }
  }
  for (x, y) in [(373., 147.), (805., 389.)] {
    s.rect(x, y - 18., 44., 22., SLATE);
    s.rect(x - 3., y, 50., 6., WHITE);
    s.rect(x + 8., y - 6., 28., 5., LIGHT);
  }
  for i in 0..40 {
    let point = |t: f64| (395. + 432. * t, 150. + 242. * t - 111. * t * (1. - t));
    let t = i as f64 / 40.;
    s.line(point(t), point(t + 0.025), 2., INK);
    if i == 19 || i == 32 {
      let (x, y) = point(t);
      s.rect(x, y - 17., 2., 19., INK);
      s.rect(x - 14., y - 32., 29., 17., RED);
      s.rect(x - 12., y - 25., 25., 8., LIGHT);
    }
  }
}
