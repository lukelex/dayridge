use super::{mix, noise, ridge, smooth, texture, Color};

use super::Terrain;
#[derive(Clone, Copy)]
pub(super) enum Mist {
  None,
  Cascade,
  Low,
  Spray,
}

// Each profile is a handful of control points along the same five depth
// layers as Alpine lake. Add smaller ridges after shaping the silhouette.
pub(super) fn profile(x: f64, points: &[(f64, f64)]) -> f64 {
  for pair in points.windows(2) {
    let [(a, b), (c, d)] = [pair[0], pair[1]];
    if x <= c {
      return b + (d - b) * (x - a) / (c - a);
    }
  }
  points.last().unwrap().1
}

fn lit(rgb: Color, gain: Color) -> Color {
  std::array::from_fn(|i| rgb[i] * gain[i])
}

pub(super) fn detail(x: f64, k: usize, edge: f64) -> f64 {
  ridge(x, k as u32) - (0.39 + 0.082 * k as f64 - 0.21 * edge) - 0.145
}

pub(super) enum Edge {
  Plain,
  Hills,
  Coast,
  Beach,
}

// Blend beyond the original canvas without mirroring the silhouette.
pub(super) fn extend(x: f64, ridges: fn(f64) -> [f64; 5], style: Edge) -> [f64; 5] {
  let edge = x.clamp(0., 1.);
  let heights = ridges(edge);
  let distance = (x - edge).abs();
  std::array::from_fn(|k| {
    let layer = k as u32;
    let start = 1. + edge * 2.;
    let relief = ridge(start + distance, layer) - ridge(start, layer) + 0.42 * distance;
    // Keep low horizons open on ultrawide displays.
    if matches!(style, Edge::Plain) {
      return heights[k] + 0.12 * relief;
    }
    let wing = match style {
      Edge::Beach if edge == 0. => heights[k] + 0.06 * distance,
      Edge::Beach | Edge::Coast => 0.49 + 0.052 * k as f64,
      _ => 0.22 + 0.085 * k as f64,
    };
    (heights[k] + (wing - heights[k]) * smooth(distance / 0.36) + relief * 0.65).max(0.055)
  })
}

#[test]
fn spray_scanline_matches_individual_samples() {
  let gain = [0.93, 0.81, 0.76];
  let color = [43., 56., 72.];
  for y in [0.27, 0.36, 0.49, 0.63, 0.71] {
    let mut line = Mist::Spray.row(y, false, gain, 0.013).unwrap();
    for col in 0..1600 {
      let x = col as f64 / 1600.;
      assert_eq!(line(color, 2, x, y), Mist::Spray.sample(color, 2, x, y, gain, 0.013));
    }
  }
}

impl super::Water {
  pub(super) fn wash(self, y: f64, gain: Color) -> Option<(Color, f64)> {
    match self {
      Self::Ice => Some((lit([25., 115., 157.], gain), 0.24 * smooth((y - 0.64) / 0.018))),
      Self::Channel => Some((lit([29., 132., 142.], gain), 0.23 * smooth((y - 0.72) / 0.018))),
      _ => None,
    }
  }
}

impl Terrain {
  pub(super) fn base(self) -> Color {
    self.landscape().base
  }

  pub(super) fn shore(self) -> f64 {
    self.landscape().shore
  }

  pub(super) fn snowline(self) -> f64 {
    self.landscape().snowline
  }

  pub(super) fn ridges(self, x: f64) -> [f64; 5] {
    (self.landscape().ridges)(x)
  }
}

impl Mist {
  pub(super) fn row(
    self,
    y: f64,
    water: bool,
    gain: Color,
    offset: f64,
  ) -> Option<impl FnMut(Color, usize, f64, f64) -> Color> {
    // Land shares one height across the row. Directly shaded reflections
    // displace that height at every column, so sample those individually.
    let mut noise = super::texture_line(y * if matches!(self, Self::Spray) { 30. } else { 31. });
    let spray = smooth(1. - (y - 0.49).abs() / 0.16);
    let spray_tint = lit([194., 221., 226.], gain);
    let strength = smooth(1. - (y - 0.56).abs() / 0.12);
    if matches!(self, Self::None) || (matches!(self, Self::Low) && !water && strength == 0.) {
      return None;
    }
    let tint = lit([195., 206., 205.], gain);
    Some(move |color, k, x, surface| match self {
      Self::Spray if !water => {
        let color = if spray > 0. {
          let mist = spray * noise((x + 12. + offset) * 7.);
          mix(color, spray_tint, 0.42 * mist)
        } else {
          color
        };
        Self::falls(color, x, y, gain)
      }
      Self::Low if !water => {
        let haze = strength * noise((x + 12. + offset) * 6.);
        mix(color, tint, 0.32 * haze)
      }
      _ => self.sample(color, k, x, surface, gain, offset),
    })
  }

