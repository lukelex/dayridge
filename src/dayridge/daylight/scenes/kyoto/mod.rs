use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:kyoto",
  base: [53., 41., 52.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Cropland,
    focus: 0.46,

    landmark: Some(((412., 664., 489., 720.), draw)),
    layers: [
      (Crag, [71., 65., 89.], [155., 135., 129.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Forest, [87., 48., 50.], [197., 107., 56.]),
      (Forest, [56., 35., 50.], [160., 76., 46.]),
      (Street, [41., 36., 45.], [179., 151., 129.]),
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
        (0.0, 0.47),
        (0.16, 0.42),
        (0.35, 0.49),
        (0.61, 0.43),
        (0.79, 0.37),
        (1.0, 0.46),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.54),
        (0.23, 0.53),
        (0.46, 0.59),
        (0.72, 0.48),
        (1.0, 0.45),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.48),
        (0.14, 0.6),
        (0.4, 0.65),
        (0.77, 0.56),
        (1.0, 0.49),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.53),
        (0.13, 0.65),
        (0.43, 0.71),
        (0.72, 0.66),
        (0.84, 0.53),
        (1.0, 0.43),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.59),
        (0.24, 0.75),
        (0.46, 0.79),
        (0.76, 0.71),
        (1.0, 0.62),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.22)
}

// The flagstones widen toward the viewer, with dark drainage channels
// along both sides of the street.
pub(super) fn street(x: f64, y: f64, grain: f64) -> f64 {
  let d = (y - 0.74).max(0.02);
  let u = (x - 0.45) / d;
  if u.abs() > 0.91 {
    return grain * 0.27;
  }
  let slab = 0.9 / d;
  let seam = (u * 3. + 0.5 * slab.floor()).rem_euclid(1.);
  if slab.fract() < 0.052 || seam < 0.025 || u.abs() > 0.83 {
    return 0.31;
  }
  0.61 + 0.18 * grain
}

// View up Yasaka-dori. The five roofs narrow toward the bronze finial.
fn draw(s: &mut Shore) {
  s.tint(WHITE, [230., 196., 147.], 0.);
  s.tint(RED, [161., 55., 27.], 0.);
  s.tint(RUST, [108., 39., 27.], 0.);
  s.tint(STRAW, [212., 126., 45.], 0.);
  s.tint(SLATE, [54., 53., 67.], 0.);
  s.rect(234., 9., 161., 48., RUST);
  s.rect(311., 331., 5., 149., INK);
  for i in 0..9 {
    let w = 12. - i as f64 * 0.85;
    s.rect(313. - w, 390. + 8. * i as f64, 2. * w, 3., STRAW);
  }
  for i in 0..5 {
    let y = 42. + 65. * i as f64;
    let w = 167. - 12. * i as f64;
    let p = |t: f64, h: f64| (313. + t * w, y + h);
    s.rect(313. - w * 0.48, y - 10., w * 0.96, 62., RED);
    s.rect(313. - w * 0.43, y + 2., w * 0.86, 24., WHITE);
    for j in -4..=4 {
      s.rect(310. + j as f64 * w * 0.105, y - 5., 6., 41., INK);
    }
    s.rect(313. - 0.65 * w, y, w * 1.3, 7., INK);
    for j in -10..=10 {
      s.rect(312. + j as f64 * w * 0.06, y + 6., 2., 8., RED);
    }
    s.rect(313. - 0.64 * w, y + 13., w * 1.28, 2., RUST);
    s.poly(
      &[
        p(-1., 52.),
        p(-0.64, 43.),
        p(-0.36, 55.),
        p(0., 95.),
        p(0.36, 55.),
        p(0.64, 43.),
        p(1., 52.),
        p(0.78, 26.),
        p(0., 21.),
        p(-0.78, 26.),
      ],
      SLATE,
    );
    s.poly(
      &[
        p(-1., 53.),
        p(-0.63, 38.),
        p(0., 36.),
        p(0.63, 38.),
        p(1., 53.),
        p(0.78, 28.),
        p(0., 23.),
        p(-0.78, 28.),
      ],
      INK,
    );
  }
  for (x, sign) in [(31., 1.), (639., -1.)] {
    for i in 1..26 {
      let u = x + sign * super::noise(i + x as u32) * 133.;
      let v = 233. - (x - u).abs() * 0.54 + super::noise(i + 54) * 63.;
      s.line((x + 42. * sign, 91.), (u, v), 2., INK);
      for j in 0..77 {
        let n = i * 211 + j + x as u32;
        let dx = super::noise(n) * 52. - 26.;
        let dy = super::noise(n + 83) * 32. - dx * dx * 0.021;
        let c = if dy < 4. {
          RUST
        } else if n % 6 == 0 {
          STRAW
        } else {
          RED
        };
        s.rect(u + dx, v + dy, 4. + super::noise(n + 90) * 5., 5., c);
      }
    }
  }
  // Paper lanterns under the eaves of the machiya.
  for (x, y, r) in [
    (177., 9., 0.76),
    (347., 13., 0.83),
    (22., 0., 1.23),
    (472., 0., 1.27),
  ] {
    let p = |a: f64, b: f64| (x + a * r, y + b * r);
    s.rect(x, y, 137. * r, 112. * r, WOOD);
    s.rect(x, y + 59. * r, 137. * r, 48. * r, WHITE);
    for j in 0..15 {
      let u = x + 9. * j as f64 * r;
      s.rect(u, y, 4. * r, 54. * r, INK);
      if j % 3 == 0 {
        s.rect(u, y + 62. * r, 9. * r, 32. * r, INK);
      }
    }
    for h in [48., 103.] {
      s.poly(
        &[p(-14., h), p(12., h + 25.), p(123., h + 25.), p(148., h)],
        SLATE,
      );
      s.rect(x - 12. * r, y + h * r, 158. * r, 6. * r, INK);
    }
    let lantern = x + if x < 300. { 115. } else { 12. } * r;
    s.rect(lantern, y + 24. * r, 14. * r, 23. * r, LIGHT);
  }
}
