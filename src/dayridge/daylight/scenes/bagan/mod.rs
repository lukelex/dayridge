use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:bagan",
  base: [35., 39., 44.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Tropical,
    focus: 0.39,
    haze_by_layer: [0.56, 0.45, 0.31, 0.16, 0.04],
    sky_spans: true,
    landmark: Some(((192., 926., 322., 673.), draw)),
    layers: [
      (Grass, [104., 80., 106.], [192., 146., 112.]),
      (Forest, [102., 73., 86.], [167., 121., 84.]),
      (Forest, [81., 62., 64.], [136., 118., 68.]),
      (Forest, [57., 52., 50.], [119., 112., 52.]),
      (Forest, [35., 39., 44.], [84., 82., 43.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Plain);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.49),
        (0.18, 0.44),
        (0.28, 0.47),
        (0.38, 0.45),
        (0.65, 0.51),
        (0.84, 0.42),
        (1.0, 0.39),
      ],
    ),
    super::terrain::profile(x, &[(0.0, 0.57), (0.25, 0.54), (0.73, 0.56), (1.0, 0.5)]),
    super::terrain::profile(x, &[(0.0, 0.59), (0.28, 0.62), (0.69, 0.58), (1.0, 0.61)]),
    super::terrain::profile(x, &[(0.0, 0.69), (0.38, 0.66), (0.68, 0.7), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.73), (0.25, 0.78), (0.61, 0.74), (1.0, 0.71)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.19)
}

// Old Bagan from the viewing mound. Each receding belt has its own brick tone.
fn draw(s: &mut Shore) {
  s.tint(RED, [152., 72., 41.], 0.);
  s.tint(RUST, [91., 47., 38.], 0.);
  s.tint(SLATE, [146., 105., 87.], 0.);
  s.tint(WHITE, [244., 192., 84.], 0.);
  for i in 0..25 {
    let x = 39. + i as f64 * 34. + super::noise(i) * 29.;
    let r = 0.055 + 0.19 * super::noise(i + 62).powi(3);
    stupa(s, x, 130. + super::noise(i + 91) * 18., r, SLATE, WOOD);
  }
  for (x, y, r) in [
    (147., 83., 0.46),
    (791., 81., 0.59),
    (875., 79., 0.29),
    (596., 91., 0.72),
    (660., 87., 0.22),
  ] {
    stupa(s, x, y, r, WOOD, RUST);
  }
  for (x, r) in [(314., 0.43), (413., 0.4), (538., 0.37), (231., 0.29)] {
    stupa(s, x, 26., r, RED, RUST);
  }
  stupa(s, 446., 9., 0.98, RED, RUST);
  stupa(s, 718., 0., 0.64, RUST, INK);
}

fn stupa(s: &mut Shore, x: f64, y: f64, r: f64, face: u8, shade: u8) {
  let p = |a: f64, b: f64| (x + r * a, y + r * b);
  for (w, h, b) in [
    (101., 32., 0.),
    (83., 54., 32.),
    (63., 16., 86.),
    (52., 14., 102.),
  ] {
    s.rect(x - w * r, y + b * r, 2. * w * r, h * r, shade);
    s.rect(x - w * r, y + b * r, 1.19 * w * r, h * r, face);
    s.rect(
      x - (w + 5.) * r,
      y + (b + h - 5.) * r,
      (2. * w + 10.) * r,
      5. * r,
      shade,
    );
  }
  for side in [-1., 1.] {
    let a = side * 72.;
    s.poly(&[p(a - 13., 84.), p(a, 151.), p(a + 13., 84.)], shade);
    s.poly(
      &[
        p(0., 114.),
        p(side * 50., 114.),
        p(side * 32., 149.),
        p(side * 15., 175.),
        p(side * 8., 207.),
        p(0., 229.),
      ],
      if side < 0. { face } else { shade },
    );
  }
  for i in 0..7 {
    let w = (18. - i as f64 * 2.) * r;
    s.rect(x - w, y + (198. + i as f64 * 8.) * r, w * 2., 5. * r, STRAW);
  }
  s.poly(&[p(-6., 249.), p(0., 313.), p(6., 249.)], WHITE);
  s.poly(
    &[
      p(-26., 1.),
      p(-26., 64.),
      p(0., 98.),
      p(26., 64.),
      p(26., 1.),
    ],
    face,
  );
  s.poly(
    &[
      p(-11., 0.),
      p(-11., 39.),
      p(0., 57.),
      p(11., 39.),
      p(11., 0.),
    ],
    INK,
  );
}
