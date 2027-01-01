//! Small scale cues around the waterline. Rasterize the occupied rectangle
//! once, then sample it in both the scene and the rippled reflection.
use super::{mix, noise, Color, Terrain, View};

pub(super) const INK: u8 = 1;
pub(super) const SLATE: u8 = 2;
pub(super) const RED: u8 = 3;
pub(super) const RUST: u8 = 4;
pub(super) const WHITE: u8 = 5;
pub(super) const LIGHT: u8 = 6;
pub(super) const WOOD: u8 = 7;
pub(super) const STRAW: u8 = 8;
pub(super) const PINE: u8 = 9;
pub(super) const LEAF: u8 = 10;
pub(super) const LIME: u8 = 11;
pub(super) const ROCK: u8 = 12;
pub(super) const SHALE: u8 = 13;
pub(super) const OCHRE: u8 = 14;
pub(super) const GOLD: u8 = 15;

pub(super) struct Shore {
  pub(super) winter: f64,
  pub(super) side: f64,
  gain: Color,
  pixels: Vec<u8>,
  palette: [Color; 16],
  scale: f64,
  shift: u32,
  width: usize,
  stride: usize,
  left: isize,
  // Extra drawing space on either side of the original view in panoramas.
  pub(super) margin: f64,
  bottom: f64,
}

pub(super) type Landmark = ((f64, f64, f64, f64), fn(&mut Shore));

pub(super) struct GroundShadow<'a> {
  art: &'a Shore,
  foot: f64,
  left: isize,
  width: usize,
  height: f64,
  dx: f64,
  dy: f64,
  strength: f64,
  acacia: bool,
}

impl<'a> GroundShadow<'a> {
  pub(super) fn new(
    terrain: Terrain, art: &'a Shore, view: &View, hour: f64, alt: f64, cover: f64,
  ) -> Option<Self> {
    if alt <= 0. || cover >= 0.88 {
      return None;
    }
    // Source rectangle in the original 1600×900 view, independent of
    // the landmark's backing buffer and the current crop.
    let (x, foot, width, height) = match terrain {
      Terrain::Serengeti => (205., 712., 530., 330.),
      Terrain::Provence => (880., 570., 245., 113.),
      Terrain::Dolomites => (186., 694., 390., 143.),
      _ => return None,
    };
    let reach = 1. / (0.60 + alt.to_radians().tan());
    Some(Self {
      art, foot, height,
      left: ((x - 1600. * view.left) * art.scale).round() as isize,
      width: (width * art.scale).ceil() as usize,
      dx: -hour.sin() * reach,
      dy: 0.06 + 0.22 * reach,
      strength: 0.54 * super::smooth(alt / 7.) * super::smooth(1. - cover / 0.88),
      acacia: terrain == Terrain::Serengeti,
    })
  }

  pub(super) fn paint(&self, line: &mut [u8], y: f64) {
    let h = (y * 900. - self.foot) / self.dy;
    if !(0. ..self.height).contains(&h) {
      return;
    }
    // Inverse-project a narrow strip of the silhouette. Nearby heights
    // soften gaps between branches without allocating another image.
    let offset = (h * self.dx * self.art.scale).round() as isize;
    let start = (self.left + offset).max(0) as usize;
    let end = (self.left + offset + self.width as isize).clamp(0, (line.len() / 3) as isize) as usize;
    if start >= end {
      return;
    }
    let spread = 1. + h * 0.024;
    let taps = [-spread, 0., spread].map(|dh| {
      let level = (h + dh).max(0.);
      let shift = (level * self.dx * self.art.scale).round() as isize;
      let row = ((self.art.bottom - self.foot + level) * self.art.scale) as usize;
      let begin = row * self.art.stride;
      let pixels = self.art.pixels.get(begin..begin + self.art.stride).unwrap_or_default();
      (self.art.left + shift, pixels)
    });
    for (i, rgb) in line[start * 3..end * 3].chunks_exact_mut(3).enumerate() {
      let col = start + i;
      let mut hits = 0;
      for (origin, pixels) in taps {
        let x = (col as isize - origin) as usize;
        let Some(pair) = pixels.get(x / 2) else { continue };
        let ink = (pair >> ((x & 1) * 4)) & 15;
        // The acacia can share its drawing with grasses at the trunk.
        if ink != 0 && (!self.acacia || matches!(ink, INK | PINE) || (h > 100. && ink == WOOD)) {
          hits += 1;
        }
      }
      // The lodge foundation extends downhill past the feet of the pines.
      if hits > 0 && (y * 900. > self.art.bottom || self.art.sample(col, y).is_none()) {
        let shade = self.strength * hits as f64 / 3.;
        for (channel, weight) in rgb.iter_mut().zip([1., 0.86, 0.57]) {
          *channel = (*channel as f64 * (1. - weight * shade) + 0.5) as u8;
        }
      }
    }
  }
}

