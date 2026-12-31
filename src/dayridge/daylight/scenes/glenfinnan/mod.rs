use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:glenfinnan",
  base: [22., 42., 39.],
  shore: 1.0,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Heath,
    focus: 0.49,
    sky_spans: true,
    pigment: [48., 66., 61.],
    landmark: Some(((160., 1260., 290., 730.), draw)),
    layers: [
      (Crag, [63., 77., 97.], [169., 165., 148.]),
      (Grass, [44., 67., 61.], [154., 150., 83.]),
      (Forest, [25., 54., 52.], [107., 137., 69.]),
      (Grass, [45., 64., 36.], [162., 159., 62.]),
      (Forest, [22., 42., 39.], [85., 113., 53.]),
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
        (0.0, 0.287),
        (0.17, 0.354),
        (0.32, 0.371),
        (0.45, 0.273),
        (0.56, 0.255),
        (0.6, 0.289),
        (0.75, 0.224),
        (0.89, 0.277),
        (1.0, 0.238),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.337),
        (0.23, 0.477),
        (0.37, 0.503),
        (0.59, 0.401),
        (0.73, 0.389),
        (1.0, 0.288),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.431),
        (0.21, 0.562),
        (0.48, 0.648),
        (0.7, 0.572),
        (0.88, 0.429),
        (1.0, 0.403),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.526),
        (0.22, 0.699),
        (0.45, 0.794),
        (0.59, 0.734),
        (0.79, 0.568),
        (1.0, 0.493),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.621),
        (0.24, 0.748),
        (0.4, 0.84),
        (0.68, 0.771),
        (0.87, 0.613),
        (1.0, 0.563),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.025, 0.028, 0.042, 0.024, 0.045][k]
  })
}

// In local coordinates the track rises toward the distant right bank.
fn deck(x: f64) -> f64 {
  130. + 0.00013 * (x - 440.).powi(2)
}

fn draw(s: &mut Shore) {
  s.tint(WOOD, [103., 91., 78.], 0.);
  s.tint(STRAW, [170., 151., 121.], 0.);
  s.tint(SLATE, [59., 57., 54.], 0.);
  s.tint(PINE, [180., 178., 164.], 0.);
  let mut start = 0.;
  for span in [
    141., 140., 137., 131., 124., 115., 106., 96., 85., 72., 60., 49.,
  ] {
    let radius = span * 0.415;
    let middle = start + span / 2.;
    // Vertical strips keep the arch openings transparent to the hillside.
    for i in 0..span as usize {
      let x = start + i as f64;
      let top = deck(x);
      let bank = 730. - 900. * ridges((160. + x) / 1600.)[3];
      let dx = x - middle;
      let arch = |r: f64| {
        if dx.abs() < r {
          top - 24. - radius + (r * r - dx * dx).sqrt()
        } else {
          bank
        }
      };
      let bottom = arch(radius).max(bank);
      if bottom >= top {
        continue;
      }
      s.rect(x, bottom, 1., top - bottom, SLATE);
      let face = arch(radius + 6.).max(bank);
      s.rect(
        x,
        face,
        1.,
        top - face,
        if dx > radius { WOOD } else { STRAW },
      );
      s.rect(x, top - 7., 1., 7., WOOD);
      s.rect(x, top - 2., 1., 2., INK);
    }
    start += span;
  }
  for i in 0..5 {
    let x = 578. + i as f64 * 84.;
    let y = deck(x);
    let rise = deck(x + 80.) - y;
    s.poly(
      &[
        (x, y),
        (x, y + 25.),
        (x + 80., y + rise + 25.),
        (x + 80., y + rise),
      ],
      RUST,
    );
    s.poly(
      &[
        (x, y + 21.),
        (x, y + 27.),
        (x + 80., y + rise + 27.),
        (x + 80., y + rise + 21.),
      ],
      INK,
    );
    for j in 0..7 {
      let u = x + 5. + 10. * j as f64;
      s.rect(u, deck(u) + 10., 6., 8., LIGHT);
    }
  }
  let y = deck(490.);
  s.rect(487., y, 85., 23., INK);
  s.rect(548., y + 19., 23., 16., INK);
  s.rect(552., y + 22., 9., 10., LIGHT);
  s.rect(494., y + 20., 9., 14., INK);
  s.rect(491., y + 32., 15., 5., INK);
  s.rect(481., y + 4., 14., 5., RED);
  for i in 0..56 {
    let t = i as f64 / 56.;
    let r = 4. + t * (9. + super::noise(i) * 15.) * super::smooth((1. - t) * 4.);
    let x = 498. + t * 246.;
    let h = y + 38. + 70. * t.sqrt() + super::noise(i + 57) * r;
    for j in -12..12 {
      let w = r * (1. - (j as f64 / 12.).powi(2)).sqrt();
      let ink = if j < -6 || i % 9 == 0 { PINE } else { WHITE };
      s.rect(x - w, h + r * j as f64 / 12., 2. * w, r / 12. + 1., ink);
    }
  }
}

#[test]
fn railway_crosses_above_the_valley_floor() {
  for x in 300..800 {
    let u = (160. + x as f64) / 1600.;
    assert!(730. - deck(x as f64) < ridges(u)[3] * 900.);
  }
}
