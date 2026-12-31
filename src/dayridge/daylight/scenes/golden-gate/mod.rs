use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:golden-gate",
  base: [53., 57., 40.],
  shore: 0.75,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    mist: super::terrain::Mist::Low,
    focus: 0.38,
    sky_spans: true,
    moon_trail: (0.49, 1.15),
    pigment: [37., 87., 121.],
    landmark: Some(((203., 1230., 408., 675.), draw)),
    layers: [
      (Crag, [71., 87., 112.], [152., 153., 160.]),
      (Grass, [81., 78., 75.], [182., 156., 98.]),
      (Grass, [57., 65., 56.], [145., 133., 67.]),
      (Crag, [56., 57., 60.], [121., 101., 84.]),
      (Grass, [53., 57., 40.], [151., 130., 61.]),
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
        (0.0, 0.538),
        (0.21, 0.644),
        (0.36, 0.593),
        (0.59, 0.477),
        (0.74, 0.421),
        (0.87, 0.467),
        (1.0, 0.384),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.655),
        (0.29, 0.686),
        (0.51, 0.544),
        (0.71, 0.533),
        (0.87, 0.492),
        (1.0, 0.435),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.732),
        (0.31, 0.721),
        (0.62, 0.649),
        (0.81, 0.565),
        (1.0, 0.541),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.635),
        (0.14, 0.677),
        (0.3, 0.785),
        (0.68, 0.756),
        (0.91, 0.651),
        (1.0, 0.603),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.468),
        (0.09, 0.505),
        (0.14, 0.545),
        (0.26, 0.764),
        (0.46, 0.835),
        (0.8, 0.776),
        (0.89, 0.623),
        (0.94, 0.602),
        (1.0, 0.571),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.029, 0.032, 0.021, 0.035][k]
  })
}

// Battery East: the distant tower and roadway converge toward Marin.
fn deck(x: f64) -> f64 {
  162. - 0.063 * x
}
fn cable(x: f64) -> f64 {
  let t = (x - 361.) / 612.;
  deck(x) + 26. + (207. - 97. * t) * (2. * t - 1.).powi(2)
}

fn draw(s: &mut Shore) {
  s.tint(RED, [201., 62., 34.], 0.);
  s.tint(RUST, [117., 39., 34.], 0.);
  for (a, b) in [(0., 361.), (361., 973.), (973., 1230.)] {
    let height = |x: f64| {
      if x < 361. {
        deck(x) + 14. + 219. * (x / 361.).powi(2)
      } else if x > 973. {
        deck(x) + 10. + 126. * ((1230. - x) / 257.).powi(2)
      } else {
        cable(x)
      }
    };
    for j in 0..48 {
      let x = a + (b - a) * j as f64 / 48.;
      let u = a + (b - a) * (j + 1) as f64 / 48.;
      s.line((x, height(x)), (u, height(u)), 5., RED);
      if j % 2 == 0 {
        s.line((x, height(x)), (x, deck(x)), 1.5, RUST);
      }
    }
  }
  for (x, w) in [(973., 0.59), (361., 1.)] {
    let h = cable(x);
    s.rect(x - 59. * w, 0., 118. * w, 19. * w, SLATE);
    for sign in [-1., 1.] {
      let a = x + sign * 34. * w;
      s.rect(a - 10. * w, 18. * w, 20. * w, h - 7. * w, RUST);
      s.rect(a - 7. * w, 18. * w, 12. * w, h - 5. * w, RED);
      s.rect(a - 4. * w, h + 11. * w, 7. * w, 5. * w, LIGHT);
      s.line((a, 20. * w), (x - sign * 34. * w, deck(x)), 6. * w, RUST);
    }
    for i in 0..4 {
      let y = h - 6. * w - (h - deck(x)) * i as f64 / 4.;
      s.rect(x - 31. * w, y, 62. * w, 14. * w, RED);
      s.rect(x - 31. * w, y, 62. * w, 4. * w, RUST);
    }
  }
  for i in 0..58 {
    let x = i as f64 * 21.;
    let h = deck(x);
    s.line((x, h - 14.), (x + 11., h), 3., RED);
    s.line((x + 11., h), (x + 21., h - 15.), 3., RUST);
    s.rect(x, h + 2., 5., 3., LIGHT);
  }
  for y in [0., -14.] {
    s.line((0., deck(0.) + y), (1230., deck(1230.) + y), 5., RED);
  }
}

#[test]
fn suspension_cable_clears_the_roadway() {
  for x in [0., 1230.] {
    let bank = ridges((203. + x) / 1600.)[4] * 900.;
    assert!(bank < 675. - deck(x));
  }
  for x in 361..=973 {
    assert!(cable(x as f64) > deck(x as f64) + 25.);
  }
}