impl Shore {
  pub(super) fn new(
    terrain: Terrain,
    view: &View,
    w: usize,
    gain: Color,
    daylight: f64,
    side: f64,
    winter: f64,
  ) -> Option<Self> {
    // Local coordinates in the original 1600×900 drawing; y rises from
    // the foot of the object. Keep the buffer independent of panorama width.
    let (bounds, draw) = terrain.landscape().render.landmark?;
    let (x, width, height, bottom) = bounds;
    let margin = match terrain {
      Terrain::Bagan | Terrain::Meteora => (800. * (view.span - 1.)).clamp(0., 1500.),
      Terrain::Santorini => (800. * (view.span - 1.)).clamp(0., 340.),
      _ => 0.,
    };
    let scale = w as f64 / (1600. * view.span);
    let left = ((x - margin - 1600. * view.left) * scale).round() as isize;
    // Full-width vegetation would otherwise take almost 3 MiB at 4K.
    // Keep at least the 1080p detail on 4K screens. GroundShadow uses
    // native column indices, so limit this to these two unprojected masks.
    let shift = u32::from(matches!(terrain, Terrain::Bagan | Terrain::Meteora)
      && scale >= 1.5 && (width + 2. * margin) * height * scale * scale > 3_000_000.);
    let scale = scale / (1 << shift) as f64;
    let width = ((width + 2. * margin) * scale).ceil() as usize;
    // The palette entries fit in four bits. Pack pairs on each row
    // to keep large village silhouettes below a MiB at 4K.
    let stride = width.div_ceil(2);
    let lit = |c: Color| std::array::from_fn(|i| c[i] * gain[i]);
    let mut s = Self {
      winter,
      side,
      gain,
      scale,
      shift,
      width,
      stride,
      left,
      margin,
      bottom,
      pixels: vec![0; stride * (height * scale).ceil() as usize],
      palette: [
        [0.; 3],
        lit([23., 32., 43.]),
        lit([62., 71., 77.]),
        lit([183., 54., 36.]).map(|v| v * (1. - side * 0.19)),
        lit([118., 39., 34.]).map(|v| v * (1. + side * 0.32)),
        lit([245., 228., 194.]),
        mix([251., 168., 72.], lit([41., 66., 75.]), daylight),
        lit([108., 83., 62.]),
        lit([207., 160., 92.]),
        lit([20., 49., 49.]),
        lit([48., 120., 64.]),
        lit([137., 185., 60.]),
        lit([90., 79., 86.]),
        lit([57., 56., 76.]),
        lit([182., 119., 68.]),
        lit([242., 180., 77.]),
      ],
    };
    draw(&mut s);
    // Apply once to the indexed paints, including each scene's custom inks.
    for ink in &mut s.palette[1..] {
      *ink = super::cel::pigment(*ink);
    }
    Some(s)
  }

  pub(super) fn cabins(s: &mut Self) {
    s.poly(
      &[
        (0., 7.),
        (52., 12.),
        (108., 10.),
        (142., 21.),
        (570., 23.),
        (654., 1.),
        (21., 0.),
      ],
      INK,
    );
    for (x, y, size) in [
      (129., 26., 0.63),
      (218., 31., 0.84),
      (412., 39., 0.68),
      (551., 30., 0.81),
      (32., 10., 0.75),
      (158., 9., 1.03),
      (256., 7., 1.24),
      (382., 8., 1.15),
      (529., 12., 0.86),
    ] {
      for i in 0..5 {
        s.rect(x + 21. * size * i as f64, 0., 3. * size, y, INK);
      }
      s.cabin(x, y, size);
    }
  }

