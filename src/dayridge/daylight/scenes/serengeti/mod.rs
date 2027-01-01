use super::shore::*;

use super::noise;

// Local y rises from the bottom of the plain. Forks share a crooked spine.
fn limb(s: &mut Shore, a: (f64, f64), b: (f64, f64), r: f64, seed: u32) {
  let (dx, dy) = (b.0 - a.0, b.1 - a.1);
  let scale = r / (dx * dx + dy * dy).sqrt().max(1.);
  let edge = |x, y, w| (x + dy * scale * w, y - dx * scale * w);
  let mut prev = [edge(a.0, a.1, -1.), edge(a.0, a.1, 1.)];
  for i in 1..=7 {
    let t = i as f64 / 7.;
    let bend = t * (1. - t) * (noise(seed) * 0.68 - 0.34 + 0.18 * (noise(seed + i) - 0.5));
    let x = a.0 + dx * t + dy * bend;
    let y = a.1 + dy * t - dx * bend;
    let w = 1. - 0.79 * t;
    let next = [edge(x, y, -w), edge(x, y, w)];
    s.poly(&[prev[0], prev[1], next[1], next[0]], INK);
    prev = next;
  }
}

fn draw(s: &mut Shore) {
  s.tint(INK, [39., 32., 29.], 0.);
  s.tint(PINE, [51., 57., 31.], 0.);
  s.tint(WOOD, [86., 84., 41.], 0.);
  s.tint(SLATE, [100., 96., 71.], 0.);
  for (x, h) in [
    (96., 21.),
    (853., 14.),
    (934., 10.),
    (1186., 47.),
    (1250., 29.),
    (1442., 16.),
  ] {
    let y = 900. * (1. - ridges(x / 1600.)[2]) - h * 0.45;
    s.line((x, y), (x, y + h * 0.84), h * 0.075, SLATE);
    for i in 0..40 {
      let t = noise(x as u32 + i) - 0.5;
      let u = x + h * t * 1.48;
      let v = y + h * (0.91 - t * t + noise(i + 13) * 0.11);
      if i % 6 == 0 {
        s.line((x, y + h * 0.42), (u, v), h * 0.045, SLATE);
      }
      s.rect(u, v, h * 0.18, h * noise(i) * 0.17, SLATE);
    }
  }

  s.poly(
    &[
      (449., 181.),
      (459., 199.),
      (468., 234.),
      (466., 257.),
      (456., 284.),
      (470., 294.),
      (481., 259.),
      (480., 230.),
      (474., 204.),
      (477., 182.),
    ],
    INK,
  );
  for (i, (base, x, y, spread)) in [
    ((468., 263.), 293., 363., 61.),
    ((465., 282.), 326., 405., 78.),
    ((462., 282.), 410., 440., 74.),
    ((464., 283.), 480., 451., 60.),
    ((473., 253.), 551., 432., 69.),
    ((475., 274.), 620., 403., 73.),
    ((474., 255.), 666., 350., 57.),
    ((464., 279.), 412., 386., 49.),
    ((470., 276.), 533., 373., 56.),
  ]
  .into_iter()
  .enumerate()
  {
    let seed = 981 * i as u32 + 117;
    let fork = (base.0 * 0.39 + x * 0.61, y - 48. - noise(seed) * 21.);
    limb(s, base, fork, 5.4, seed);
    for j in 0..9 {
      let n = seed + j * 93;
      let t = (j as f64 + noise(n)) / 4.5 - 1.;
      let tip = (x + t * spread, y - t * t * 17. + noise(n + 1) * 18.);
      let junction = (
        fork.0 + (tip.0 - fork.0) * 0.45,
        fork.1 + 13. + noise(n) * 15.,
      );
      limb(s, fork, junction, 1.9, n + 4);
      limb(s, junction, tip, 1.1, n + 9);
      for k in 0..5 {
        let m = n + 15 * k;
        let u = tip.0 + 42. * (noise(m + 2) - 0.5);
        let v = tip.1 + noise(m + 3) * 22.;
        s.line(tip, (u, v), 0.85, INK);
        for l in 0..23 {
          let p = m * 137 + l * 4;
          let dx = 2. * noise(p) - 1.;
          let dy = noise(p + 1) - dx * dx * 0.44;
          let c = match dy + dx * s.side * 0.19 + noise(p + 2) * 0.47 {
            z if z > 1.09 => WOOD,
            z if z > 0.52 => PINE,
            _ => INK,
          };
          s.rect(
            u + dx * 13.,
            v + dy * 13.,
            1. + noise(p + 3) * 5.,
            1. + noise(p + 4) * 3.,
            c,
          );
        }
      }
    }
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:serengeti",
  base: [68., 50., 57.],
  shore: 1.00,
  snowline: 0.00,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Steppe,
    focus: 0.32,
    south: true,
    landmark: Some(((0., 1600., 520., 900.), draw)),
    haze_by_layer: [0.56, 0.38, 0.25, 0.14, 0.04],
    layers: [
      (Grass, [68., 72., 96.], [119., 115., 123.]),
      (Grass, [101., 90., 66.], [178., 150., 96.]),
      (Grass, [133., 97., 56.], [240., 193., 104.]),
      (Grass, [107., 80., 44.], [222., 178., 81.]),
      (Grass, [71., 53., 35.], [203., 147., 64.]),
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
        (0., 0.57),
        (0.21, 0.605),
        (0.49, 0.59),
        (0.61, 0.567),
        (0.69, 0.575),
        (0.76, 0.547),
        (0.81, 0.542),
        (0.91, 0.578),
        (1., 0.59),
      ],
    ),
    super::terrain::profile(x, &[(0.0, 0.62), (0.41, 0.65), (1.0, 0.59)]),
    super::terrain::profile(x, &[(0.0, 0.65), (0.66, 0.68), (1.0, 0.63)]),
    super::terrain::profile(x, &[(0.0, 0.69), (0.53, 0.72), (1.0, 0.67)]),
    super::terrain::profile(x, &[(0.0, 0.77), (0.36, 0.74), (1.0, 0.82)]),
  ];
  std::array::from_fn(|k| {
    heights[k] + super::terrain::detail(x, k, 1.) * [0.24, 0.09, 0.08, 0.07, 0.09][k]
  })
}

#[test]
fn acacia_roots_stay_on_the_foreground() {
  for x in 449..478 {
    assert!(ridges(x as f64 / 1600.)[4] < 1. - 185. / 900.);
  }
}
