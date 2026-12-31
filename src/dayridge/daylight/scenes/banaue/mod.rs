use super::relief::Material::*;
use super::shore::*;

#[test]
fn terrace_faces_follow_the_light_across_the_valley() {
  for (x, sign) in [(0.23, -1.), (0.72, 1.)] {
    let mut lit = false;
    for i in 600..900 {
      let sample = |side| paddy(x, i as f64 / 900., 4, side, 0.4, 0.3);
      assert!(sample(sign) >= sample(-sign));
      lit |= sample(sign) > sample(-sign);
    }
    assert!(lit);
  }
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:banaue",
  base: [25., 53., 40.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Rainforest,
    focus: 0.61,
    sky_spans: true,
    relief_samples: 560.,

    landmark: Some(((923.0, 276.0, 94.0, 606.0), draw)),
    layers: [
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Terrace, [35., 60., 48.], [183., 191., 100.]),
      (Terrace, [38., 54., 42.], [155., 169., 61.]),
      (Terrace, [25., 53., 40.], [221., 201., 96.]),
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
        (0.0, 0.29),
        (0.18, 0.37),
        (0.38, 0.26),
        (0.64, 0.45),
        (0.83, 0.33),
        (1.0, 0.28),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.4),
        (0.28, 0.49),
        (0.54, 0.53),
        (0.76, 0.42),
        (1.0, 0.32),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.39),
        (0.15, 0.46),
        (0.32, 0.57),
        (0.46, 0.61),
        (0.66, 0.54),
        (0.89, 0.44),
        (1.0, 0.36),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.58),
        (0.22, 0.61),
        (0.39, 0.69),
        (0.63, 0.62),
        (0.77, 0.52),
        (1.0, 0.49),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.62),
        (0.21, 0.72),
        (0.4, 0.84),
        (0.65, 0.76),
        (0.81, 0.66),
        (1.0, 0.61),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.15)
}

// Contours wrap around the opposing spurs above the town.
pub(super) fn paddy(x: f64, y: f64, k: usize, side: f64, grain: f64, spur: f64) -> f64 {
  let offset = x - 0.42;
  let hill = (offset * offset + 0.012).sqrt();
  let contour = y + hill * 0.43 + spur * 0.071;
  let row = (contour * (46. - 14. * y) + k as f64 * 0.43).fract();
  let sun = side * offset / hill;
  let wall = 0.09 + 0.21 * grain;
  let bed = 0.48 + 0.13 * sun + 0.16 * grain + 0.24 * spur;
  let lip = super::smooth((row - 0.21) * 16.) * super::smooth((1. - row) * 21.);
  let grove = super::smooth((spur - 0.66) * 5.);
  wall + (bed - wall) * lip * (1. - grove)
}

fn draw(s: &mut Shore) {
  s.tint(RED, [179., 132., 75.], 0.);
  s.tint(RUST, [95., 72., 47.], 0.);
  for (x, y, r) in [
    (15., 19., 0.49),
    (69., 31., 0.35),
    (103., 7., 0.58),
    (168., 28., 0.45),
    (218., 42., 0.32),
  ] {
    for dx in [6., 72.] {
      s.rect(x + dx * r, y - 7., 4. * r, 15., INK);
    }
    s.cabin(x, y, r);
  }
}