  pub(super) fn castle(s: &mut Self) {
    // Kilchurn's roofless keep and broken curtain wall.
    s.poly(
      &[
        (18., 24.),
        (84., 36.),
        (164., 27.),
        (256., 23.),
        (299., 4.),
        (0., 0.),
      ],
      PINE,
    );
    s.poly(
      &[
        (61., 20.),
        (61., 93.),
        (66., 93.),
        (68., 108.),
        (76., 108.),
        (77., 97.),
        (109., 89.),
        (113., 99.),
        (122., 108.),
        (131., 91.),
        (132., 23.),
      ],
      SLATE,
    );
    s.poly(
      &[(61., 25.), (61., 91.), (76., 96.), (91., 89.), (91., 19.)],
      WOOD,
    );
    s.poly(
      &[
        (112., 21.),
        (114., 62.),
        (139., 55.),
        (151., 65.),
        (155., 54.),
        (186., 52.),
        (208., 81.),
        (235., 59.),
        (234., 20.),
      ],
      SLATE,
    );
    for x in [70., 85., 106., 119., 149., 182., 207., 222.] {
      s.rect(x, 36., 4., 12., INK);
      if x < 130. {
        s.rect(x, 67., 4., 9., INK);
      }
    }
  }

  pub(super) fn lodge(s: &mut Self) {
    for x in [59., 84., 104., 291., 349., 361.] {
      s.pine(x, 16., 58. + noise(x as u32) * 80.);
    }
    let lit = |c: Color| std::array::from_fn(|i| c[i] * s.gain[i]);
    // The refuge sits on the meadow, unlike Reine's cabins on pilings.
    s.palette[RED as usize] = lit([206., 179., 132.]);
    s.palette[RUST as usize] = lit([121., 84., 63.]);
    s.poly(
      &[
        (119., 5.),
        (152., 21.),
        (225., 20.),
        (266., 12.),
        (205., 6.),
      ],
      PINE,
    );
    s.cabin(146., 14., 0.94);
    s.rect(146., 9., 83., 5., SLATE);
  }

  pub(super) fn pines_left(s: &mut Self) {
    s.pines(false);
  }
  fn pines(&mut self, rising: bool) {
    let end = if rising { 516. } else { 431. };
    for i in 0..81 {
      let x = end * noise(211 + i);
      let slope = if rising { x / end } else { 1. - x / end };
      self.pine(x, 0., (26. + 180. * slope) * (0.21 + 0.79 * noise(814 + i)));
    }
  }

  pub(super) fn pines_right(s: &mut Self) {
    s.pines(true);
  }
  pub(super) fn boat(s: &mut Self) {
    s.poly(&[(5., 9.), (79., 9.), (64., 1.), (19., 1.)], INK);
    s.rect(45., 9., 1.5, 56., INK);
    s.poly(&[(14., 13.), (44., 59.), (44., 13.)], WHITE);
    s.poly(&[(49., 13.), (49., 52.), (71., 13.)], WHITE);
  }

  pub(super) fn ship(s: &mut Self) {
    s.poly(&[(1., 9.), (91., 9.), (82., 1.), (16., 1.)], INK);
    s.rect(12., 9., 67., 13., WHITE);
    s.rect(28., 22., 42., 6., WHITE);
    s.rect(40., 28., 9., 9., RED);
    for i in 0..10 {
      s.rect(16. + 6. * i as f64, 14., 4., 4., LIGHT);
    }
  }

  pub(super) fn sample(&self, col: usize, y: f64) -> Option<Color> {
    let x = ((col as isize - self.left) as usize) >> self.shift;
    if x >= self.width || y * 900. > self.bottom {
      return None;
    }
    let row = ((self.bottom - y * 900.) * self.scale) as usize;
    let pair = *self.pixels.get(row * self.stride + x / 2)?;
    let ink = (pair >> ((x & 1) * 4)) & 15;
    (ink != 0).then(|| self.palette[ink as usize])
  }

  pub(super) fn tint(&mut self, index: u8, rgb: Color, emission: f64) {
    self.palette[index as usize] = std::array::from_fn(|i| rgb[i] * self.gain[i].max(emission));
  }

