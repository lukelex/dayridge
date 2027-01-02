use super::{
  cel::{rgb, Light},
  grain,
  ink::Canvas,
  mix, noise, render_rows, smooth, texture_line,
};
#[cfg(test)]
use super::{season::Season, Terrain, View};

mod island;
mod sea;
mod shore;

const BANK: f64 = LANDSCAPE.shore * 900.;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:bora-bora",
  base: [9., 94., 77.],
  shore: 0.61,
  snowline: 0.,
  ridges,
  render: super::Render {
    south: true,
    climate: super::season::Climate::Tropical,
    moon_trail: (0.60, 1.12),
    pigment: [47., 204., 180.],
    water: super::Water::Reef(0.71),
    ..super::Render::DEFAULT
  },
  artwork: None,
};

pub(super) fn bloom(y: f64, altitude: f64, lunar: f64) -> f64 {
  super::smooth((-altitude - 6.) / 10.) * (1. - lunar) * super::smooth((y - 0.67) * 12.)
}

pub(super) fn plankton(lake: super::Color, x: f64, y: f64, wave: f64, bloom: f64) -> super::Color {
  // Broken ribbons follow two shallow reef arcs. Only the disturbed
  // water at a wave crest lights up; the troughs stay dark.
  let outer = y - 0.79 - 0.32 * (x - 0.27).powi(2);
  let inner = y - 0.885 - 0.46 * (x - 0.88).powi(2);
  let distance = outer.abs().min(inner.abs());
  if distance >= 0.055 {
    return lake;
  }
  let bank = super::smooth(1. - distance * 18.2);
  let crest = super::smooth((wave + 0.22 * bank - 0.72) * 4.);
  let light = bloom * bank * (0.07 + crest * (0.25 + 0.68 * crest));
  [lake[0], lake[1] + 150. * light, lake[2] + 195. * light]
}

#[test]
fn dark_reef_crests_light_up() {
  let lake = [4., 20., 32.];
  let glow = bloom(0.79, -18., 0.);
  assert_eq!(bloom(0.79, 0., 0.), 0.);
  assert_eq!(bloom(0.79, -18., 1.), 0.);
  assert_eq!(bloom(0.61, -18., 0.), 0.);
  assert_eq!(plankton(lake, 0.27, 0.68, 1., glow), lake);
  assert!(plankton(lake, 0.27, 0.79, 0.9, glow)[2] > plankton(lake, 0.27, 0.79, 0.2, glow)[2] + 100.);
}

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    match k {
      0 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.66),
            (0.22, 0.52),
            (0.38, 0.32),
            (0.41, 0.19),
            (0.46, 0.21),
            (0.51, 0.37),
            (0.58, 0.30),
            (0.64, 0.46),
            (0.8, 0.63),
            (1., 0.66),
          ],
        ) + detail * 0.48
      }
      _ => {
        0.65 + d * 0.041 - (0.345 - d * 0.032) * super::smooth(1. - (x - 0.43 - d * 0.033).abs() / 0.49)
          + detail * (0.78 - d * 0.14)
      }
    }
  })
}

pub(super) fn draw(p: &mut Canvas, light: &Light) {
  island::draw(p, light);
  shore::village(p, light);
}

pub(super) fn water(p: &mut Canvas, light: &Light, bank: usize, cx: f64, power: f64, alt: f64, drift: f64) {
  sea::paint(p, light, bank, cx, power, alt, drift);
  shore::canoe(p, light);
  shore::garden(p, light);
}

#[cfg(test)]
mod tests {
  use super::*;

  fn noon() -> Light {
    Light {
      day: 1.,
      gold: 0.,
      moon: 0.,
      side: 0.,
      cover: 0.,
      season: Season::new(Terrain::Lagoon, "").unwrap(),
      occlusion: true,
      enhanced_lighting: true,
      silver: 0.,
      settled: 0.,
    }
  }

  #[test]
  fn the_summit_notch_and_pilings_survive_the_thumbnail_crop() {
    let l = noon();
    for (w, h) in [(320, 180), (1600, 900), (1920, 540), (540, 960)] {
      let view = View::new(w, h, Terrain::Lagoon);
      let mut p = Canvas::new(&view, w as usize, h as usize);
      p.record = true;
      island::draw(&mut p, &l);
      shore::village(&mut p, &l);
      p.draw(p.height);
      let y = |x: f64| {
        let i = ((x - p.left) * p.scale) as usize;
        p.top + p.skyline[i] as f64 / p.scale
      };
      assert!((132. ..155.).contains(&y(670.)));
      assert!(y(814.) > y(932.) + 30.);
      if w > h && w >= 1600 {
        let row = ((BANK - p.top) * p.scale) as usize - 1;
        let pixel = |x: f64| {
          let col = ((x - p.left) * p.scale) as usize;
          p.data[(row * p.width + col) * 3]
        };
        assert!(pixel(1480.) > 0);
        assert_eq!(pixel(1490.), 0);
      }
    }
  }

  #[test]
  fn pennant_projects_above_the_shore_without_entering_the_reflection() {
    let view = View::new(1600, 900, Terrain::Lagoon);
    let mut p = Canvas::new(&view, 1600, 900);
    shore::canoe(&mut p, &noon());
    p.draw(p.height);
    assert!(p.data[(510 * 1600 + 384) * 3] > 200);
    assert_eq!(p.skyline[384], p.height);
  }

  #[test]
  fn opposing_faces_trade_the_warm_light() {
    let mut l = noon();
    l.gold = 0.85;
    let rock = |l: &Light, normal| l.face(0x637886, normal)[0];
    l.side = -0.85;
    assert!(rock(&l, -1.) > rock(&l, 1.) + 40.);
    l.side = 0.85;
    assert!(rock(&l, -1.) + 40. < rock(&l, 1.));
    l.side = 0.;
    assert_eq!(rock(&l, 1.), rock(&l, -1.));
  }
}
