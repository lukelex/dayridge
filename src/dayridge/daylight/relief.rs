//! Material and light on the five terrain profiles. A row samples either
//! the landscape or its reflection; only the water displacement differs.
use super::{mix, season::Season, smooth, texture_line, Color, Terrain};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Material {
  Crag,
  Forest,
  Grass,
  Lavender,
  Terrace,
  Street,
  Gypsum,
  Sandstone,
  Basalt,
  Ice,
  Scree,
  CliffBase,
}
use Material::*;

impl Material {
  // Tint the shaded end of each palette before applying the sky haze.
  // Preserve the location's base colors, including seasonal foliage.
  fn shadow(self, [r, g, b]: Color) -> Color {
    match self {
      Forest | Grass | Lavender | Terrace => [0.92 * r, 0.97 * g, 1.05 * b],
      Crag | Scree | CliffBase | Basalt => [0.94 * r, g, 1.08 * b],
      Sandstone => [1.02 * r, 0.91 * g, 1.13 * b],
      Gypsum => [1.07 * r, 1.02 * g, 0.96 * b],
      Ice => [0.90 * r, 1.02 * g, 1.09 * b],
      Street => [r, g, b],
    }
  }
}

pub(super) type Palette = (Material, Color, Color);
pub(super) const ROCK: Palette = (Crag, [39., 54., 83.], [148., 156., 164.]);
pub(super) const WOODS: Palette = (Forest, [12., 37., 49.], [71., 115., 86.]);

struct Layer {
  kind: Material,
  shade: Color,
  light: Color,
  mist: f64,
}

pub(super) struct Relief {
  pub(super) ice_sun: (f64, f64),
  layers: [Layer; 5],
  sky: Color,
  snow: [Color; 2],
  snowline: f64,
  side: f64,
  summit: f64,
  spread: f64,
}

pub(super) fn scanline<'a>(
  view: &'a super::View,
  ridges: &'a [[f64; 5]],
  samples: f64,
  mut paint: impl FnMut(f64, usize, f64, &[f64; 5]) -> Color + 'a,
) -> impl FnMut(usize, usize, f64) -> Color + 'a {
  // Broad rock planes and foliage vary more slowly than the skyline.
  // Interpolate them along each contiguous face, retaining native-resolution
  // silhouette edges, lighting, snow cover and landmark masks. On reflected
  // rows, sample the displaced material between the wave crests. The ridge
  // boundary and glint still follow the wave at every pixel.
  let width = ridges.len();
  let stride = (width as f64 / (view.span * samples)).round().max(1.) as usize;
  let step = 1. / stride as f64;
  let mut end = 0;
  let mut layer = None;
  let mut left = [0.; 3];
  let mut right = [0.; 3];
  move |col, k, surface| {
    let mut sample = |i: usize| {
      paint(
        view.x(i as f64 / width as f64),
        k,
        surface,
        &ridges[i],
      )
    };
    if stride == 1 {
      return sample(col);
    }
    if layer != Some(k) || col > end {
      layer = Some(k);
      right = sample(col);
      end = col;
    }
    if col == end {
      left = right;
      end += stride;
      right = sample(end.min(width - 1));
      return left;
    }
    mix(right, left, (end - col) as f64 * step)
  }
}

impl Relief {
  pub(super) fn silver_snow(&mut self, strength: f64) {
    super::sunlight::silver_snow(&mut self.snow, strength);
  }

  pub(super) fn grade(&mut self, cover: f64) {
    for layer in &mut self.layers {
      layer.shade = super::clouds::grade(layer.shade, cover);
      layer.light = super::clouds::grade(layer.light, cover);
    }
    self.sky = super::clouds::grade(self.sky, cover);
    self.snow = self.snow.map(|c| super::clouds::grade(c, cover));
  }

