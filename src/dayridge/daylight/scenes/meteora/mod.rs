use super::relief::Material::*;
use super::shore::*;

#[test]
fn monastery_foundation_overlaps_the_pillar() {
  for col in 924..1085 {
    let top = ridges(col as f64 / 1600.)[3];
    assert!((300. ..337.).contains(&(top * 900.)));
  }
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:meteora",
  base: [18., 43., 52.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Heath,
    focus: 0.64,
    haze_by_layer: [0.54, 0.35, 0.23, 0.06, 0.02],
    landmark: Some(((864.0, 290.0, 180.0, 337.0), draw)),
    layers: [
      (Crag, [93., 97., 119.], [186., 173., 194.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Crag, [72., 68., 82.], [190., 159., 128.]),
      (Crag, [58., 53., 64.], [171., 134., 104.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.41),
        (0.21, 0.34),
        (0.42, 0.49),
        (0.68, 0.43),
        (0.78, 0.36),
        (1.0, 0.46),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.61),
        (0.26, 0.56),
        (0.52, 0.68),
        (0.78, 0.57),
        (1.0, 0.56),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.65),
        (0.13, 0.58),
        (0.16, 0.38),
        (0.19, 0.34),
        (0.23, 0.33),
        (0.26, 0.39),
        (0.27, 0.62),
        (0.34, 0.66),
        (0.36, 0.48),
        (0.4, 0.46),
        (0.42, 0.54),
        (0.44, 0.76),
        (1.0, 0.65),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.84),
        (0.5, 0.78),
        (0.51, 0.68),
        (0.518, 0.55),
        (0.527, 0.53),
        (0.529, 0.437),
        (0.54, 0.39),
        (0.55, 0.35),
        (0.61, 0.35),
        (0.68, 0.35),
        (0.71, 0.35),
        (0.72, 0.39),
        (0.725, 0.49),
        (0.736, 0.51),
        (0.738, 0.61),
        (0.75, 0.65),
        (0.78, 0.73),
        (0.87, 0.61),
        (0.9, 0.31),
        (0.95, 0.29),
        (1.0, 0.33),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.59),
        (0.16, 0.64),
        (0.27, 0.72),
        (0.38, 0.74),
        (0.45, 0.81),
        (0.62, 0.88),
        (0.83, 0.71),
        (1.0, 0.62),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.18)
}

// Varlaam monastery above the road from Kastraki.
fn draw(s: &mut Shore) {
  s.tint(WHITE, [241., 210., 162.], 0.);
  s.tint(RED, [174., 70., 36.], 0.);
  s.poly(
    &[
      (20., 0.),
      (60., 35.),
      (221., 39.),
      (269., 5.),
      (202., 10.),
      (154., 0.),
    ],
    WOOD,
  );
  for (x, y, w, h) in [
    (32., 17., 86., 45.),
    (98., 27., 126., 54.),
    (195., 15., 53., 39.),
  ] {
    s.rect(x, y, w, h, STRAW);
    s.rect(x, y + h * 0.54, w, h * 0.46, WHITE);
    s.rect(x, y, 14., h, WOOD);
    for j in 0..(w / 9.) as usize {
      let u = x + j as f64 * 9.;
      s.rect(u, y + h * 0.49, 8., 2., WOOD);
      s.rect(u, y + 4., 3., h * 0.39, WOOD);
    }
    s.poly(
      &[
        (x - 7., y + h),
        (x + 10., y + h + 15.),
        (x + w - 9., y + h + 15.),
        (x + w + 7., y + h),
      ],
      RED,
    );
    s.rect(x - 5., y + h - 3., w + 10., 3., RUST);
    for j in 0..(w / 13.) as usize {
      s.rect(x + 6. + j as f64 * 13., y + h - 16., 6., 10., LIGHT);
    }
  }
  for (x, y, r) in [(67., 77., 0.66), (162., 96., 1.), (203., 96., 0.58)] {
    let p = |u: f64, v: f64| (x + u * r, y + v * r);
    s.rect(x - 15. * r, y - 4., 30. * r, 31. * r, WHITE);
    for u in [-10., 0., 10.] {
      s.rect(x + (u - 2.) * r, y + 4. * r, 4. * r, 16. * r, INK);
    }
    s.poly(
      &[
        p(-21., 24.),
        p(-14., 37.),
        p(0., 43.),
        p(14., 37.),
        p(21., 24.),
      ],
      RUST,
    );
    s.rect(x - r, y + 42. * r, 2. * r, 14. * r, INK);
    s.rect(x - 5. * r, y + 50. * r, 10. * r, 2. * r, INK);
  }
  for (x, h) in [(24., 77.), (39., 60.), (248., 88.), (265., 102.)] {
    s.poly(
      &[
        (x - 8., 11.),
        (x - 6., h * 0.65),
        (x, h),
        (x + 8., 24.),
        (x + 4., 7.),
      ],
      PINE,
    );
  }
}