  fn sample(
    self,
    c: Color,
    k: usize,
    x: f64,
    v: f64,
    gain: Color,
    mist_offset: f64,
  ) -> Color {
    match self {
      Mist::Cascade if k == 2 && (0.15..0.32).contains(&x) => {
        let dx = x + 0.009 * texture(53. * x, v * 13.) + 0.002 * texture(22., v * 47.);
        let stream = [0.181, 0.197, 0.209, 0.23, 0.243, 0.251, 0.278]
          .into_iter()
          .map(|center| (dx - center).abs())
          .fold(1., f64::min);
        let spray = smooth((v - 0.54) / 0.2);
        let veil = smooth(1. - stream / (0.002 + 0.004 * v + 0.009 * spray))
          * smooth((v - 0.31) / 0.15)
          * (0.38 + 0.53 * texture(x * 178., v * 29.));
        mix(c, lit([216., 240., 244.], gain), veil * (1. - 0.65 * spray))
      }
      Mist::Low if (v - 0.56).abs() < 0.12 => {
        let haze =
          smooth(1. - (v - 0.56).abs() / 0.12) * texture((x + 12. + mist_offset) * 6., v * 31.);
        mix(c, lit([195., 206., 205.], gain), 0.32 * haze)
      }
      Mist::Spray => {
        let c = if (v - 0.49).abs() < 0.16 {
          let mist =
            smooth(1. - (v - 0.49).abs() / 0.16) * texture((x + 12. + mist_offset) * 7., v * 30.);
          mix(c, lit([194., 221., 226.], gain), 0.42 * mist)
        } else {
          c
        };
        Self::falls(c, x, v, gain)
      }
      _ => c,
    }
  }

  fn falls(c: Color, x: f64, v: f64, gain: Color) -> Color {
    // Both falls, including the maximum bend and spray width.
    if v <= 0.28 || !(0.11..0.17).contains(&x) {
      return c;
    }
    let x = x + 0.006 * texture(7., v * 11.) + 0.002 * texture(4., v * 47.);
    let dx = (x - 0.136).abs().min((x - 0.148).abs() + 0.004);
    let width = 0.001 + 0.006 * v;
    let spray = smooth((width - dx) / width) * smooth((v - 0.28) / 0.12);
    mix(
      c,
      lit([203., 233., 235.], gain),
      spray * (0.5 + 0.46 * texture(x * 500., v * 22.)),
    )
  }
}

impl Terrain {
  pub(super) fn water_tint(self, sky: Color, gain: Color, depth: f64) -> Color {
    let pigment = self.landscape().render.pigment;
    let local = lit(super::cel::pigment(pigment), gain);
    let aqua = lit([44., 181., 214.], gain);
    mix(mix(sky, aqua, 0.63), local, 0.22 + 0.72 * depth)
  }

  pub(super) fn water_line(
    self,
    y: f64,
    ripple: f64,
    gain: Color,
  ) -> impl FnMut(Color, f64, Option<&Curtain>) -> Color {
    // Reuse lattice corners across the scanline, including displaced reflections.
    let mut reef_large = super::texture_line(y * 32.);
    let mut reef_small = super::texture_line(y * 110.);
    let water = self.landscape().render.water;
    let wash = water.wash(y, gain);
    let depth = smooth((y - self.shore()) / 0.045);
    move |lake, x, band| match water {
      super::Water::Reef(opacity) => {
        let reef_opacity = depth * opacity;
        let reef = reef_large((x + 12.) * 7.) * 0.66 + reef_small((x + 12.) * 32.) * 0.34;
        let shallows = mix(
          [0., 107., 139.],
          [91., 242., 217.],
          super::cel::bands((y - 0.63) * 3.9 + 1.08 * (reef - 0.5)),
        );
        mix(lake, lit(shallows, gain), reef_opacity)
      }
      super::Water::Surf => {
        let x = x + 12.;
        let coast = 0.736 + 0.216 * (x - 12.) + 0.034 * texture(x * 6., y * 4.) + ripple * 0.31;
        let wave = texture(x * 33., y * 143.);
        let surf = (coast - y) * 14. + 0.35 * texture(x * 13., y * 28.);
        let breaker =
          smooth(1. - surf.fract() / 0.2) * smooth((wave - 0.14) / 0.68) * smooth(surf * 4.);
        let foam = smooth(1. - (y - coast).abs() / (0.007 + 0.042 * wave)).max(breaker * 0.76);
        let sand = lit([28., 32., 42.], gain);
        let sea = if y > coast {
          mix(lake, sand, 0.65 + 0.35 * smooth((y - coast) / 0.08))
        } else {
          lake
        };
        mix(
          sea,
          lit([225., 243., 249.], gain),
          smooth((foam - 0.28) * 5.) * (0.76 + 0.24 * wave),
        )
      }
      super::Water::Channel | super::Water::Ice => {
        let sea = wash.map_or(lake, |(color, amount)| mix(lake, color, amount));
        if water == super::Water::Channel {
          return sea;
        }
        band.map_or(sea, |b| {
          mix(sea, b.light(sea, 0.55 - (y - 0.64) + ripple), 0.33)
        })
      }
      super::Water::Northern => band.map_or(lake, |b| {
        mix(lake, b.light(lake, 0.53 - (y - 0.69) * 1.18 + ripple), 0.38)
      }),
      super::Water::Plain => lake,
    }
  }