  pub(super) fn new(
    terrain: Terrain,
    season: &Season,
    gain: Color,
    sky: Color,
    side: f64,
    gold: f64,
  ) -> Self {
    let lit = |c: Color| std::array::from_fn(|i| c[i] * gain[i]);
    // The near, shaded side of each ridge takes a little light from the sky.
    let layers = std::array::from_fn(|k| {
      let render = &terrain.landscape().render;
      let (kind, shade, light) = render.layers[k];
      let haze = render.haze_by_layer[k];
      let tint = |c, patch| {
        let c = lit(c);
        if matches!(kind, Forest | Grass) {
          season.foliage(c, 0.28 + 0.14 * k as f64, patch, gain)
        } else {
          c
        }
      };
      let shade = mix(kind.shadow(tint(shade, 0.18)), sky, haze);
      let mut light = mix(tint(light, 0.88), sky, haze);
      if kind == Crag {
        light = mix(light, [253., 142., 91.], gold * 0.63);
      }
      Layer {
        kind,
        shade,
        light,
        mist: [0.39, 0.32, 0.23, 0.14, 0.035][k],
      }
    });
    let (summit, spread) = terrain.landscape().render.folds;
    Self {
      ice_sun: (0., 0.),
      layers,
      sky,
      side,
      summit,
      spread,
      snowline: terrain.snowline() + season.snow_shift,
      snow: [
        lit(mix([133., 169., 222.], [158., 153., 214.], gold)),
        mix(lit([251., 250., 247.]), [255., 172., 116.], gold * 0.76),
      ],
    }
  }

  pub(super) fn snow(&self, y: f64) -> f64 {
    smooth((self.snowline - y) * 14.)
  }

