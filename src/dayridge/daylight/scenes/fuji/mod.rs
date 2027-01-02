//! Lake Kawaguchiko. The far shore and cone are in landscape coordinates;
//! the overhanging cherry is anchored to the near edge of the frame.
pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:fuji",
  base: [12., 68., 76.],
  shore: 0.72,
  snowline: 0.35,
  ridges,
  render: super::Render {
    climate: super::season::Climate::SnowCap,
    focus: 0.63,
    lightning_x: Some(0.78),
    inversion: true,
    moon_trail: (0.31, 0.54),
    ..super::Render::DEFAULT
  },
  artwork: None,
};

use super::{cel::Light, grain, ink::Canvas, mix, noise, render_rows, smooth, texture_line};
#[cfg(test)]
use super::{season::Season, Terrain, View};
use super::{terrain::profile, texture, Color};

mod cherry;
mod lake;
mod mountain;

const SUMMIT: f64 = 0.575;

pub(super) fn diamond(x: f64, visible: f64, direct: f64) -> f64 {
  // The disc must straddle the crater rim. Visibility also accounts for
  // the narrower summit in panoramic crops.
  let aligned = smooth((0.038 - (x - SUMMIT).abs()) / 0.022);
  aligned * direct * direct * 4. * visible * (1. - visible)
}

pub(super) fn flare(sky: Color, dx: f64, dy: f64, strength: f64) -> Color {
  // Screen distances in frame heights, so the rays keep their angles.
  let x = dx.abs();
  let y = dy.abs();
  let r = x.max(y);
  if r >= 0.16 {
    return sky;
  }
  let axis = smooth(1. - x.min(y) / 0.008) * smooth(1. - r / 0.16);
  let diagonal = smooth(1. - (x - y).abs() / 0.007) * smooth(1. - r / 0.099);
  let core = smooth(1. - (x * x + y * y) / 0.008);
  let light = strength * (0.62 * core + 1.35 * axis + diagonal).min(1.);
  mix(sky, [255., 252., 235.], light)
}

#[test]
fn diamond_needs_a_partially_visible_summit_sun() {
  assert_eq!(diamond(SUMMIT, 0.5, 1.), 1.);
  assert_eq!(diamond(SUMMIT, 0., 1.), 0.);
  assert_eq!(diamond(SUMMIT, 1., 1.), 0.);
  assert_eq!(diamond(SUMMIT, 0.5, 0.), 0.);
  assert_eq!(diamond(0.45, 0.5, 1.), 0.);
}

pub(super) fn ridges(x: f64) -> [f64; 5] {
  let u = x + 12.;
  let rough = |layer| {
    (texture(u * 37., layer) - 0.5) * 0.016
      + (texture(u * 137., layer) - 0.5) * 0.008
      + (texture(u * 651., layer) - 0.5) * 0.004
  };
  let rim = profile(
    x.clamp(0., 1.),
    &[
      (0., 0.64),
      (0.21, 0.53),
      (0.33, 0.449),
      (0.42, 0.363),
      (0.477, 0.29),
      (0.538, 0.189),
      (0.547, 0.181),
      (0.554, 0.184),
      (0.568, 0.188),
      (0.58, 0.181),
      (0.598, 0.184),
      (0.608, 0.175),
      (0.623, 0.192),
      (0.669, 0.273),
      (0.736, 0.36),
      (0.807, 0.433),
      (0.91, 0.506),
      (1., 0.547),
    ],
  );
  // The foothills overlap in opposite directions. Extend their ends into
  // the panorama, keeping the summit as the only high point.
  let hill = |k| (texture(u * 8., k) - 0.5) * 0.063 + rough(k);
  let trees = texture(u * 490., 8.) * texture(u * 115., 9.);
  [
    rim + rough(0.) * 0.46,
    0.574 - 0.169 * smooth((0.49 - x) / 0.45) - 0.091 * smooth((x - 0.56) / 0.29) + hill(1.),
    0.62 - 0.10 * smooth((0.35 - x) / 0.32) - 0.21 * smooth((x - 0.48) / 0.54) + hill(2.),
    0.678 - 0.124 * smooth((0.51 - x) / 0.42) - 0.065 * smooth((x - 0.66) / 0.21) + hill(3.) * 0.58
      - 0.009 * trees,
    0.76 - 0.207 * smooth((x - 0.69) / 0.32) - 0.084 * smooth((0.31 - x) / 0.24) + hill(4.) * 0.62
      - 0.034 * trees,
  ]
}

