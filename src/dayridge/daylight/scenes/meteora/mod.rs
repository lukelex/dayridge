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
    landmark: Some(((0., 1600., 610., 800.), draw)),
    relief_samples: 455.,
    layers: [
      (Grass, [72., 98., 135.], [110., 149., 172.]),
      (Forest, [31., 82., 84.], [101., 154., 97.]),
      (Pillar, [66., 72., 94.], [185., 164., 144.]),
      (Pillar, [46., 48., 64.], [203., 165., 125.]),
      (Thicket, [14., 54., 53.], [90., 153., 59.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

// Broad shoulders of woodland descend toward the gap under the monastery.
pub(super) fn hillside(x: f64, y: f64, side: f64, mass: f64, leaf: f64) -> f64 {
  let slope = (x - 0.59).abs();
  let height = y + 0.45 * slope - 0.012 * leaf - 0.07 * mass;
  let sun = side * (x - 0.59);
  let light = if height < 0.81 {
    0.73
  } else if height < 0.9 + 0.06 * sun {
    0.49
  } else if height < 1.03 - 0.04 * sun {
    0.29
  } else {
    0.09
  };
  light + 0.16 * super::cel::bands(mass + 0.28 * leaf - 0.24) + 0.07 * sun
}

// The conglomerate walls have broad rounded ribs and long dark runnels.
// Narrow the ribs toward the crown, with occasional crosswise breaks.
pub(super) fn fluting(x: f64, y: f64, depth: f64, side: f64, fold: f64, chip: f64, grit: f64) -> f64 {
  let center = if x < 0.3 { 0.208 } else if x < 0.5 { 0.389 } else if x < 0.8 { 0.628 } else { 0.95 };
  let dx = (x - center) / (0.82 + 0.49 * y);
  let rib = (dx * 31. + 1.13 * fold + 0.07 * chip + 12.).fract();
  let round = 1. - (2. * rib - 1.).abs();
  let light = 0.25 + 0.52 * fold + 0.26 * round + 0.21 * chip
    - 3.2 * dx.abs() - 0.61 * depth + side * (dx * 6. + 0.23 * (rib - 0.5));
  let seam = super::smooth((0.25 - round - 0.34 * chip) * 12.);
  let shade = super::cel::bands(light - 0.32 * seam);
  0.7 * shade + 0.20 * light.clamp(0., 1.) + 0.06 * round + 0.04 * grit
}

#[test]
fn opposite_sides_of_the_pillar_trade_light() {
  let face = |x, light| fluting(x, 0.55, 0.2, light, 0.5, 0.5, 0.5);
  assert!(face(0.56, -1.) > face(0.56, 1.));
  assert!(face(0.69, 1.) > face(0.69, -1.));
}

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
        (0.139, 0.435),
        (0.153, 0.414),
        (0.16, 0.38),
        (0.19, 0.34),
        (0.211, 0.321),
        (0.235, 0.333),
        (0.246, 0.369),
        (0.26, 0.39),
        (0.27, 0.62),
        (0.293, 0.64),
        (0.301, 0.495),
        (0.306, 0.475),
        (0.321, 0.469),
        (0.327, 0.49),
        (0.34, 0.62),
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
        (0.583, 0.36),
        (0.61, 0.35),
        (0.68, 0.35),
        (0.71, 0.35),
        (0.72, 0.39),
        (0.725, 0.49),
        (0.736, 0.51),
        (0.738, 0.61),
        (0.75, 0.65),
        (0.78, 0.73),
        (0.817, 0.67),
        (0.831, 0.486),
        (0.834, 0.455),
        (0.849, 0.447),
        (0.859, 0.49),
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
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.18
    + (super::texture(129. * x, k as f64) - 0.5) * if k == 4 { 0.034 } else { 0.008 })
}

// Varlaam monastery above the road from Kastraki.
fn draw(s: &mut Shore) {
  s.tint(PINE, [21., 77., 55.], 0.);
  s.tint(LEAF, [72., 142., 54.], 0.);
  let count = (s.margin / 19.5).ceil() as i32;
  for i in -count..84 + count {
    let x = i as f64 * 19.5;
    let i = i.unsigned_abs();
    let y = 800. - 900. * ridges(x / 1600.)[4];
    s.grove(x, y.max(10.), 13. + super::noise(i + 93) * 26., [PINE, LEAF, LIME]);
    if i % 5 < 3 && y > 79. {
      s.grove(x, y - 32. - super::noise(i) * 22., 22. + super::noise(i + 7) * 42., [INK, PINE, LEAF]);
    }
  }
  for (x, w, k) in [(289., 99., 2), (573., 78., 2), (879., 252., 3), (1485., 116., 3)] {
    for j in 0..(w / 9.) as usize {
      let u = x + j as f64 * 9.;
      let v = 800. - 900. * ridges(u / 1600.)[k];
      s.grove(u, v - 4., 7. + super::noise(u as u32) * 13., [PINE, LEAF, LIME]);
    }
  }
  s.tint(WHITE, [241., 210., 162.], 0.);
  s.tint(RED, [174., 70., 36.], 0.);
  s.poly(
    &[
      (884., 463.),
      (924., 498.),
      (1085., 502.),
      (1133., 468.),
      (1066., 473.),
      (1018., 463.),
    ],
    WOOD,
  );
  for (x, y, w, h) in [
    (32., 17., 86., 45.),
    (98., 27., 126., 54.),
    (195., 15., 53., 39.),
  ] {
    let (x, y) = (864. + x, 463. + y);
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
    let (x, y) = (864. + x, 463. + y);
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
    s.pine(x + 864., 472., h);
  }
}
