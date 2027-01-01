use super::{mix, smooth, Color, View};

pub(super) fn silver_snow(palette: &mut [Color; 2], strength: f64) {
  palette[1] = mix(palette[1], [205., 226., 252.], 0.42 * strength);
}

#[derive(Clone, Copy, Default)]
struct Face {
  contrast: f64,
  glow: f64,
}

// Keep the ray direction independent of cloud cover. Track distance from
// the last blocking peak so the edge spreads across a long valley.
struct Horizon {
  height: f64,
  distance: f64,
}

impl Horizon {
  fn new() -> Self {
    Self { height: f64::INFINITY, distance: 0. }
  }

  fn sweep(&mut self, top: f64, step: f64, fall: f64) -> f64 {
    let depth = top - self.height;
    let shadow = if depth > 0. {
      smooth(depth / (0.012 + (0.14 * self.distance).min(0.065)))
    } else {
      self.height = top;
      self.distance = 0.;
      0.
    };
    self.height += fall;
    self.distance += step;
    shadow
  }
}

// Painted faces have their own relief. Give them the same grazing light
// as the ridge sweep, fading through twilight before moonlight takes over.
pub(super) fn lateral(side: f64, altitude: f64, strength: f64) -> f64 {
  let height = altitude.max(0.).to_radians().sin();
  side * strength * smooth(altitude / 9.) * (1. - 0.58 * height * height)
}

pub(super) struct Sunlight {
  faces: Vec<[Face; 6]>,
  crest: Vec<f64>,
}

impl Sunlight {
  // Smaller y means higher ground. Sample both walls of a hollow at two
  // distances so an open slope or a lone cliff doesn't acquire an outline.
  // Reuse the crest falloff in light(), including in water reflections.
  pub(super) fn occlude(&mut self, ridges: &[[f64; 5]], view: &View, haze: [f64; 5]) {
    let width = ridges.len();
    let step = view.span * (16. / 9.) / width as f64;
    let near = (0.024 / step).round().max(1.) as usize;
    let far = 3 * near;
    let scale = 1. / (near as f64 * step);
    self.faces.resize(width, [Face::default(); 6]);
    for (i, column) in self.faces.iter_mut().enumerate() {
      let left = &ridges[i.saturating_sub(near)];
      let right = &ridges[(i + near).min(width - 1)];
      let west = &ridges[i.saturating_sub(far)];
      let east = &ridges[(i + far).min(width - 1)];
      for k in 0..5 {
        let y = ridges[i][k];
        let a = (y - left[k]).max((y - west[k]) / 3.);
        let b = (y - right[k]).max((y - east[k]) / 3.);
        let shelter = a.min(b);
        if shelter > 0. {
          column[k].contrast -= 0.16 * smooth(shelter * scale * 1.4);
        }
        // The palette already includes air between the ridge and viewer.
        // Shadows only darken the fraction that comes from the surface.
        if column[k].contrast < 0. {
          column[k].contrast *= 1. - haze[k];
        }
      }
      if let Some(&top) = self.crest.get(i) {
        let west = self.crest[i.saturating_sub(far)];
        let east = self.crest[(i + far).min(width - 1)];
        let shelter = top - west.max(east);
        if shelter > 0. {
          column[5].contrast -= 0.14 * smooth(shelter * scale / 3.);
        }
      }
    }
  }

