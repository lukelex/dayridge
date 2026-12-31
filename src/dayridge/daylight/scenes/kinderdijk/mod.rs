use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:kinderdijk",
  base: [39., 42., 28.],
  shore: 0.69,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Cropland,
    focus: 0.32,
    sky_spans: true,
    moon_trail: (0.36, 0.72),
    pigment: [53., 99., 113.],
    landmark: Some(((228., 810., 339., 618.), draw)),
    layers: [
      (Forest, [58., 80., 88.], [132., 152., 120.]),
      (Forest, [28., 54., 61.], [92., 117., 81.]),
      (Grass, [68., 66., 37.], [201., 167., 71.]),
      (Grass, [60., 53., 26.], [175., 130., 51.]),
      (Grass, [39., 42., 28.], [129., 97., 42.]),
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
        (0.0, 0.604),
        (0.25, 0.631),
        (0.63, 0.653),
        (0.9, 0.615),
        (1.0, 0.619),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.629),
        (0.28, 0.659),
        (0.61, 0.665),
        (0.83, 0.646),
        (1.0, 0.631),
      ],
    ),
    profile(
      x,
      &[(0.0, 0.644), (0.3, 0.665), (0.64, 0.676), (1.0, 0.652)],
    ),
    profile(
      x,
      &[(0.0, 0.661), (0.32, 0.672), (0.62, 0.684), (1.0, 0.668)],
    ),
    profile(
      x,
      &[(0.0, 0.671), (0.47, 0.684), (0.66, 0.693), (1.0, 0.674)],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.022, 0.013, 0.006, 0.009, 0.012][k]
  })
}

fn draw(s: &mut Shore) {
  s.tint(WOOD, [94., 67., 50.], 0.);
  s.tint(STRAW, [195., 159., 102.], 0.);
  // The canal bank recedes to the right. Each mill has its own sail angle.
  for (x, r, angle) in [
    (761., 0.16, 0.22),
    (685., 0.25, 0.95),
    (559., 0.39, 0.42),
    (410., 0.58, 1.22),
    (171., 1., 0.31),
  ] {
    let p = |a: f64, b: f64| (x + a * r, b * r);
    s.poly(
      &[p(-59., 0.), p(-30., 173.), p(29., 173.), p(58., 0.)],
      WOOD,
    );
    s.poly(&[p(4., 0.), p(1., 173.), p(29., 173.), p(58., 0.)], SLATE);
    s.poly(
      &[
        p(-43., 166.),
        p(-31., 194.),
        p(-10., 207.),
        p(22., 201.),
        p(44., 166.),
      ],
      INK,
    );
    s.rect(x - 14. * r, 0., 23. * r, 37. * r, INK);
    for y in [56., 106., 147.] {
      s.rect(x - 14. * r, y * r, 13. * r, 17. * r, WHITE);
      s.rect(x - 12. * r, (y + 2.) * r, 9. * r, 13. * r, LIGHT);
    }
    for i in 0..4 {
      let (sin, cos) = (angle + i as f64 * std::f64::consts::FRAC_PI_2).sin_cos();
      let blade = |u: f64, v: f64| p(u * cos - v * sin, 175. + u * sin + v * cos);
      s.poly(
        &[
          blade(31., 0.),
          blade(154., 0.),
          blade(154., 20.),
          blade(31., 12.),
        ],
        STRAW,
      );
      s.poly(
        &[
          blade(-5., -4.),
          blade(160., -2.),
          blade(160., 2.),
          blade(-5., 4.),
        ],
        INK,
      );
      for j in 0..12 {
        let u = 33. + 10. * j as f64;
        let w = 12. + j as f64 * 0.7;
        s.poly(
          &[
            blade(u, 0.),
            blade(u + 2., 0.),
            blade(u + 2., w),
            blade(u, w),
          ],
          WOOD,
        );
      }
    }
    s.rect(x - 6. * r, 169. * r, 12. * r, 12. * r, RED);
  }
  s.cabin(282., 1., 0.78);
  for i in 0..420 {
    let x = super::noise(i) * 805.;
    let h = (8. + 32. * super::noise(i + 700)) * (1. - x / 880.);
    s.poly(
      &[(x, 0.), (x + 4., 0.), (x + 5., h)],
      if i % 3 == 0 { STRAW } else { PINE },
    );
  }
}