  pub(super) fn row(&self, y: f64) -> impl FnMut(f64, usize, f64, &[f64; 5]) -> Color + '_ {
    let scale = 1. / (1. + self.spread * (y - 0.12)).max(0.52);
    let mut folds = texture_line(y * 8.);
    let mut facets = texture_line(y * 26.);
    let mut flecks = texture_line(y * 181.);
    let mut groves = texture_line(y * 34.);
    let mut canopy = texture_line(y * 177.);
    move |x, k, v, heights| {
      let depth = (v - heights[k]).max(0.);
      let layer = &self.layers[k];
      let u = x + 12.;
      let light = match layer.kind {
        Lavender => super::provence::rows(x, v, canopy(u * 310.), self.side),
        Terrace => super::banaue::paddy(x, v, k, self.side, canopy(u * 220.), folds(u * 7. + k as f64)),
        Street => super::kyoto::street(x, v, canopy(u * 150.)),
        Gypsum => super::white_sands::drift(x, k, depth, self.side),
        Sandstone => super::monument_valley::sandstone(x, v, depth, self.side, flecks(u * 219.)),
        Forest | Grass => {
          let wood = layer.kind == Forest;
          let crown = canopy(u * if wood { 346. } else { 138. });
          let mass = groves(u * if wood { 71. } else { 19. } + 0.29 * crown);
          let sun = smooth((mass + 0.41 * crown - 0.51) * 2.9);
          if wood {
            0.16 + 0.23 * sun + 0.13 * crown - 0.14 * smooth(depth * 9.)
          } else {
            0.32 + 0.22 * mass + 0.13 * sun + 0.07 * crown
          }
        }
        Basalt => {
          let pos = u * 64. + 0.048 * facets(u * 74.);
          let face = pos.fract();
          let edge = smooth(face * 11.) * smooth((1. - face) * 13.);
          edge
            * (0.14 + 0.52 * smooth((face - 0.44) * 21.) + self.side * (face - 0.5) * 0.54)
            * (0.53 + 0.47 * smooth(1. - depth * 4.))
            + 0.24 * smooth(1. - depth * 95.)
        }
        Ice => {
          // Turquoise cavities under a white cap. Local tilt and fracture
          // widths vary across the shelf; only deep cracks reach the water.
          let tilt = folds(u * 13.) - 0.5;
          let axis = u + (v - 0.57) * tilt * 0.65;
          let chip = flecks(axis * 256.);
          let seam = facets(axis * 81. + 0.27 * chip);
          let plane = groves(axis * 25. + seam * 0.34);
          let face = smooth((plane + tilt * self.side * 0.45 - 0.36) * 4.);
          let lip = smooth(1. - depth * (11. + 23. * plane) + seam * 0.3);
          let crack = smooth((0.28 - seam) * 6.);
          let light = (0.29 + 0.31 * face + 0.12 * seam + 0.36 * lip + 0.06 * chip
            - 0.19 * crack
            - 0.17 * smooth((v - 0.57) * 17.))
          .min(1.);
          let color = mix(layer.shade, layer.light, light);
          let color = super::jokulsarlon::transmit(color, self.ice_sun, x, depth, lip, seam);
          return mix(color, self.sky, layer.mist * smooth(depth * 4.7));
        }
        Crag | Scree | CliffBase => {
          // Splay erosion channels down the flanks. Narrow fractures interrupt
          // the larger rock faces and collect snow below the main snowline.
          let radial = (x - self.summit) * scale;
          let axis = radial + 12. + k as f64 * 0.131;
          let chip = flecks(axis * 390.) - 0.5;
          let crack = facets(axis * 139. + chip * 0.29) - 0.5;
          let face = folds(axis * 33. + 0.24 * crack + 0.08 * chip) - 0.5;
          let exposure = 0.42 + face * 1.04 + crack * 0.35 + chip * 0.09;
          let facing = self.side * (radial * 1.57 + 0.64 * face);
          let value = exposure + facing;
          let light =
            0.12 + 0.48 * smooth(value) + 0.36 * smooth((value - 0.51) * 13.) + chip * 0.08;
          let height = self.snowline - v + 0.19 * face + 0.136 * crack + 0.061 * chip;
          if height > -0.01 && self.snowline > 0. {
            let rock = mix(layer.shade, layer.light, light);
            let snow = mix(self.snow[0], self.snow[1], light);
            let cover = smooth(0.5 + height * 83.);
            let haze = layer.mist * smooth(depth * 4.7);
            return mix(mix(rock, self.sky, haze), snow, cover);
          }
          if layer.kind == Crag {
            light
          } else {
            let scree = 0.31 + 0.42 * light + chip * 0.14;
            // Only these slopes touch the wall behind them. Taper along
            // its foot and break up the edge with existing rock facets.
            if layer.kind == CliffBase && depth < 0.04 {
              let wall = heights[k] - heights[k.saturating_sub(1)];
              let contact = smooth((wall - 0.04) * 6.) * smooth(1. - depth * (32. + 12. * face));
              scree - 0.20 * contact
            } else {
              scree
            }
          }
        }
      };
      let c = mix(layer.shade, layer.light, light);
      mix(c, self.sky, layer.mist * smooth(depth * 4.7))
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Terrain::{Glacier, Lofoten};
  use super::*;

  #[test]
  fn shaded_materials_retain_distinct_colors() {
    let gray = [100.; 3];
    assert!(Gypsum.shadow(gray)[0] > Gypsum.shadow(gray)[2]);
    assert!(Ice.shadow(gray)[0] < Ice.shadow(gray)[2]);
    assert!(Sandstone.shadow(gray)[2] > Sandstone.shadow(gray)[1]);
    assert_eq!(Street.shadow(gray), gray);
    let season = Season::new(Lofoten, "").unwrap();
    let snow = |gold| Relief::new(Lofoten, &season, [1.; 3], gray, 0., gold).snow[0];
    assert!(snow(1.)[0] > snow(0.)[0]);
    assert!(snow(1.)[2] > snow(1.)[0]);
  }

  #[test]
  fn contact_shade_stays_at_the_foot_of_a_cliff() {
    let terrain = Terrain::MonumentValley;
    let season = Season::new(terrain, "").unwrap();
    let relief = Relief::new(terrain, &season, [1.; 3], [195.; 3], 0., 0.);
    let sample = |height, depth| {
      let heights = [0.5, 0.5, 0.6 - height, 0.6, 0.8];
      relief.row(0.6 + depth)(0.25, 3, 0.6 + depth, &heights)[0]
    };
    assert!(sample(0.3, 0.) < sample(0.01, 0.));
    assert_eq!(sample(0.3, 0.05), sample(0.01, 0.05));
    assert_eq!(sample(-0.1, 0.), sample(0.01, 0.));
  }

  #[test]
  fn lit_flanks_follow_the_sun_and_ice_has_a_bright_lip() {
    let season = Season::new(Lofoten, "").unwrap();
    let draw = |terrain, side| Relief::new(terrain, &season, [1.; 3], [195.; 3], side, 0.);
    let morning = draw(Lofoten, -1.);
    let evening = draw(Lofoten, 1.);
    let mut left = morning.row(0.42);
    let mut right = evening.row(0.42);
    let mut balance = [0., 0.];
    for i in 0..100 {
      let x = i as f64 / 100.;
      let heights = [0.32; 5];
      balance[i / 50] += left(x, 1, 0.42, &heights)[0] - right(x, 1, 0.42, &heights)[0];
    }
    assert!(balance[0] > 0. && balance[1] < 0.);
    let lagoon = draw(Glacier, 0.);
    let mut ice = lagoon.row(0.58);
    assert!(ice(0.62, 4, 0.58, &[0.579; 5])[0] > ice(0.62, 4, 0.58, &[0.5; 5])[0]);
  }
}
