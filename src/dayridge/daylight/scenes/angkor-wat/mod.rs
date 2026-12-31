use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:angkor-wat",
  base: [43., 57., 34.],
  shore: 0.64,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    focus: 0.5,
    sky_spans: true,
    moon_trail: (0.31, 0.87),
    pigment: [86., 104., 66.],
    landmark: Some(((289., 1022., 284., 576.), draw)),
    layers: [
      (Forest, [72., 87., 107.], [136., 153., 131.]),
      (Forest, [50., 73., 80.], [107., 134., 83.]),
      (Forest, [34., 59., 55.], [72., 96., 44.]),
      (Grass, [72., 70., 38.], [173., 163., 79.]),
      (Grass, [43., 57., 34.], [100., 127., 55.]),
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
        (0.0, 0.511),
        (0.27, 0.565),
        (0.47, 0.597),
        (0.7, 0.563),
        (1.0, 0.503),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.526),
        (0.25, 0.576),
        (0.55, 0.613),
        (0.79, 0.579),
        (1.0, 0.524),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.558),
        (0.23, 0.602),
        (0.48, 0.625),
        (0.77, 0.588),
        (1.0, 0.565),
      ],
    ),
    profile(
      x,
      &[(0.0, 0.615), (0.37, 0.624), (0.67, 0.627), (1.0, 0.609)],
    ),
    profile(
      x,
      &[(0.0, 0.629), (0.42, 0.637), (0.65, 0.637), (1.0, 0.627)],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.03, 0.04, 0.033, 0.009, 0.005][k]
  })
}

fn draw(s: &mut Shore) {
  s.tint(WOOD, [113., 83., 61.], 0.);
  s.tint(STRAW, [181., 142., 91.], 0.);
  // The rear towers appear between the three front lotus buds.
  for (x, h) in [
    (425., 171.),
    (597., 171.),
    (329., 192.),
    (693., 192.),
    (511., 275.),
  ] {
    let scale = h / 275.;
    for j in 0..17 {
      let t = j as f64 / 17.;
      let y = 47. + (h - 47.) * t;
      let w = scale * (62. * (1. - t * t).sqrt() - 13. * t);
      let step = (h - 47.) / 17.;
      s.rect(x - w, y, w * 2., step + 1., WOOD);
      s.rect(x, y, w, step + 1., SLATE);
      s.rect(x - w - 3., y, 2. * w + 6., 3., INK);
      for k in -2..=2 {
        let u = x + k as f64 * w * 0.46;
        s.poly(
          &[(u - 5., y), (u, y + step * 1.6), (u + 4., y)],
          if k < 0 { STRAW } else { INK },
        );
      }
    }
    s.poly(&[(x - 11., h - 16.), (x, h + 6.), (x + 11., h - 16.)], INK);
  }
  for (x, y, w) in [(255., 52., 512.), (130., 28., 760.), (13., 5., 996.)] {
    s.rect(x, y, w, 32., WOOD);
    s.rect(x, y + 32., w, 6., INK);
    for i in 0..(w / 15.) as usize {
      s.rect(x + 15. * i as f64, y, 9., 28., INK);
      s.rect(x + 10. + 15. * i as f64, y, 2., 29., STRAW);
    }
  }
  for x in [174., 334., 511., 688., 848.] {
    s.rect(x - 32., 0., 64., 57., WOOD);
    for i in 0..3 {
      let h = 57. + i as f64 * 13.;
      s.poly(&[(x - 41., h), (x, h + 44.), (x + 41., h)], INK);
      s.poly(&[(x - 33., h), (x, h + 36.), (x + 33., h)], WOOD);
    }
    s.rect(x - 13., 0., 26., 49., INK);
  }
  for (x, h) in [(68., 164.), (116., 119.), (915., 153.), (962., 125.)] {
    s.line((x - 9., 0.), (x, h), 6., INK);
    for i in 0..17 {
      let (a, b) = (i as f64 * 2.4).sin_cos();
      s.poly(
        &[
          (x, h),
          (x + 35. * a, h + 30. * b),
          (x + 26. * a - 8. * b, h + 23. * b + 9. * a),
        ],
        PINE,
      );
    }
  }
  s.rect(0., 0., 1022., 6., INK);
}
