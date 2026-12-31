use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:chongqing",
  base: [24., 31., 51.],
  shore: 0.73,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    focus: 0.41,
    sky_spans: true,
    moon_trail: (0.5, 1.13),
    pigment: [38., 55., 83.],
    landmark: Some(((144., 1296., 387., 657.), draw)),
    layers: [
      (Crag, [64., 70., 103.], [147., 148., 173.]),
      (Forest, [53., 65., 87.], [103., 119., 132.]),
      (Forest, [38., 51., 71.], [74., 102., 100.]),
      (Crag, [41., 52., 73.], [109., 115., 124.]),
      (Crag, [24., 31., 51.], [88., 83., 105.]),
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
        (0.0, 0.375),
        (0.12, 0.436),
        (0.32, 0.382),
        (0.57, 0.557),
        (0.73, 0.494),
        (0.89, 0.436),
        (1.0, 0.479),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.433),
        (0.18, 0.511),
        (0.29, 0.487),
        (0.59, 0.626),
        (0.85, 0.504),
        (1.0, 0.518),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.508),
        (0.2, 0.559),
        (0.4, 0.546),
        (0.57, 0.684),
        (0.76, 0.622),
        (1.0, 0.544),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.566),
        (0.31, 0.623),
        (0.58, 0.713),
        (0.8, 0.672),
        (1.0, 0.596),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.625),
        (0.33, 0.678),
        (0.51, 0.723),
        (0.76, 0.717),
        (0.88, 0.613),
        (1.0, 0.574),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.029, 0.032, 0.021, 0.035][k]
  })
}

// Looking along the Jialing River, with Hongyadong below the modern skyline.
fn draw(s: &mut Shore) {
  s.tint(SLATE, [56., 65., 87.], 0.);
  s.tint(WHITE, [161., 202., 238.], 0.52);
  s.tint(STRAW, [226., 137., 61.], 0.87);
  s.tint(RED, [196., 52., 32.], 0.53);
  for i in 0..25 {
    let x = 13. + i as f64 * 35.;
    let w = 29. + super::noise(i + 43) * 40.;
    let h = 85. + (1. - x / 1040.) * (105. + super::noise(i) * 172.);
    s.rect(x, 9., w, h, SLATE);
    s.rect(x, 9., w * 0.33, h, INK);
    s.rect(x + 6., h, w - 11., 18., SLATE);
    if i % 4 == 2 {
      s.rect(x + 5., h + 16., w - 9., 3., WHITE);
    }
    for j in 0..(h / 9.) as u32 {
      for k in 0..(w / 8.) as u32 {
        let n = super::noise(i * 1093 + j * 17 + k);
        if n > 0.57 {
          s.rect(
            x + 3. + 8. * k as f64,
            10. + 9. * j as f64,
            4.,
            4.,
            if n > 0.86 { LIGHT } else { WHITE },
          );
        }
      }
    }
  }
  // A stepped series of stilt houses with upturned eaves.
  s.poly(
    &[(0., 0.), (0., 128.), (367., 178.), (744., 31.), (821., 0.)],
    INK,
  );
  for (x, y, w, n) in [
    (59., 110., 142., 3),
    (236., 90., 137., 4),
    (414., 93., 119., 3),
    (534., 64., 128., 2),
    (15., 24., 177., 3),
    (194., 29., 114., 2),
    (315., 36., 155., 3),
    (475., 16., 121., 2),
    (608., 15., 98., 2),
    (716., 11., 71., 1),
  ] {
    for j in 0..n {
      let b = y + 33. * j as f64;
      s.rect(x, b, w, 26., RUST);
      s.rect(x, b, w, 3., STRAW);
      for k in 0..(w / 12.) as usize {
        let u = x + 12. * k as f64;
        s.rect(u, b, 3., 24., INK);
        s.rect(u + 4., b + 7., 6., 11., LIGHT);
      }
      let roof = [
        (x - 11., b + 30.),
        (x + 9., b + 23.),
        (x + w - 9., b + 23.),
        (x + w + 11., b + 30.),
      ];
      s.poly(
        &[
          roof[0],
          roof[1],
          roof[2],
          roof[3],
          (x + w - 22., b + 36.),
          (x + 22., b + 36.),
        ],
        INK,
      );
      for p in roof.windows(2) {
        s.line(p[0], p[1], 2.6, STRAW);
      }
    }
  }
  for i in 0..84 {
    s.rect(
      7. + i as f64 * 9.,
      3.,
      4.,
      11.,
      if i % 3 == 0 { RED } else { STRAW },
    );
  }
  // Qiansimen Bridge's diamond pylon and radiating stays.
  for i in 0..12 {
    let u = 14. * i as f64;
    s.line((924., 250. - u * 0.34), (870. - u, 99.), 1.7, RED);
    s.line((935., 250. - u * 0.34), (1035. + u * 1.5, 99.), 1.7, RED);
  }
  for x in [882., 978.] {
    s.line((930., 8.), (x, 99.), 15., RUST);
    s.line((x, 99.), (930., 282.), 13., RED);
  }
  s.rect(912., 0., 36., 17., INK);
  s.rect(659., 84., 637., 15., RUST);
  s.rect(659., 97., 637., 3., STRAW);
  for i in 0..31 {
    s.rect(664. + i as f64 * 20., 101., 6., 3., WHITE);
  }
}
