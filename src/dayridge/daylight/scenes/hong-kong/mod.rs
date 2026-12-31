use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:hong-kong",
  base: [23., 34., 57.],
  shore: 0.73,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    focus: 0.58,
    sky_spans: true,
    moon_trail: (0.57, 1.16),
    pigment: [34., 72., 106.],
    landmark: Some(((176., 1245., 347., 657.), draw)),
    layers: [
      (Crag, [61., 80., 126.], [154., 163., 193.]),
      (Forest, [41., 62., 92.], [83., 128., 128.]),
      (Forest, [27., 48., 75.], [65., 97., 95.]),
      (Crag, [40., 48., 70.], [106., 116., 144.]),
      (Crag, [23., 34., 57.], [86., 92., 120.]),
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
        (0.0, 0.428),
        (0.19, 0.502),
        (0.28, 0.464),
        (0.42, 0.536),
        (0.64, 0.421),
        (0.71, 0.394),
        (0.79, 0.442),
        (0.88, 0.367),
        (1.0, 0.409),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.531),
        (0.2, 0.585),
        (0.49, 0.578),
        (0.61, 0.508),
        (0.72, 0.498),
        (0.84, 0.417),
        (1.0, 0.516),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.609),
        (0.13, 0.656),
        (0.46, 0.604),
        (0.64, 0.587),
        (0.86, 0.519),
        (1.0, 0.599),
      ],
    ),
    profile(
      x,
      &[(0.0, 0.645), (0.29, 0.706), (0.64, 0.643), (1.0, 0.657)],
    ),
    profile(
      x,
      &[(0.0, 0.687), (0.18, 0.721), (0.8, 0.706), (1.0, 0.674)],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.025, 0.024, 0.019, 0.013, 0.006][k]
  })
}

// Central and Admiralty from the Kowloon waterfront.
fn draw(s: &mut Shore) {
  s.tint(SLATE, [64., 90., 120.], 0.);
  s.tint(PINE, [37., 63., 83.], 0.);
  s.tint(WOOD, [114., 136., 160.], 0.);
  s.tint(WHITE, [177., 217., 232.], 0.44);
  for layer in 0..3 {
    let mut x = 0.;
    for i in 0..80 {
      let seed = layer * 1000 + i;
      let w = 13. + super::noise(seed) * 36.;
      let h = (62. + super::noise(seed + 110) * 129.) * [1., 0.63, 0.32][layer as usize];
      let face = [WOOD, SLATE, PINE][layer as usize];
      tower(s, x, w, h, face, seed);
      x += w + super::noise(seed + 211) * 8.;
      if x > 1240. {
        break;
      }
    }
    if layer == 0 {
      // The Bank of China Tower's stepped triangular trusses.
      let x = 488.;
      tower(s, x, 70., 216., PINE, 739);
      s.poly(&[(x, 216.), (x + 70., 216.), (x + 70., 266.)], SLATE);
      for j in 0..3 {
        let y = 10. + j as f64 * 69.;
        s.poly(
          &[(x, y), (x + 70., y + 69.), (x + 70., y + 65.), (x, y - 4.)],
          WHITE,
        );
        s.poly(
          &[(x, y + 69.), (x + 70., y), (x + 70., y - 4.), (x, y + 65.)],
          WHITE,
        );
      }
      s.rect(x + 67., 263., 2., 31., WHITE);
      // Two International Finance Centre, with a ribbed, tapering crown.
      tower(s, 810., 79., 278., SLATE, 846);
      for j in 0..11 {
        let u = j as f64 - 5.;
        let h = 331. - 1.8 * u * u;
        s.rect(811. + j as f64 * 7., 274., 7., h - 274., SLATE);
        s.rect(811. + j as f64 * 7., 108., 2., h - 108., WHITE);
      }
    }
  }
  s.rect(0., 0., 1245., 6., INK);
  for j in 0..100 {
    s.rect(j as f64 * 12., 4., 5., 3., LIGHT);
  }
}

fn tower(s: &mut Shore, x: f64, w: f64, h: f64, face: u8, seed: u32) {
  s.rect(x, 0., w, h, face);
  s.rect(x + w * 0.72, 0., w * 0.28, h, INK);
  s.rect(x + w * 0.2, h, w * 0.43, 6., face);
  for i in 0..(w / 6.) as u32 {
    for j in 1..(h / 7.) as u32 {
      let v = super::noise(seed * 511 + i * 73 + j);
      if v > 0.46 {
        let ink = if v > 0.88 {
          LIGHT
        } else if v > 0.78 {
          WHITE
        } else {
          INK
        };
        s.rect(x + 2. + i as f64 * 6., j as f64 * 7., 3., 3., ink);
      }
    }
  }
}
