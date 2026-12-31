use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:giza",
  base: [139., 73., 42.],
  shore: 1.0,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Desert,
    focus: 0.49,
    sky_spans: true,
    pigment: [93., 74., 56.],
    landmark: Some(((229., 1090., 307., 631.), draw)),
    layers: [
      (Sandstone, [145., 88., 60.], [230., 183., 133.]),
      (Gypsum, [149., 94., 63.], [222., 156., 89.]),
      (Gypsum, [161., 98., 65.], [251., 205., 134.]),
      (Sandstone, [116., 64., 43.], [206., 133., 69.]),
      (Gypsum, [139., 73., 42.], [240., 174., 98.]),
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
        (0.0, 0.529),
        (0.22, 0.586),
        (0.65, 0.617),
        (0.83, 0.589),
        (1.0, 0.547),
      ],
    ),
    profile(
      x,
      &[(0.0, 0.633), (0.46, 0.605), (0.79, 0.661), (1.0, 0.621)],
    ),
    profile(
      x,
      &[(0.0, 0.686), (0.44, 0.667), (0.76, 0.685), (1.0, 0.645)],
    ),
    profile(
      x,
      &[
        (0.0, 0.701),
        (0.22, 0.763),
        (0.56, 0.806),
        (0.82, 0.729),
        (1.0, 0.719),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.836),
        (0.19, 0.793),
        (0.42, 0.849),
        (0.66, 0.828),
        (1.0, 0.739),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.012, 0.005, 0.025, 0.005][k]
  })
}

// The seam from apex to near corner separates the two limestone faces.
fn draw(s: &mut Shore) {
  let (left, right) = limestone(s.side);
  s.tint(STRAW, left, 0.);
  s.tint(WOOD, right, 0.);
  s.tint(SLATE, [104., 61., 50.], 0.);
  for (x, y, h, corner) in [
    (855., 67., 164., -51.),
    (595., 45., 254., 76.),
    (305., 28., 221., -88.),
    (823., 19., 69., 22.),
    (928., 18., 53., 19.),
    (1006., 14., 41., 14.),
  ] {
    let left = x - h * 1.24;
    let right = x + h * 1.26;
    let apex = (x, y + h);
    let foot = (x + corner, y - 13.);
    s.poly(&[(left, y), apex, foot], STRAW);
    s.poly(&[foot, apex, (right, y)], WOOD);
    for j in 1..(h / 4.) as u32 {
      let t = j as f64 * 4. / h;
      let point = |a: f64, b: f64| (x + (a - x) * t, y + h + (b - y - h) * t);
      let (a, b) = point(foot.0, foot.1);
      let (c, d) = if j % 3 == 0 {
        point(right, y)
      } else {
        point(left, y)
      };
      let f = super::noise(j + 33);
      s.poly(
        &[(a, b), (a + (c - a) * f, b + (d - b) * f), (a, b - 1.8)],
        SLATE,
      );
    }
    if h > 250. {
      s.poly(
        &[
          apex,
          (x - 55., y + h - 45.),
          (x + 12., y + h - 52.),
          (x + 55., y + h - 45.),
        ],
        WHITE,
      );
    }
  }
  // A caravan crossing the plateau gives the blocks their scale.
  for (x, y) in [(36., 3.), (83., 6.), (142., 8.), (179., 9.)] {
    let p = |u: f64, v: f64| (x + u, y + v);
    s.poly(
      &[
        p(0., 13.),
        p(5., 19.),
        p(13., 17.),
        p(17., 15.),
        p(20., 23.),
        p(26., 22.),
        p(21., 20.),
        p(18., 10.),
        p(3., 10.),
      ],
      INK,
    );
    for a in [2., 6., 13., 16.] {
      s.rect(x + a, y, 1.7, 12., INK);
    }
    s.rect(x + 8., y + 17., 4., 9., INK);
  }
}

fn limestone(side: f64) -> (super::Color, super::Color) {
  let face = |t| super::mix([117., 66., 44.], [239., 189., 119.], t);
  (face(0.58 - 0.42 * side), face(0.42 + 0.42 * side))
}

#[test]
fn opposite_sun_directions_light_opposite_faces() {
  for side in [-1., 1.] {
    let (left, right) = limestone(side);
    assert!((right[0] - left[0]) * side > 0.);
  }
}
