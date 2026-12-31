use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:great-wall",
  base: [23., 45., 46.],
  shore: 1.0,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Heath,
    focus: 0.58,
    sky_spans: true,
    landmark: Some(((217., 1166., 433., 812.), draw)),
    layers: [
      (Crag, [71., 87., 117.], [155., 166., 166.]),
      (Forest, [48., 71., 91.], [120., 139., 117.]),
      (Forest, [36., 63., 66.], [131., 150., 81.]),
      (Grass, [55., 72., 42.], [169., 156., 70.]),
      (Forest, [23., 45., 46.], [99., 123., 50.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return extend(x, ridges, Edge::Hills);
  }
  let heights = [
    profile(
      x,
      &[
        (0.0, 0.326),
        (0.15, 0.248),
        (0.27, 0.303),
        (0.4, 0.207),
        (0.55, 0.284),
        (0.74, 0.211),
        (0.9, 0.242),
        (1.0, 0.196),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.345),
        (0.17, 0.397),
        (0.34, 0.322),
        (0.49, 0.395),
        (0.7, 0.329),
        (0.87, 0.399),
        (1.0, 0.336),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.488),
        (0.12, 0.403),
        (0.29, 0.486),
        (0.41, 0.442),
        (0.53, 0.554),
        (0.68, 0.435),
        (0.87, 0.512),
        (1.0, 0.443),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.529),
        (0.14, 0.627),
        (0.27, 0.532),
        (0.39, 0.597),
        (0.53, 0.539),
        (0.65, 0.468),
        (0.77, 0.599),
        (0.89, 0.645),
        (1.0, 0.574),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.601),
        (0.16, 0.722),
        (0.32, 0.648),
        (0.46, 0.748),
        (0.63, 0.543),
        (0.73, 0.553),
        (0.87, 0.714),
        (1.0, 0.686),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.029, 0.032, 0.021, 0.035][k]
  })
}

// Project the parapet onto the ridge, then bring it toward the viewer
// down the near slope. Coordinates are measured from the mask's lower left.
const ROUTE: &[(f64, f64, f64)] = &[
  (9., 221., 7.),
  (98., 279., 9.),
  (215., 333., 11.),
  (319., 302., 12.),
  (405., 265., 14.),
  (521., 311., 15.),
  (598., 330., 16.),
  (686., 344., 19.),
  (799., 382., 21.),
  (857., 337., 23.),
  (820., 291., 26.),
  (732., 246., 31.),
  (677., 178., 39.),
  (745., 150., 45.),
  (936., 112., 58.),
  (1015., 84., 75.),
  (1032., 15., 90.),
];

fn draw(s: &mut Shore) {
  s.tint(WOOD, [105., 88., 71.], 0.);
  s.tint(STRAW, [195., 167., 121.], 0.);
  s.tint(SLATE, [66., 62., 58.], 0.);
  for (i, p) in ROUTE.windows(2).enumerate() {
    let (x, y, w) = p[0];
    let (u, v, r) = p[1];
    let height =
      |x: f64, y: f64, w: f64| (y - w * 1.4).min(812. - ridges((217. + x) / 1600.)[3] * 900. - 5.);
    s.poly(
      &[(x, height(x, y, w)), (x, y), (u, v), (u, height(u, v, r))],
      WOOD,
    );
    s.line((x, y), (u, v), w, SLATE);
    s.line((x, y), (u, v), w * 0.64, STRAW);
    let count = ((u - x).hypot(v - y) / (w * 0.38)).ceil() as usize;
    for j in 0..count {
      let t = j as f64 / count as f64;
      let width = w + (r - w) * t;
      for side in [-1., 1.] {
        let a = x + (u - x) * t;
        let b = y + (v - y) * t;
        let angle = (v - y).atan2(u - x);
        s.rect(
          a - side * angle.sin() * width * 0.48,
          b + side * angle.cos() * width * 0.48,
          width * 0.21,
          width * 0.27,
          SLATE,
        );
      }
    }
    if [2, 5, 8, 11, 13, 15].contains(&i) {
      tower(s, x, y, w * 1.8);
    }
  }
  // The nearest rampart disappears into the trees on the lower slope.
  for i in 0..96 {
    let x = 620. + super::noise(i) * 510.;
    let height = 22. + 53. * super::noise(i + 115) + (1130. - x) * 0.16;
    s.pine(x, 0., height);
  }
}

fn tower(s: &mut Shore, x: f64, y: f64, r: f64) {
  let p = |a: f64, b: f64| (x + a * r, y + b * r);
  s.poly(
    &[p(-0.72, -0.6), p(-0.59, 0.65), p(0.59, 0.65), p(0.72, -0.6)],
    WOOD,
  );
  s.poly(
    &[p(0.21, -0.6), p(0.18, 0.65), p(0.59, 0.65), p(0.72, -0.6)],
    SLATE,
  );
  for a in [-0.48, -0.24, 0., 0.32] {
    s.rect(x + a * r, y + 0.19 * r, r * 0.13, r * 0.24, INK);
  }
  s.poly(
    &[p(-0.76, 0.6), p(-0.32, 0.91), p(0.33, 0.91), p(0.77, 0.6)],
    INK,
  );
  s.line(p(-0.76, 0.6), p(0.77, 0.6), r * 0.05, STRAW);
}
