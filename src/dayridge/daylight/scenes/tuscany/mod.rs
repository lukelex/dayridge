//! Val d'Orcia from the road to La Foce. The switchbacks, trees and
//! farm are laid out in the same 1600 × 900 landscape coordinates.
pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:tuscany",
  base: [138., 126., 54.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Cropland,
    painter: super::Painter::Farmland,
    ..super::Render::DEFAULT
  },
  artwork: None,
};

use super::{mix, season::Season, smooth, texture, texture_line, Color};

fn crest(x: f64) -> f64 {
  478. + 177. * smooth(((x - 1020.).abs() - 56.) / 680.)
    - 104. * smooth(1. - (x + 306.).abs() / 564.)
    - 111. * smooth(1. - (x - 2240.).abs() / 590.)
}

// Centre, foot, height and half spread. Leave gaps where the road turns
// towards us. The close trees stand downhill of the bends.
const CYPRESSES: &[(f64, f64, f64, f64)] = &[
  (496., 624., 92., 11.),
  (521., 616., 71., 8.),
  (593., 585., 80., 9.),
  (653., 566., 64., 7.),
  (718., 547., 79., 8.),
  (757., 538., 55., 6.),
  (833., 518., 69., 7.),
  (861., 508., 83., 10.),
  (889., 500., 66., 7.),
  (920., 495., 96., 10.),
  (1107., 490., 105., 11.),
  (1129., 493., 81., 8.),
  (1162., 499., 118., 13.),
  (1196., 508., 70., 9.),
  (1217., 509., 84., 8.),
  (559., 655., 95., 10.),
  (677., 677., 89., 11.),
  (790., 697., 108., 12.),
  (965., 722., 114., 14.),
  (1050., 739., 97., 12.),
  (1257., 691., 118., 14.),
  (1296., 699., 149., 18.),
];

// The small grove on the far side of the valley is entirely below its
// ridgeline. Its foothold is the top of the distant hedgerow.
const GROVE: &[(f64, f64, f64)] = &[
  (259., 29., 3.),
  (268., 39., 4.),
  (277., 32., 4.),
  (285., 42., 4.),
  (293., 36., 3.),
  (309., 36., 4.),
  (318., 42., 4.),
  (326., 31., 3.),
  (339., 35., 3.),
];

fn tip(dx: f64, foot: f64, height: f64) -> f64 {
  foot - height * (1. - 0.25 * dx.abs() - 0.49 * dx * dx)
}

// The taller central colombaia rises behind the two lower wings.
// Left edge, corner, right edge, eaves, roof rise and foundation.
const FARM: &[(f64, f64, f64, f64, f64, f64)] = &[
  (981., 1015., 1034., 411., 10., 480.),
  (1030., 1070., 1093., 454., 10., 484.),
  (951., 1036., 1060., 440., 13., 485.),
  (938., 966., 981., 460., 8., 488.),
];

fn roof(x: f64, left: f64, right: f64, eaves: f64, rise: f64) -> f64 {
  eaves - rise.min(0.78 * (x - left).min(right - x))
}

pub(super) fn ridges(x: f64) -> [f64; 5] {
  let u = x + 12.;
  let hills =
    |k| 31. * (texture(u * 9., k) - 0.5) + 8. * texture(u * 39., k) + 3. * texture(u * 169., k);
  let x = x * 1600.;
  let mut farm = crest(x);
  for &(cx, foot, h, r) in CYPRESSES {
    let dx = (x - cx) / r;
    if (-1. ..1.).contains(&dx) {
      farm = farm.min(tip(dx, foot, h));
    }
  }
  for &(left, _, right, eaves, rise, _) in FARM {
    if (left..right).contains(&x) {
      farm = farm.min(roof(x, left, right, eaves, rise));
    }
  }
  [
    344. - 81. * smooth(1. - (x - 319.).abs() / 563.) + 32. * (x / 524.).sin() + hills(0.),
    419. + 23. * ((x - 101.) / 142.).sin() + hills(1.) - 5. * texture(u * 466., 1.),
    498. - 43. * ((x + 267.) / 270.).sin() + 17. * (x / 76.).sin() + hills(2.) * 0.29
      - 10. * texture(u * 191., 2.) * texture(u * 526., 2.),
    farm,
    712. + 121. * smooth((x - 115.) / 768.) - 134. * smooth((x - 891.) / 704.)
      + 46. * (x / 213. + 2.6).sin(),
  ]
  .map(|v| v / 900.)
}