  pub(super) fn moonlit(
    ridges: &[[f64; 5]],
    art: Option<&[u8]>,
    view: &View,
    moon: &super::Moon,
    strength: f64,
  ) -> Self {
    let width = ridges.len();
    let step = view.span * (16. / 9.) / width as f64;
    let radius = (0.018 / step).round().max(1.) as usize;
    let side = (moon.x - 0.5) / 0.31;
    let elevation = moon.altitude.to_radians().sin();
    // Project each blocker down the ridge towards the unlit side.
    // Near culmination, the nearly vertical ray clears adjacent peaks.
    let fall = step * moon.altitude.clamp(0., 88.).to_radians().tan() / side.abs().max(0.001);
    let mut faces = vec![[Face::default(); 6]; width];
    let mut crest = vec![];
    if let Some(bytes) = art {
      crest.resize(width, 1.);
      let height = bytes.len() / (width * 4);
      // Sample the broad silhouette, not individual leaves.
      for row in (0..height).step_by(4) {
        let y = view.y(row as f64 / height as f64);
        for (i, top) in crest.iter_mut().enumerate() {
          if *top == 1. && bytes[(row * width + i) * 4 + 3] >= 96 {
            *top = y;
          }
        }
      }
    }
    for k in 0..if art.is_some() { 6 } else { 5 } {
      let top = |i: usize| if k == 5 { crest[i] } else { ridges[i][k] };
      let mut horizon = Horizon::new();
      for n in 0..width {
        let i = if side < 0. { n } else { width - 1 - n };
        let left = i.saturating_sub(radius);
        let right = (i + radius).min(width - 1);
        let slope = (top(right) - top(left)) / (2. * radius as f64 * step);
        let incidence = (elevation + side * slope) / (1. + slope * slope).sqrt();
        let shadow = horizon.sweep(top(i), step, fall);
        let contrast = 0.22 * incidence.clamp(-0.6, 1.) - 0.04;
        faces[i][k].contrast = strength * (contrast * (1. - shadow) - 0.23 * shadow);
      }
    }
    Self { faces, crest }
  }

  pub(super) fn shade(&self, col: usize, k: usize) -> f64 {
    self
      .faces
      .get(col)
      .map_or(0., |faces| (-faces[k].contrast / 0.18).clamp(0., 1.))
  }

  // The five ridge profiles and optional illustrated silhouette use scene
  // coordinates, with smaller y values representing higher summits.
  pub(super) fn new(
    ridges: &[[f64; 5]],
    art: Option<&[u8]>,
    height: usize,
    view: &View,
    altitude: f64,
    hour: f64,
    direct: f64,
  ) -> Self {
    let side = hour.sin();
    let strength = direct * side.abs();
    if altitude <= -5. || strength == 0. {
      return Self {
        faces: vec![],
        crest: vec![],
      };
    }
    let width = ridges.len();
    let mut faces = vec![[Face::default(); 6]; width];
    let mut crest = vec![];
    if let Some(bytes) = art {
      crest.resize(width, 1.);
      for (row, line) in bytes.chunks_exact(width * 4).take(height).enumerate() {
        let y = view.y(row as f64 / height as f64);
        for (top, pixel) in crest.iter_mut().zip(line.chunks_exact(4)) {
          if *top == 1. && pixel[3] >= 96 {
            *top = y;
          }
        }
      }
    }
    let step = view.span * (16. / 9.) / width as f64;
    let radius = (0.018 / step).round().max(1.) as usize;
    let fall = altitude.clamp(0., 88.).to_radians().tan() * step / side.abs();
    let daylight = lateral(side, altitude, direct).abs();
    let twilight = strength * smooth((altitude + 5.) / 4.) * smooth((10. - altitude) / 10.);
    // Sweep from the sun-facing edge. Carry the highest projected blocker
    // forward one column at a time instead of tracing rays per pixel.
    for k in 0..if art.is_some() { 6 } else { 5 } {
      let top = |i: usize| if k == 5 { crest[i] } else { ridges[i][k] };
      let mut horizon = Horizon::new();
      for n in 0..width {
        let i = if side < 0. { n } else { width - 1 - n };
        let left = i.saturating_sub(radius);
        let right = (i + radius).min(width - 1);
        let slope = (top(right) - top(left)) / (2. * radius as f64 * step);
        let facing = (slope * side.signum()).clamp(-1., 1.);
        let shade = horizon.sweep(top(i), step, fall);
        faces[i][k] = Face {
          contrast: daylight * (0.22 * facing * (1. - shade) - 0.31 * shade),
          glow: twilight * (0.55 + 0.45 * facing) * (1. - 0.75 * shade),
        };
      }
    }
    Self { faces, crest }
  }