pub(super) fn draw(p: &mut Canvas, light: &Light, pack: f64, inversion: f64) {
  mountain::cone(p, light, pack);
  mountain::foothills(p, light, inversion);
}

pub(super) fn water(p: &mut Canvas, light: &Light, bank: usize, cx: f64, power: f64, sun: bool, drift: f64) {
  lake::paint(p, light, bank, cx, power, sun, drift);
  cherry::draw(p, light);
}

#[cfg(test)]
mod tests {
  use super::*;

  fn light(date: &str, side: f64) -> Light {
    Light {
      day: 1.,
      gold: 0.,
      moon: 0.,
      side,
      cover: 0.,
      season: Season::new(Terrain::Fuji, date).unwrap(),
      occlusion: true,
      enhanced_lighting: true,
      silver: 0.,
      settled: 0.,
    }
  }

  #[test]
  fn snow_catches_opposing_light_and_recedes_in_summer() {
    let crop = |date, side| {
      let mut p = Canvas::new(&View::new(800, 450, Terrain::Fuji), 800, 450);
      p.record = true;
      mountain::cone(&mut p, &light(date, side), 0.);
      p.draw(324);
      let patch = |x: usize| {
        (110..137)
          .flat_map(|y| {
            let start = 3 * (y * p.width + x);
            p.data[start..start + 90].iter().step_by(3)
          })
          .map(|v| u32::from(*v))
          .sum::<u32>()
      };
      (patch(413), patch(486), p.skyline)
    };
    let (left, right, rim) = crop("", -0.9);
    let (evening_left, evening_right, _) = crop("", 0.9);
    let (summer, _, bare) = crop("2026-07-21", -0.9);
    assert!(left > evening_left && right < evening_right);
    assert!(left > summer);
    assert_eq!(rim[484], bare[484]);
    assert!(rim[484] < rim[455] && rim[455] < rim[503]);
  }

  #[test]
  fn bare_branches_keep_their_frame_anchor_and_stay_out_of_the_reflection() {
    for (w, h) in [(320, 180), (540, 960), (1280, 360)] {
      let view = View::new(w, h, Terrain::Fuji);
      let mut p = Canvas::new(&view, w as usize, h as usize);
      cherry::draw(&mut p, &light("2026-01-21", 0.));
      p.draw(p.height);
      let scale = (w as f64 / 1600.).min(h as f64 / 900.);
      let elbow = (147. * scale) as usize * p.width + (24. * scale) as usize;
      assert_ne!(p.data[elbow * 3], 0);
      assert!(p.skyline.iter().all(|y| *y == p.height));
      let below = (341. * scale).ceil() as usize;
      assert!(p.data[below * p.width * 3..].iter().all(|c| *c == 0));
    }
  }

  #[test]
  fn the_far_bank_reaches_the_water_in_every_crop() {
    for (w, h) in [(320, 180), (180, 320), (640, 180)] {
      let view = View::new(w, h, Terrain::Fuji);
      let mut p = Canvas::new(&view, w as usize, h as usize);
      let bank = ((LANDSCAPE.shore * 900. - p.top) * p.scale).round() as usize;
      mountain::foothills(&mut p, &light("", 0.), 0.);
      p.draw(bank);
      let stride = 3 * p.width;
      assert!(p.data[(bank - 1) * stride..bank * stride].iter().all(|&v| v > 0));
      assert!(p.data[bank * stride..].iter().all(|&v| v == 0));
    }
  }
}