// Project the lane's width onto the scanline. Across the slope a single
// row cuts a longer strip of gravel than at the apex of a hairpin.
fn road(y: f64) -> (f64, f64) {
  let (start, a, end, b) = if y < 620. {
    (485., 993., 620., 550.)
  } else if y < 737. {
    (620., 550., 737., 1137.)
  } else {
    (737., 1137., 910., 220.)
  };
  let t = ((y - start) / (end - start)).clamp(0., 1.);
  let slope = (b - a) * 6. * t * (1. - t) / (end - start);
  let radius = 6. + 0.048 * (y - 485.);
  (
    a + (b - a) * smooth(t),
    radius * (1. + 0.108 * slope * slope).sqrt(),
  )
}

type Paint = [Color; 2];

#[derive(Clone, Copy)]
pub(super) struct Shadow {
  dx: f64,
  dy: f64,
  strength: f64,
}

impl Shadow {
  pub(super) fn new(side: f64, altitude: f64, direct: f64) -> Self {
    // Ground recedes vertically in the painting. Compress that axis and
    // cap grazing rays so the shadow stays on the cypresses' hillside.
    let reach = 1. / (0.64 + altitude.clamp(0., 89.).to_radians().tan());
    let strength = direct * smooth(altitude / 6.);
    let cast = reach * smooth(strength / 0.08);
    Self {
      dx: -side * cast,
      dy: 0.035 + 0.19 * cast,
      strength,
    }
  }
}

pub(super) struct Scene {
  shadow: Shadow,
  occlusion: bool,
  side: f64,
  horizon: Color,
  mountains: [Color; 2],
  fields: [Paint; 4],
  cypress: Paint,
  hedge: Paint,
  gravel: Paint,
  plaster: Paint,
  tile: Paint,
  window: Color,
  tree: [u8; 1600],
}

impl Scene {
  pub(super) fn new(
    season: &Season, gain: Color, horizon: Color, side: f64, shadow: Shadow, occlusion: bool,
  ) -> Self {
    let lit = |c: Color| {
      let ink = super::cel::pigment(c);
      std::array::from_fn(|i| ink[i] * gain[i])
    };
    let crop = |shade, sun, amount| {
      [
        season.foliage(lit(shade), amount, 0.21, gain),
        season.foliage(lit(sun), amount, 1., gain),
      ]
    };
    let mut tree = [0; 1600];
    // The cypress crowns don't overlap. Index their full horizontal spans
    // once, then check the taper at the actual subpixel coordinate.
    for (i, &(cx, _, _, r)) in CYPRESSES.iter().enumerate() {
      tree[(cx - r) as usize..(cx + r) as usize].fill(i as u8 + 1);
    }
    Self {
      shadow,
      occlusion,
      side,
      horizon,
      mountains: [
        mix(lit([75., 100., 151.]), horizon, 0.46),
        mix(lit([53., 90., 108.]), horizon, 0.26),
      ],
      fields: [
        crop([58., 91., 78.], [201., 204., 99.], 0.72),
        crop([117., 96., 71.], [249., 209., 106.], 0.55),
        crop([31., 72., 64.], [155., 173., 62.], 0.52),
        crop([93., 75., 65.], [208., 145., 77.], 0.33),
      ],
      cypress: [lit([16., 40., 43.]), lit([80., 105., 53.])],
      hedge: crop([26., 58., 51.], [120., 142., 63.], 0.44),
      gravel: [lit([151., 123., 89.]), lit([255., 231., 181.])],
      plaster: [lit([153., 102., 68.]), lit([255., 214., 146.])],
      tile: [lit([109., 52., 42.]), lit([218., 99., 51.])],
      window: mix(
        [255., 174., 76.],
        lit([48., 54., 51.]),
        smooth((gain[0] - 0.37) * 2.),
      ),
      tree,
    }
  }