  // Overlapping lobes keep the outline irregular. Move the highlights
  // independently of the silhouette as the light crosses the canopy.
  pub(super) fn grove(&mut self, x: f64, y: f64, r: f64, inks: [u8; 3]) {
    let seed = x.abs() as u32 * 47 + y.abs() as u32;
    for i in 0..6 {
      let a = (i as f64 - 2.5) * 0.36;
      let u = x + r * a;
      let v = y + r * (0.46 - 0.41 * a * a + 0.25 * noise(seed + i));
      let w = r * (0.32 + 0.29 * noise(seed + i + 18));
      let p = |dx: f64, dy: f64| (u + dx * w, v + dy * w);
      self.poly(&[p(-1., 0.), p(-0.71, 0.64), p(-0.2, 0.86), p(0.56, 0.71),
        p(1., 0.15), p(0.75, -0.56), p(-0.37, -0.82), p(-0.9, -0.48)], inks[0]);
      let d = self.side * 0.43;
      self.poly(&[p(-0.98, 0.), p(-0.71, 0.64), p(-0.2, 0.86), p(0.56, 0.71),
        p(0.92, 0.25), p(d + 0.23, 0.33), p(d, -0.05), p(d - 0.32, 0.14)], inks[1]);
      if i != 1 && i != 4 {
        self.poly(&[p(-0.71, 0.64), p(-0.2, 0.86), p(0.56, 0.71), p(d, 0.42), p(d - 0.24, 0.54)], inks[2]);
      }
    }
  }

  pub(super) fn cabin(&mut self, x: f64, y: f64, r: f64) {
    let p = |a: f64, b: f64| (x + a * r, y + b * r);
    self.rect(x, y, 88. * r, 33. * r, RUST);
    self.poly(
      &[p(0., 0.), p(0., 33.), p(19., 54.), p(39., 33.), p(39., 0.)],
      RED,
    );
    self.poly(&[p(19., 54.), p(68., 54.), p(93., 31.), p(38., 31.)], INK);
    self.poly(
      &[
        p(-3., 31.),
        p(19., 56.),
        p(43., 31.),
        p(39., 30.),
        p(19., 51.),
        p(0., 30.),
      ],
      WHITE,
    );
    self.rect(x + 15. * r, y, 10. * r, 21. * r, INK);
    for a in [4., 28., 47., 61., 76.] {
      self.rect(x + a * r, y + 12. * r, 7. * r, 10. * r, WHITE);
      self.rect(x + (a + 1.2) * r, y + 13.2 * r, 4.6 * r, 7.6 * r, LIGHT);
    }
    self.rect(x + 56. * r, y + 46. * r, 6. * r, 14. * r, SLATE);
  }

  // Keep bridge cables and roof trim equally thick at every slope.
  pub(super) fn line(&mut self, (x, y): (f64, f64), (u, v): (f64, f64), width: f64, ink: u8) {
    let scale = width * 0.5 / (u - x).hypot(v - y).max(0.001);
    let (a, b) = ((y - v) * scale, (u - x) * scale);
    self.poly(&[(x + a, y + b), (u + a, v + b), (u - a, v - b), (x - a, y - b)], ink);
  }

  pub(super) fn pine(&mut self, x: f64, y: f64, h: f64) {
    self.rect(x - h * 0.01, y, h * 0.02, h * 0.97, INK);
    for i in 0..13 {
      let a = i as f64 / 13.;
      let tip = y + h * (1. - 0.78 * a);
      let width = h * (0.025 + 0.102 * a);
      let limb = tip - h * (0.12 + 0.08 * a);
      let lean = (noise(x as u32 + i) - 0.5) * width;
      self.poly(
        &[
          (x - width + lean, limb),
          (x, tip),
          (x + width + lean, limb + h * 0.022),
          (x, limb + h * 0.045),
        ],
        PINE,
      );
    }
  }

