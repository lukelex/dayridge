use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:venice",
  base: [55., 49., 58.],
  shore: 0.72,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    focus: 0.62,
    sky_spans: true,
    moon_trail: (0.52, 1.05),
    pigment: [30., 116., 135.],
    landmark: Some(((605., 778., 352., 648.), draw)),
    layers: [
      (Crag, [78., 94., 128.], [184., 168., 173.]),
      (Forest, [66., 86., 100.], [142., 153., 136.]),
      (Forest, [43., 67., 76.], [83., 104., 78.]),
      (Grass, [107., 67., 54.], [199., 155., 110.]),
      (Crag, [55., 49., 58.], [151., 111., 91.]),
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
        (0.0, 0.634),
        (0.2, 0.652),
        (0.33, 0.622),
        (0.49, 0.667),
        (0.83, 0.625),
        (1.0, 0.631),
      ],
    ),
    profile(
      x,
      &[(0.0, 0.684), (0.26, 0.688), (0.72, 0.665), (1.0, 0.681)],
    ),
    profile(
      x,
      &[(0.0, 0.704), (0.32, 0.714), (0.73, 0.681), (1.0, 0.691)],
    ),
    profile(
      x,
      &[(0.0, 0.718), (0.4, 0.724), (0.66, 0.696), (1.0, 0.719)],
    ),
    profile(
      x,
      &[(0.0, 0.719), (0.32, 0.727), (0.6, 0.707), (1.0, 0.719)],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.011, 0.012, 0.013, 0.004, 0.003][k]
  })
}

// San Giorgio Maggiore seen from the Riva degli Schiavoni.
fn draw(s: &mut Shore) {
  s.tint(PINE, [67., 120., 116.], 0.);
  s.tint(WOOD, [169., 102., 70.], 0.);
  s.tint(STRAW, [216., 165., 119.], 0.);
  s.rect(21., 0., 733., 9., INK);
  for (x, w, h) in [
    (44., 120., 48.),
    (164., 174., 71.),
    (338., 105., 54.),
    (577., 94., 68.),
    (671., 67., 43.),
  ] {
    s.rect(x, 9., w, h, STRAW);
    s.poly(
      &[
        (x - 4., h + 9.),
        (x + 14., h + 24.),
        (x + w - 9., h + 24.),
        (x + w + 4., h + 9.),
      ],
      RUST,
    );
    for j in 0..(w / 16.) as usize {
      for k in 0..(h / 22.) as usize {
        s.rect(
          x + 6. + j as f64 * 16.,
          14. + k as f64 * 22.,
          7.,
          14.,
          if (k + j) % 5 == 0 { LIGHT } else { SLATE },
        );
      }
    }
  }
  // Brick campanile, open belfry and copper spire.
  s.rect(233., 83., 43., 135., WOOD);
  s.rect(263., 83., 13., 135., RUST);
  s.rect(229., 216., 51., 42., WHITE);
  for j in 0..4 {
    s.rect(233. + 12. * j as f64, 222., 7., 29., SLATE);
  }
  s.rect(226., 254., 57., 6., SLATE);
  s.poly(&[(230., 260.), (254., 334.), (279., 260.)], PINE);
  s.rect(253., 329., 3., 17., STRAW);
  for (x, y, r) in [(376., 83., 36.), (479., 138., 65.), (603., 92., 32.)] {
    s.rect(x - r, y - 47., 2. * r, 47., WOOD);
    for i in 0..48 {
      let u = i as f64 / 48.;
      let w = r * (1. - u * u).sqrt();
      s.rect(x - w, y + u * r, 2. * w, r / 48. + 0.6, SLATE);
      s.rect(x - w, y + u * r, w * 0.63, r / 48. + 0.6, PINE);
    }
    s.rect(x - 6., y + r - 2., 12., 17., WHITE);
    s.rect(x - 2., y + r + 15., 4., 13., INK);
  }
  s.rect(407., 9., 173., 75., WHITE);
  s.rect(445., 70., 99., 55., WHITE);
  for (x, y, w) in [(394., 77., 199.), (434., 122., 120.)] {
    s.poly(&[(x, y), (x + w / 2., y + 35.), (x + w, y)], WOOD);
    s.poly(
      &[(x + 8., y), (x + w / 2., y + 29.), (x + w - 8., y)],
      WHITE,
    );
  }
  for x in [416., 451., 471., 511., 531., 562.] {
    let h = if x > 440. && x < 550. { 110. } else { 65. };
    s.rect(x, 9., 6., h, STRAW);
    s.rect(x - 3., h + 7., 13., 5., WOOD);
  }
  s.rect(482., 9., 23., 43., INK);
  s.rect(487., 87., 13., 15., SLATE);
  for x in [17., 72., 91., 117., 615., 632., 699., 758.] {
    s.rect(x, 0., 4., 31., INK);
  }
}