  fn farmhouse(&self, x: f64, y: f64) -> Option<Color> {
    for &(left, corner, right, eaves, rise, base) in FARM.iter().rev() {
      if !(left..right).contains(&x) || y >= base {
        continue;
      }
      let top = roof(x, left, right, eaves, rise);
      if y < top {
        continue;
      }
      let east = x > corner;
      let light = if east {
        0.27 + self.side * 0.51
      } else {
        0.81 - self.side * 0.29
      };
      if y < eaves {
        let seam = ((x + 0.38 * y) * 0.36).fract();
        let hip = x > corner + 0.49 * (eaves - y);
        let sun = if hip { 0.3 + self.side * 0.36 } else { 0.72 };
        let ridge = if y - top < 1. { 0.18 } else { 0. };
        return Some(mix(self.tile[0], self.tile[1], sun + 0.2 * seam + ridge));
      }
      if y < eaves + 2. {
        return Some(self.tile[0].map(|v| v * 0.68));
      }
      let (a, width) = if east {
        (corner, right - corner)
      } else {
        (left, corner - left)
      };
      let n = (width / 17.).round();
      let bay = (x - a) * n / width;
      let dx = (bay.fract() - 0.5).abs();
      let dy = base - y;
      let arch = !east && bay.floor() == (n * 0.5).floor() && dy < 12. + 6. * (1. - 10. * dx * dx);
      let floor = if base - eaves > 34. && dy < 21. {
        10. - dy
      } else {
        y - eaves - 10.
      };
      let window = floor.abs() < 4.4;
      if arch && dx < 0.31 {
        return Some(self.cypress[0]);
      }
      if window && dx < 0.17 {
        return Some(if (bay.floor() + left) % 3. == 0. {
          self.window.map(|v| {
            if dx < 0.024 || floor.abs() < 0.41 {
              v * 0.59
            } else {
              v
            }
          })
        } else {
          self.cypress[0]
        });
      }
      if dx < 0.27 {
        if window {
          return Some(self.hedge[0]);
        }
        if (4.4..5.5).contains(&floor) {
          return Some(self.plaster[1]);
        }
      }
      let stone = texture(x * 0.18, y * 0.42);
      let shade = if dy < 3. || y - eaves < 4. { 0.73 } else { 1. };
      return Some(
        mix(self.plaster[0], self.plaster[1], light).map(|v| v * (shade + 0.12 * (stone - 0.5))),
      );
    }
    None
  }

