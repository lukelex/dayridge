use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:petra",
  base: [119., 60., 49.],
  shore: 1.0,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Arid,
    focus: 0.51,
    landmark: Some(((526., 583., 480., 732.), draw)),
    layers: [
      (Sandstone, [152., 79., 72.], [231., 151., 114.]),
      (Sandstone, [140., 67., 57.], [227., 154., 108.]),
      (Sandstone, [115., 54., 55.], [202., 102., 72.]),
      (Sandstone, [73., 38., 48.], [149., 65., 52.]),
      (Gypsum, [119., 60., 49.], [220., 132., 89.]),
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
        (0.0, 0.06),
        (0.27, 0.12),
        (0.47, 0.261),
        (0.58, 0.207),
        (0.79, 0.137),
        (1.0, 0.085),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.099),
        (0.34, 0.182),
        (0.54, 0.318),
        (0.69, 0.216),
        (1.0, 0.127),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.068),
        (0.24, 0.15),
        (0.3, 0.271),
        (0.35, 0.707),
        (0.45, 0.781),
        (0.63, 0.774),
        (0.7, 0.643),
        (0.74, 0.232),
        (0.82, 0.092),
        (1.0, 0.087),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.042),
        (0.17, 0.119),
        (0.22, 0.382),
        (0.26, 0.412),
        (0.28, 0.768),
        (0.41, 0.848),
        (0.69, 0.825),
        (0.75, 0.756),
        (0.81, 0.252),
        (0.87, 0.166),
        (1.0, 0.111),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.965),
        (0.34, 0.835),
        (0.56, 0.798),
        (0.73, 0.824),
        (1.0, 0.938),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    let seam = super::texture((x + 12.) * 31., k as f64) - 0.5;
    heights[k] + (0.46 * grain + seam) * [0.038, 0.043, 0.067, 0.077, 0.007][k]
  })
}

// The Treasury, viewed through the mouth of the Siq.
fn draw(s: &mut Shore) {
  let light = |amount| super::mix([134., 57., 45.], [255., 177., 112.], amount);
  s.tint(STRAW, light(0.8 - 0.2 * s.side), 0.);
  s.tint(WOOD, light(0.39 + 0.25 * s.side), 0.);
  s.tint(RUST, light(0.12), 0.);
  s.tint(WHITE, light(1.), 0.);
  for i in 0..6 {
    let u = i as f64 * 8.;
    s.rect(
      32. + u,
      u * 0.6,
      519. - 2. * u,
      6.,
      if i % 2 == 0 { WOOD } else { STRAW },
    );
  }
  s.rect(88., 28., 408., 324., WOOD);
  s.rect(119., 35., 346., 155., RUST);
  s.rect(249., 30., 85., 128., INK);
  for (x, y, w, h, ink) in [(240., 29., 103., 134., WOOD), (235., 163., 113., 6., STRAW)] {
    s.rect(x, y, 5., h, ink);
    s.rect(x + w - 5., y, 5., h, ink);
    s.rect(x, y + h, w, 4., ink);
  }
  for x in [109., 174., 220., 363., 409., 474.] {
    column(s, x, 29., 158., 24.);
  }
  for (y, w, h, ink) in [
    (186., 444., 17., STRAW),
    (203., 458., 6., WHITE),
    (210., 432., 12., WOOD),
  ] {
    s.rect(291. - w / 2., y, w, h, ink);
  }
  s.poly(&[(67., 221.), (291., 279.), (515., 221.)], RUST);
  s.poly(&[(100., 221.), (291., 270.), (482., 221.)], STRAW);
  s.poly(&[(141., 227.), (291., 262.), (441., 227.)], WOOD);
  for j in 0..50 {
    s.rect(76. + j as f64 * 8.6, 191., 3., 7., WOOD);
  }
  s.line((67., 221.), (291., 279.), 7., WHITE);
  s.line((291., 279.), (515., 221.), 7., WHITE);
  s.rect(102., 281., 379., 85., RUST);
  for x in [113., 173., 233., 272., 310., 349., 409., 469.] {
    column(s, x, 280., 91., 17.);
  }
  for (x, sign) in [(85., 1.), (497., -1.)] {
    s.poly(
      &[(x, 372.), (x + sign * 107., 419.), (x + sign * 107., 372.)],
      STRAW,
    );
    s.line((x, 372.), (x + sign * 107., 419.), 7., WHITE);
  }
  s.rect(216., 370., 151., 13., STRAW);
  s.poly(&[(206., 383.), (291., 437.), (376., 383.)], WOOD);
  s.poly(&[(206., 383.), (291., 437.), (291., 383.)], STRAW);
  s.rect(286., 429., 11., 31., STRAW);
  s.poly(
    &[(274., 465.), (308., 465.), (295., 443.), (285., 443.)],
    WOOD,
  );
  for i in 0..50 {
    let x = 24. + super::noise(i) * 534.;
    s.rect(x, super::noise(i + 55) * 12., 3., 5., LIGHT);
  }
  for x in [210., 226., 351.] {
    s.rect(x, 4., 5., 17., INK);
    s.rect(x + 1., 21., 3., 4., INK);
  }
}

fn column(s: &mut Shore, x: f64, y: f64, h: f64, w: f64) {
  s.rect(x - w / 2., y, w, h, STRAW);
  s.rect(x + w * 0.22, y, w * 0.28, h, WOOD);
  s.rect(x - w * 0.4, y, w * 0.12, h, WHITE);
  for j in 0..5 {
    let u = x + (j as f64 - 2.) * w * 0.12;
    s.rect(u, y + 12., 0.85, h - 27., WOOD);
    s.rect(u, y + h - 15., 2., 6., RUST);
  }
  for b in [y, y + h - 9.] {
    s.rect(x - w * 0.69, b, w * 1.38, 9., STRAW);
    s.rect(x - w * 0.78, b + 6., w * 1.56, 3., WHITE);
  }
}
