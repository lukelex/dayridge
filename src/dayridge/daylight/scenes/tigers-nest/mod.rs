use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:tigers-nest",
  base: [25., 46., 44.],
  shore: 1.0,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Alpine,
    mist: super::terrain::Mist::Low,
    focus: 0.41,
    sky_spans: true,
    landmark: Some(((335., 636., 344., 581.), draw)),
    layers: [
      (Crag, [75., 96., 120.], [161., 169., 175.]),
      (Forest, [48., 71., 84.], [106., 138., 119.]),
      (Forest, [27., 57., 60.], [82., 110., 70.]),
      (Crag, [60., 56., 64.], [170., 147., 121.]),
      (Forest, [25., 46., 44.], [64., 89., 49.]),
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
        (0.0, 0.144),
        (0.24, 0.196),
        (0.44, 0.256),
        (0.66, 0.364),
        (0.85, 0.304),
        (1.0, 0.214),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.26),
        (0.31, 0.351),
        (0.49, 0.392),
        (0.66, 0.512),
        (0.88, 0.402),
        (1.0, 0.357),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.348),
        (0.38, 0.525),
        (0.56, 0.564),
        (0.74, 0.684),
        (0.92, 0.536),
        (1.0, 0.493),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.051),
        (0.15, 0.072),
        (0.24, 0.162),
        (0.31, 0.113),
        (0.35, 0.249),
        (0.42, 0.289),
        (0.44, 0.417),
        (0.5, 0.463),
        (0.55, 0.563),
        (0.56, 0.791),
        (0.62, 0.985),
        (1.0, 1.13),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.735),
        (0.19, 0.658),
        (0.33, 0.715),
        (0.5, 0.862),
        (0.66, 0.989),
        (0.89, 0.861),
        (1.0, 0.752),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.029, 0.032, 0.021, 0.035][k]
  })
}

fn draw(s: &mut Shore) {
  s.tint(WHITE, [244., 219., 176.], 0.);
  s.tint(STRAW, [230., 162., 55.], 0.);
  for (x, y, w, h) in [
    (119., 166., 111., 78.),
    (229., 169., 94., 108.),
    (304., 143., 116., 79.),
    (63., 104., 157., 61.),
    (194., 88., 125., 66.),
    (332., 72., 91., 89.),
    (429., 63., 109., 69.),
    (22., 26., 148., 62.),
    (153., 11., 132., 72.),
  ] {
    let top = y + h;
    s.poly(
      &[
        (x, y),
        (x + w * 0.22, y - 13.),
        (x + w, y),
        (x + w, top),
        (x, top),
      ],
      WHITE,
    );
    s.poly(
      &[
        (x, y),
        (x + w * 0.22, y - 13.),
        (x + w * 0.22, top),
        (x, top),
      ],
      WOOD,
    );
    s.rect(x, top - 18., w, 18., RUST);
    for i in 0..4 {
      let a = x + w * (0.29 + 0.17 * i as f64);
      s.rect(a, top - 14., w * 0.09, 10., LIGHT);
      s.rect(a, top - 44., w * 0.09, 16., INK);
      s.rect(a - 2., top - 31., w * 0.09 + 4., 4., RED);
    }
    for j in 0..2 {
      let a = x - 12. + j as f64 * 13.;
      let b = x + w + 12. - j as f64 * 13.;
      let u = top + j as f64 * 14.;
      s.poly(
        &[
          (a, u + 7.),
          (a + 12., u),
          (b - 12., u),
          (b, u + 7.),
          (b - 31., u + 19.),
          (a + 31., u + 19.),
        ],
        RED,
      );
      s.rect(a + 7., u, b - a - 14., 4., INK);
      s.rect(a + 30., u + 16., b - a - 60., 4., STRAW);
    }
    s.rect(x + w / 2., top + 32., 4., 14., STRAW);
  }
  s.poly(
    &[(265., 21.), (330., 74.), (518., 63.), (532., 39.), (402., 12.), (357., 29.)],
    SLATE,
  );
  for i in 0..58 {
    let x = 302. + super::noise(i) * 234.;
    s.pine(
      x,
      4. + super::noise(i + 312) * 23. + 0.001 * (x - 393.).powi(2),
      27. + super::noise(i + 72) * 58.,
    );
  }
}