  fn hedge(&self, y: f64) -> impl FnMut(f64, f64, f64, f64) -> Option<Color> + '_ {
    let mut leaves = texture_line(y * 0.38);
    let mut clumps = texture_line(y * 0.12);
    let mut crowns = texture_line(47.);
    move |x, bank, scale, light| {
      let above = -bank / scale;
      if !(-3. ..32.).contains(&above) {
        return None;
      }
      let u = x + 16000.;
      let tuft = clumps(u * 0.077);
      let leaf = leaves(u * 0.35);
      let height = 3. + 17. * crowns(u * 0.034) + 8. * tuft + leaf * 4.;
      if above > height {
        return None;
      }
      let rim = smooth((above + leaf * 8. - 4.) / height);
      Some(mix(
        self.hedge[0],
        self.hedge[1],
        rim * (0.28 + 0.53 * light + 0.29 * tuft),
      ))
    }
  }

  pub(super) fn row(&self, y: f64) -> impl FnMut(f64, usize, f64) -> Color + '_ {
    let y = y * 900.;
    let (lane, radius) = road(y);
    let mut shadows = [(0., 0., 0.); CYPRESSES.len() + FARM.len()];
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut count = 0;
    for &(cx, foot, h, r) in CYPRESSES {
      let t = (y - foot + 1.) / (h * self.shadow.dy);
      if (0. ..1.).contains(&t) {
        let center = cx + (y - foot).max(0.) * self.shadow.dx / self.shadow.dy;
        let width = r * (1. - t * t) * (0.65 + 2. * t).min(1.);
        let contact = 0.22 * smooth(1. - (y - foot).abs() / (0.035 * h));
        let opacity = contact + self.shadow.strength * (0.54 - 0.24 * t);
        shadows[count] = (center, width, opacity);
        left = left.min(center - width);
        right = right.max(center + width);
        count += 1;
      }
    }
    // The roofs and cypresses share a hillside. Merge overlapping spans
    // by maximum opacity below so the farmhouse wings cast one shadow.
    for &(west, _, east, eaves, rise, base) in FARM {
      let h = (y - base) / self.shadow.dy;
      if (0. ..base - eaves + rise).contains(&h) {
        let hip = smooth((h - (base - eaves)) / rise);
        let width = (east - west) * (0.5 - 0.21 * hip);
        let center = (west + east) * 0.5 + h * self.shadow.dx;
        shadows[count] = (center, width, self.shadow.strength * (0.48 - 0.12 * hip));
        left = left.min(center - width);
        right = right.max(center + width);
        count += 1;
      }
    }
    let mut hedge = self.hedge(y);
    let mut needles = texture_line(y * 0.57);
    let mut sprays = texture_line(y * 0.17);
    let mut stones = texture_line(y * 0.43);
    let mut spur_edge = texture_line(34.);
    let east_field = 1168. + 264. * smooth((y - 449.) / 350.);
    move |world, k, depth| {
      let x = world * 1600.;
      let u = x + 16000.;
      let d = depth * 900.;
      if k < 2 {
        // Pools of valley haze cut across the slopes, leaving a second
        // overlapping spur visible on the shoulder of Monte Amiata.
        let spur = y - 312. - 147. * smooth((x + 190.) / 985.);
        let spur = if k == 0 && spur.abs() < 9. {
          spur + 6. * (spur_edge(u * 0.038) - 0.5)
        } else {
          spur
        };
        let mist = if k == 0 && spur > 0. {
          0.08 + 0.43 * smooth(spur / 106.)
        } else if k == 0 {
          0.5 * smooth((y - 285. + d * 0.4) / 105.)
        } else {
          0.54 * smooth((y - 390. + d * 0.28) / 144.)
        };
        let light = 0.97 + 0.054 * self.side * ((x - 320.) / 300.).clamp(-1., 1.);
        return mix(self.mountains[k].map(|v| v * light), self.horizon, mist);
      }
      if k == 3 {
        if let Some(&id) = self.tree.get(x as usize).filter(|&&id| id != 0) {
          let (cx, foot, h, r) = CYPRESSES[id as usize - 1];
          let dx = (x - cx) / r;
          if y < foot && y >= tip(dx, foot, h) {
            let t = (foot - y) / h;
            let leaf = needles(x * 0.43);
            let bunch = sprays(x * 0.17);
            let light = 0.19 + t * 0.37 + self.side * dx * 0.55 + 0.64 * (bunch - 0.5);
            let c = mix(
              self.cypress[0],
              self.cypress[1],
              super::cel::bands(light) * (0.80 + 0.20 * leaf),
            );
            if y < crest(x) || dx.abs() < (0.14 + t * 3.4).min(0.88) + 0.18 * leaf {
              return if t < 0.046 { self.cypress[0] } else { c };
            }
          }
        }
        if (830. ..1224.).contains(&x) && !(979. ..1008.).contains(&x) && (462. ..536.).contains(&y)
        {
          let scale = 0.25 + 0.57 * smooth((x - 830.) / 69.) * smooth((1224. - x) / 91.);
          if let Some(c) = hedge(x, y - crest(x) - 14., scale, 0.93) {
            return c;
          }
        }
        if (938. ..1093.).contains(&x) && y < 488. {
          if let Some(c) = self.farmhouse(x, y) {
            return c;
          }
        }
      }
      // Different contours meet across the valley. The hedges follow
      // property boundaries, while the plough follows the slope.
      let (field, bank, face, roll, contour) = match k {
        2 => {
          let bank = y - 601.
            + 99. * smooth(1. - (x - 396.).abs() / 518.)
            + 54. * smooth(1. - (x - 1740.).abs() / 407.)
            + 64. * smooth(1. - (x + 620.).abs() / 392.);
          let cut = x + 1.37 * y;
          let field = if bank > 0. {
            2
          } else if (854. ..1265.).contains(&cut) || (2123. ..2415.).contains(&cut) {
            1
          } else {
            0
          };
          let roll = if bank > 0. {
            0.77 - bank / 165.
          } else {
            0.63 - (y - 450. + d * 0.13) / 231.
          };
          (field, bank, (x - 300.) / 256., roll, bank)
        }
        3 => {
          let bank = y - 771.
            + 89. * smooth(1. - (x - 225.).abs() / 800.)
            + 86. * smooth(1. - (x - 1691.).abs() / 695.);
          // Depth includes roofs and treetops. Recover the uninterrupted
          // surface underneath them for shading and contour lines.
          let rise = if (485. ..1315.).contains(&x) {
            y - crest(x)
          } else {
            d
          };
          let field = if bank > 0. {
            2
          } else if x > east_field {
            1
          } else {
            0
          };
          let slope = (x - 1010. + 0.4 * (y - 478.)) / 355.;
          let roll = if bank > 0. {
            0.56 - bank / 185.
          } else {
            0.82 - rise / 353.
          };
          (field, bank, slope, roll, rise)
        }
        _ => {
          let bank = y - 950.
            + 203. * smooth(1. - (x - 1711.).abs() / 1140.)
            + 142. * smooth(1. - (x + 486.).abs() / 910.);
          let field = if bank > 0. {
            3
          } else if x < 571. + 0.58 * (y - 795.) {
            1
          } else {
            2
          };
          let face = (x - 244.) / 342. - 3.92 * smooth((x - 549.) / 650.);
          (field, bank, face, 0.78 - d / 254., d)
        }
      };
      let slope = roll + self.side * face.clamp(-1., 1.) * 0.43;
      let light = 0.81 * super::cel::bands(slope) + 0.19 * smooth(slope);
      let [shade, sun] = self.fields[field];
      let mut c = mix(shade, sun, light);
      if field == 1 || field == 3 {
        let furrow = (u * 0.058 + contour * 0.061 + 0.00017 * contour * contour).fract();
        c = c.map(|v| v * (0.967 + 0.057 * furrow + 0.016 * (u * 0.009 + contour * 0.017).fract()));
      }
      if k == 2 && (-42. ..0.).contains(&bank) && (256. ..342.).contains(&x) {
        for &(cx, h, r) in GROVE {
          let dx = (x - cx) / r;
          if dx.abs() < 1. && bank > tip(dx, 0., h) {
            c = mix(
              self.cypress[0],
              self.cypress[1],
              0.34 + 0.34 * dx * self.side,
            );
            break;
          }
        }
      }
      let hedge_scale = [0., 0., 0.45, 0.78, 1.27][k];
      if k == 3 && y >= 485. && (x - lane).abs() < radius * 1.15 {
        let edge = ((x - lane) / radius).abs() + 0.11 * (stones(x * 0.44) - 0.5);
        let track = 0.17 * smooth(1. - (edge - 0.57).abs() * 4.);
        let chalk = mix(self.gravel[0], self.gravel[1], 0.41 + 0.42 * light + track);
        c = mix(chalk, c, smooth((edge - 0.88) * 6.));
      } else if let Some(bush) = hedge(x, bank, hedge_scale, light) {
        if k == 3 {
          return bush;
        }
        c = bush;
      } else if self.occlusion && (0. ..15. * hedge_scale).contains(&bank) {
        // The field immediately below the hedgerow sees less sky. Leave
        // the break where the lane crosses the hedge open to the light.
        let shade = 0.24 * smooth(1. - bank / (15. * hedge_scale));
        c = c.map(|v| v * (1. - shade));
      }
      if k == 2 {
        // Measure downhill from the curved hedge at the grove's feet.
        if (0. ..42. * self.shadow.dy).contains(&bank) && (180. ..415.).contains(&x) {
          let height = bank / self.shadow.dy;
          let source = x - height * self.shadow.dx;
          let mut shade = 0_f64;
          for &(cx, h, r) in GROVE {
            let edge = r * (1. - (height / h).powi(2)) - (source - cx).abs();
            shade = shade.max(smooth(edge / 2.));
          }
          c = c.map(|v| v * (1. - 0.48 * self.shadow.strength * shade));
        }
        c = mix(c, self.mountains[1], 0.25);
        c = mix(c, self.horizon, 0.21 + 0.12 * smooth(d / 142.));
      } else if k == 3 && x > left && x < right {
        let mut shade = 0_f64;
        for &(cx, r, opacity) in &shadows[..count] {
          let edge = r - (x - cx).abs();
          if edge > 0. {
            shade = shade.max(opacity * smooth(edge / (0.5 * r + 0.5)));
          }
        }
        if shade > 0. {
          c = [c[0] * (1. - shade), c[1] * (1. - 0.86 * shade), c[2] * (1. - 0.57 * shade)];
        }
      }
      c
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn scene(date: &str, side: f64) -> Scene {
    let season = Season::new(super::super::Terrain::Tuscany, date).unwrap();
    Scene::new(&season, [1.; 3], [220.; 3], side, Shadow::new(side, 30., 1.), false)
  }

  #[test]
  fn the_hedge_shelters_only_the_ground_at_its_foot() {
    let mut fields = scene("", 0.);
    let x = 225. / 1600.;
    let sample = |scene: &Scene, y: f64| {
      let y = y / 900.;
      scene.row(y)(x, 3, y - ridges(x)[3])
    };
    let foot = sample(&fields, 686.);
    let field = sample(&fields, 702.);
    fields.occlusion = true;
    assert!(sample(&fields, 686.)[1] < foot[1]);
    assert_eq!(sample(&fields, 702.), field);
  }

  #[test]
  fn cast_shadows_follow_light_and_keep_contact_in_cloud() {
    let morning = Shadow::new(-0.8, 15., 1.);
    let evening = Shadow::new(0.8, 15., 1.);
    let high = Shadow::new(-0.8, 70., 1.);
    let hazy = Shadow::new(-0.8, 15., 0.3);
    assert!(morning.dx > high.dx && morning.dy > high.dy);
    assert_eq!(morning.dx, -evening.dx);
    assert_eq!(morning.dx, hazy.dx);
    assert!(hazy.strength < morning.strength);

    let mut fields = scene("", 0.);
    let (cx, foot, h, _) = CYPRESSES[16];
    let mut sample = |shadow, x: f64, y: f64| {
      fields.shadow = shadow;
      let x = x / 1600.;
      let y = y / 900.;
      fields.row(y)(x, 3, y - ridges(x)[3])[0]
    };
    let cloud = Shadow::new(-0.8, 15., 0.);
    let x = cx + 0.5 * h * morning.dx;
    let y = foot + 0.5 * h * morning.dy;
    assert!(sample(morning, x, y) < sample(cloud, x, y));
    assert_eq!(sample(evening, x, y), sample(cloud, x, y));
    assert!(sample(cloud, cx, foot) < sample(cloud, cx, foot + 4.));
    // The path through the hedge exposes the shadow below the west wing.
    assert!(sample(morning, 996., 490.) < sample(cloud, 996., 490.));
  }

  #[test]
  fn cypress_columns_cover_their_silhouettes() {
    let scene = scene("", 0.);
    for (i, &(cx, foot, h, r)) in CYPRESSES.iter().enumerate() {
      for col in (cx - r) as usize..(cx + r) as usize {
        assert_eq!(scene.tree[col] as usize, i + 1);
      }
      let x = cx / 1600.;
      let top = ridges(x)[3];
      let y = (foot - 0.7 * h) / 900.;
      assert!(top <= y);
      assert!(scene.row(y)(x, 3, y - top)[0] <= scene.cypress[1][0]);
    }
  }

  #[test]
  fn lane_stays_on_the_hill_until_the_foreground_hides_it() {
    for y in 485..800 {
      let y = y as f64;
      let (x, width) = road(y);
      for edge in [x - width, x + width] {
        assert!(crest(edge) <= y);
        assert!(y / 900. < ridges(edge / 1600.)[4]);
      }
    }
    assert!(ridges(road(850.).0 / 1600.)[4] < 850. / 900.);
  }

  #[test]
  fn slopes_trade_light_and_wheat_ripens() {
    let sample = |scene: &Scene, x: f64| {
      let y = 615. / 900.;
      let x = x / 1600.;
      scene.row(y)(x, 3, y - ridges(x)[3])
    };
    let west = scene("", -1.);
    let east = scene("", 1.);
    assert!(sample(&west, 722.)[0] > sample(&east, 722.)[0]);
    assert!(sample(&west, 1390.)[0] < sample(&east, 1390.)[0]);
    let spring = sample(&scene("2026-04-11", 0.), 1390.);
    let summer = sample(&scene("2026-07-20", 0.), 1390.);
    assert!(summer[0] - summer[1] > spring[0] - spring[1]);
  }
}