  fn span(&mut self, row: usize, a: f64, b: f64, ink: u8) {
    let start = (((a + self.margin) * self.scale).round() as usize).min(self.width);
    let end = (((b + self.margin) * self.scale).round() as usize).min(self.width);
    if start >= end {
      return;
    }
    let line = &mut self.pixels[row * self.stride..][..self.stride];
    if start % 2 != 0 {
      line[start / 2] = (line[start / 2] & 0x0f) | (ink << 4);
    }
    line[start.div_ceil(2)..end / 2].fill(ink | (ink << 4));
    if end % 2 != 0 {
      line[end / 2] = (line[end / 2] & 0xf0) | ink;
    }
  }

  pub(super) fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, ink: u8) {
    let end = (((y + h) * self.scale).round() as usize).min(self.pixels.len() / self.stride);
    for row in (y * self.scale).round() as usize..end {
      self.span(row, x, x + w, ink);
    }
  }

  // Pair intersections so gaps between gables and branches stay open.
  pub(super) fn poly(&mut self, points: &[(f64, f64)], ink: u8) {
    let low = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let high = points.iter().map(|p| p.1).fold(0., f64::max);
    let end = ((high * self.scale).ceil() as usize).min(self.pixels.len() / self.stride);
    for row in (low * self.scale) as usize..end {
      let y = (row as f64 + 0.5) / self.scale;
      let mut crossings = [0.; 16];
      let mut count = 0;
      let mut prev = points[points.len() - 1];
      for &(x1, y1) in points {
        let (x0, y0) = prev;
        if (y0 > y) != (y1 > y) {
          let x = x0 + (x1 - x0) * (y - y0) / (y1 - y0);
          crossings[count] = x;
          count += 1;
        }
        prev = (x1, y1);
      }
      crossings[..count].sort_unstable_by(f64::total_cmp);
      for span in crossings[..count].chunks_exact(2) {
        self.span(row, span[0], span[1], ink);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Terrain::Lofoten;
  use super::*;
  #[test]
  fn partial_pairs_keep_the_adjacent_ink() {
    let view = View::new(1600, 900, Lofoten);
    let mut s = Shore::new(Lofoten, &view, 1600, [1.; 3], 1., 0., 0.).unwrap();
    s.span(0, 0., 8., PINE);
    s.span(0, 1., 5., RED);
    s.span(0, 2., 3., WHITE);
    for (x, ink) in [PINE, RED, WHITE, RED, RED, PINE].into_iter().enumerate() {
      assert_eq!(s.sample(883 + x, 0.69), Some(s.palette[ink as usize]));
    }
  }
  #[test]
  fn tree_shadows_reverse_and_fade_without_moving_the_tree() {
    for terrain in [Terrain::Serengeti, Terrain::Provence, Terrain::Dolomites] {
      let view = View::new(1600, 900, terrain);
      let art = Shore::new(terrain, &view, 1600, [1.; 3], 1., 0., 0.).unwrap();
      let cast = |hour, alt, cover| GroundShadow::new(terrain, &art, &view, hour, alt, cover);
      assert!(cast(0., -1., 0.).is_none());
      assert!(cast(0., 30., 0.88).is_none());
      let east = cast(-1., 25., 0.).unwrap();
      let west = cast(1., 25., 0.).unwrap();
      assert!(east.dy > cast(0., 70., 0.).unwrap().dy);
      assert!(east.strength > cast(-1., 25., 0.38).unwrap().strength);
      let center = |shadow: &GroundShadow| {
        let mut line = vec![255; 1600 * 3];
        shadow.paint(&mut line, (shadow.foot + shadow.height * 0.63 * shadow.dy) / 900.);
        line.iter().position(|&v| v < 255).unwrap()
      };
      assert!(center(&east) > center(&west));
    }
  }

  #[test]
  fn landmark_stays_on_the_same_bank_when_the_camera_widens() {
    for width in [1600, 3200] {
      let view = View::new(width, 900, Lofoten);
      let houses = Shore::new(Lofoten, &view, width as usize, [1.; 3], 1., 0., 0.).unwrap();
      // Timber between the first window and the door.
      let x = 883 + 256 + 16 + (width as usize - 1600) / 2;
      assert_eq!(houses.sample(x, 0.66), Some(houses.palette[RED as usize]));
      assert_eq!(houses.sample(x, 0.5), None);
      assert_eq!(houses.sample(0, 0.66), None);
    }
  }
}