  pub(super) fn foreground(&self, c: Color, col: usize, y: f64) -> Color {
    let Some(top) = self.crest.get(col) else {
      return c;
    };
    self.light(c, col, 5, y - top, 0.)
  }

  pub(super) fn light(&self, c: Color, col: usize, k: usize, depth: f64, snow: f64) -> Color {
    // Both the contrast and the shorter snow glow have faded by this depth.
    if depth >= 0.18 {
      return c;
    }
    let Some(column) = self.faces.get(col) else {
      return c;
    };
    let face = column[k];
    // A silhouette describes the slope close to the crest. Let the
    // painted ground take over below it, especially under trees.
    // At twilight only exposed snow catches light. Skip the depth curve
    // altogether on unlit faces, including the reflected samples.
    let c = if face.contrast == 0. {
      c
    } else {
      let t = 1. - depth.max(0.) * (1. / 0.18);
      let contrast = face.contrast * (t * t * (3. - 2. * t));
      // Blue skylight varies less than direct light across the ridge.
      let scale = 1. + contrast;
      [c[0] * scale, c[1] * scale, c[2] * (1. + 0.72 * contrast)]
    };
    if snow == 0. || face.glow == 0. {
      return c;
    }
    let glow = face.glow * snow * smooth(1. - depth / 0.15);
    mix(c, [255., 143., 106.], glow * 0.78)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dayridge::daylight::Terrain;

  #[test]
  fn enclosed_notches_lose_skylight_even_under_clouds() {
    let sample = |width: usize, slope: f64, direct: f64| {
      let view = View::new(width as i32, width as i32 * 9 / 16, Terrain::Alpine);
      let ridges: Vec<_> = (0..width).map(|i| {
        let x = (i as f64 / width as f64 - 0.5) * (16. / 9.);
        [0.5 - x.abs() * slope, 0.5 + x, 0.5, 0.5 + x.abs(), 0.5]
      }).collect();
      let mut light = Sunlight::new(&ridges, None, width * 9 / 16, &view, 30., 1., direct);
      light.occlude(&ridges, &view, [0.; 5]);
      let red = |k, depth| light.light([100.; 3], width / 2, k, depth, 0.)[0];
      assert_eq!(red(0, 0.18), 100.);
      if direct == 0. {
        for k in 1..5 {
          assert_eq!(red(k, 0.), 100.);
        }
      }
      red(0, 0.)
    };
    let valley = sample(1600, 0.7, 0.);
    assert!(valley < sample(1600, 0.3, 0.));
    assert!((valley - sample(3200, 0.7, 0.)).abs() < 0.01);
    assert!(sample(1600, 0.7, 1.) < sample(1600, 0., 1.));
  }

  #[test]
  fn haze_fades_shadows_without_dimming_exposed_faces() {
    let view = View::new(160, 90, Terrain::Alpine);
    let ridges = [[0.5; 5]; 160];
    let mut light = Sunlight::new(&ridges, None, 90, &view, 25., 1., 1.);
    for face in &mut light.faces[80] {
      face.contrast = -0.2;
    }
    light.faces[80][3].contrast = 0.1;
    light.occlude(&ridges, &view, [1., 0.5, 0., 0.5, 0.]);
    let red = |k| light.light([100.; 3], 80, k, 0., 0.)[0];
    assert_eq!([red(0), red(1), red(2)], [100., 90., 80.]);
    assert!((red(3) - 110.).abs() < 1e-9);
  }

  #[test]
  fn painted_faces_lose_contrast_under_high_or_diffuse_light() {
    let low = lateral(0.8, 15., 1.);
    assert!(low > lateral(0.8, 70., 1.));
    assert_eq!(low, -lateral(-0.8, 15., 1.));
    assert_eq!(lateral(0.8, 15., 0.5), low * 0.5);
    assert_eq!(lateral(0.8, 15., 0.), 0.);
    assert_eq!(lateral(0.8, -1., 1.), 0.);
  }

  #[test]
  fn shadow_edges_soften_until_the_next_crest() {
    let mut horizon = Horizon::new();
    assert_eq!(horizon.sweep(0.2, 0.1, 0.), 0.);
    let near = horizon.sweep(0.23, 0.1, 0.);
    let far = horizon.sweep(0.23, 0.1, 0.);
    assert!(near > far && far > 0.);
    assert_eq!(horizon.sweep(0.2, 0.1, 0.), 0.);
    assert_eq!(horizon.sweep(0.23, 0.1, 0.), near);
  }

  #[test]
  fn silver_keeps_snow_in_shadow_blue() {
    let mut snow = [[42., 58., 85.], [88., 112., 166.]];
    let original = snow;
    silver_snow(&mut snow, 0.);
    assert_eq!(snow, original);
    silver_snow(&mut snow, 1.);
    assert_eq!(snow[0], original[0]);
    assert!(snow[1][0] > original[1][0] && snow[1][2] > snow[1][0]);
  }

  #[test]
  fn lunar_exposure_tracks_the_face_and_phase() {
    let ridges: Vec<_> = (0..160).map(|i| [0.2 + i as f64 * 0.01; 5]).collect();
    let view = View::new(160, 90, Terrain::Alpine);
    let sample = |x, strength| {
      let moon = super::super::Moon {
        x,
        altitude: 20.,
        ..super::super::moon(0, 0., 0.)
      };
      Sunlight::moonlit(&ridges, None, &view, &moon, strength).light([100.; 3], 40, 0, 0., 0.)[0]
    };
    assert!(sample(0.75, 1.) > sample(0.25, 1.));
    assert!(sample(0.75, 1.) > sample(0.75, 0.5));
    assert_eq!(sample(0.75, 0.), 100.);
  }

  #[test]
  fn a_low_moon_casts_a_longer_shadow_away_from_the_light() {
    let mut ridges = [[0.55; 5]; 160];
    ridges[80][0] = 0.25;
    let view = View::new(160, 90, Terrain::Alpine);
    let sample = |x, altitude, col| {
      let moon = super::super::Moon {
        x,
        altitude,
        ..super::super::moon(0, 0., 0.)
      };
      Sunlight::moonlit(&ridges, None, &view, &moon, 1.).light([100.; 3], col, 0, 0., 0.)[0]
    };
    assert!(sample(0.2, 12., 110) < sample(0.2, 12., 50));
    assert!(sample(0.8, 12., 110) > sample(0.8, 12., 50));
    assert_eq!(sample(0.4, 70., 110), sample(0.4, 70., 50));
  }

  #[test]
  fn peak_shadows_reverse_and_shorten_as_sun_rises() {
    let mut ridges = vec![[0.5; 5]; 160];
    ridges[80][0] = 0.2;
    let sample = |alt, hour, x| {
      Sunlight::new(
        &ridges,
        None,
        90,
        &View::new(160, 90, Terrain::Alpine),
        alt,
        hour,
        1.,
      )
      .light([100.; 3], x, 0, 0., 0.)[0]
    };
    assert!(sample(10., -1., 95) < sample(10., -1., 65));
    assert!(sample(10., 1., 95) > sample(10., 1., 65));
    assert_eq!(sample(70., -1., 95), 100.);
  }

  #[test]
  fn twilight_warms_exposed_snow_and_fades_under_clouds() {
    let sample = |alt, direct, depth, snow| {
      Sunlight::new(
        &[[0.2; 5]; 16],
        None,
        9,
        &View::new(16, 9, Terrain::Alpine),
        alt,
        -1.,
        direct,
      )
      .light([80.; 3], 4, 0, depth, snow)
    };
    let warm = sample(-1., 1., 0., 1.);
    assert!(warm[0] > warm[1] && warm[1] > warm[2]);
    assert!(warm[0] > sample(-1., 0.2, 0., 1.)[0]);
    assert_eq!(sample(-6., 1., 0., 1.), [80.; 3]);
    assert_eq!(sample(-1., 1., 0.2, 1.), [80.; 3]);
    assert_eq!(sample(-1., 1., 0., 0.), [80.; 3]);
  }
}