  pub(super) fn aurora(self, alt: f64, direct: f64, lunar: f64, time: i64, w: i32) -> Vec<Curtain> {
    if alt >= -6. || direct <= 0.25 {
      return vec![];
    }
    let strength = aurora_strength(alt, direct, lunar, time);
    if strength == 0. {
      return vec![];
    }
    // Slow drift on the existing daylight schedule, with no animation timer.
    let phase = time as f64 / 86400000. * std::f64::consts::TAU;
    (0..w)
      .map(|col| {
        let x = col as f64 / w as f64;
        let fold = 0.09 * (x * 8. + phase).sin() + 0.035 * (x * 21. - phase).sin();
        let rays = 0.42 + 0.38 * texture(x * 72., 2.) + 0.2 * texture(x * 360., 4.);
        Curtain {
          base: 0.32 + fold,
          strength: strength * rays * smooth(4. * x) * smooth(4. * (1. - x)),
        }
      })
      .collect()
  }
}

// Illustrative activity, not a geomagnetic forecast. Blend daily samples
// continuously so midnight, restarts and different displays agree.
fn aurora_strength(alt: f64, direct: f64, lunar: f64, time: i64) -> f64 {
  let day = time.div_euclid(86_400_000) as u32;
  let t = smooth(time.rem_euclid(86_400_000) as f64 / 86_400_000.);
  let activity = noise(day) * (1. - t) + noise(day.wrapping_add(1)) * t;
  let darkness = smooth((-alt - 6.) / 10.);
  let transmission = direct * smooth((direct - 0.25) / 0.55);
  darkness * transmission * smooth((activity - 0.25) / 0.65) * (1. - 0.72 * lunar)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn aurora_has_quiet_nights_and_fades_under_moon_clouds_and_twilight() {
    let midnight = 20628 * 86_400_000_i64;
    let clear = aurora_strength(-20., 1., 0., midnight);
    assert!(clear > 0.9);
    for (alt, direct, lunar) in [(-10., 1., 0.), (-20., 0.62, 0.), (-20., 1., 1.)] {
      let dim = aurora_strength(alt, direct, lunar, midnight);
      assert!(dim > 0. && dim < clear * 0.5);
    }
    assert_eq!(aurora_strength(-20., 1., 0., midnight + 86_400_000), 0.);
    assert_eq!(aurora_strength(-20., 0.12, 0., midnight), 0.);
    assert_eq!(aurora_strength(-6., 1., 0., midnight), 0.);
    assert!((aurora_strength(-20., 1., 0., midnight - 1) - clear).abs() < 1e-8);
  }
}

pub(super) struct Curtain {
  base: f64,
  strength: f64,
}
impl Curtain {
  pub(super) fn light(&self, c: Color, y: f64) -> Color {
    let h = self.base - y;
    if h <= -0.035 || h >= 0.29 {
      return c;
    }
    let hem = smooth((h + 0.009) * 112.) * smooth((0.036 - h) * 36.);
    let glow = 0.76 * smooth((h + 0.035) / 0.055) * smooth(1. - h / 0.29) + 0.24 * hem;
    let hue = mix([43., 255., 178.], [154., 93., 255.], smooth((h - 0.04) / 0.15));
    mix(c, hue, glow * self.strength)
  }
}
