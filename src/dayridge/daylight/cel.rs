//! Cel lighting and the common sky, drawn straight into the RGB output.
use super::{ink::Canvas, season::Season, *};

pub(super) fn rgb(hex: u32) -> Color {
  [16, 8, 0].map(|s| ((hex >> s) & 255) as f64)
}

// Three paint values with narrow transitions to keep moving light continuous.
// The input is a material's exposure, before distance haze and weather.
pub(super) fn bands(value: f64) -> f64 {
  0.09 + 0.41 * smooth((value - 0.27) * 14.) + 0.46 * smooth((value - 0.61) * 14.)
}

pub(super) fn pigment([r, g, b]: Color) -> Color {
  let mid = 0.25 * r + 0.65 * g + 0.1 * b;
  [r, g, b].map(|v| (v + 0.31 * (v - mid)).clamp(6., 255.))
}

// Add radiance measured in multiples of display white. Approximate linear
// light with gamma 2 and compress (base + extra) / (1 + extra) back to SDR.
// This leaves unlit channels alone and needs no floating-point frame buffer.
#[inline]
pub(super) fn highlight(base: Color, radiance: Color, strength: f64) -> Color {
  std::array::from_fn(|i| {
    let extra = radiance[i] * strength;
    ((base[i] * base[i] + 65025. * extra) / (1. + extra)).sqrt()
  })
}

pub(super) struct SunTrail {
  gold: Color,
  cream: Color,
  sun: Option<Color>,
}

impl SunTrail {
  pub(super) fn new(light: &Light, flash: Color) -> Self {
    Self {
      gold: light.tone(0xffdb77, 0xffbb55, 0xff993e, 0xff993e),
      cream: mix(flash, [255., 249., 204.], 0.64),
      sun: light.enhanced_lighting.then(|| [1., 0.52, 0.16].map(|v| v * (1.6 + 2.4 * light.gold))),
    }
  }

  // dx is measured in local trail widths. Reuse the surface's own waves
  // so the painted edges move with the reflected shoreline.
  #[inline]
  pub(super) fn paint(&self, water: Color, power: f64, dx: f64, crest: f64, chop: f64, sheltered: bool) -> Color {
    let level = crest + 0.42 * chop - 0.19 * dx.abs() - if sheltered { 0.24 } else { 0. };
    let (paint, energy) = if level > 0.82 {
      (mix(water, self.cream, power * 0.96), 1.)
    } else if level > 0.63 {
      (mix(water, self.gold, power * 0.54), 0.25)
    } else {
      return water;
    };
    if sheltered {
      return paint;
    }
    self.sun.map_or(paint, |sun| highlight(paint, sun, power * energy))
  }
}

#[test]
fn sunlight_breaks_over_crests_and_thins_under_decks() {
  let trail = SunTrail { gold: [100.; 3], cream: [200.; 3], sun: Some([2.; 3]) };
  let sample = |dx, crest, shadow| trail.paint([0.; 3], 1., dx, crest, 0.5, shadow)[0];
  assert_eq!(sample(0., 0.1, false), 0.);
  assert!(sample(0., 0.7, false) > 192.);
  assert!(sample(-1., 0.7, false) > 54.);
  assert_eq!(sample(1., 0.7, true), 0.);
  assert_eq!(trail.paint([7.; 3], 0., 0., 1., 1., false), [7.; 3]);
  let standard = SunTrail { sun: None, ..trail };
  assert_eq!(standard.paint([0.; 3], 1., 0., 0.7, 0.5, false), [192.; 3]);
}

#[test]
fn highlights_preserve_white_and_approach_it_without_clipping() {
  let base = [255., 80., 20.];
  let sun = [1., 0.5, 0.];
  assert_eq!(highlight(base, sun, 0.), base);
  let soft = highlight(base, sun, 1.);
  let bright = highlight(base, sun, 8.);
  assert_eq!(bright[0], 255.);
  assert!(80. < soft[1] && soft[1] < bright[1] && bright[1] < 255.);
  assert_eq!(bright[2], 20.);
}

pub(super) struct Light {
  pub(super) day: f64,
  pub(super) gold: f64,
  pub(super) moon: f64,
  pub(super) side: f64,
  pub(super) cover: f64,
  pub(super) season: Season,
  pub(super) occlusion: bool,
  pub(super) enhanced_lighting: bool,
  pub(super) silver: f64,
  pub(super) settled: f64,
}

impl Light {
  pub(super) fn tone(&self, day: u32, dawn: u32, dusk: u32, night: u32) -> Color {
    let twilight = mix(rgb(dawn), rgb(dusk), smooth(0.5 + self.side));
    let dark = rgb(night).map(|v| v * (0.57 + 0.43 * self.moon));
    mix(mix(dark, rgb(day), self.day), twilight, self.gold)
  }

  // Reverse the warm key and cool fill on opposing facets as the sun crosses.
  pub(super) fn face(&self, hex: u32, normal: f64) -> Color {
    let mut c = rgb(hex);
    if c[1] > c[0] && c[1] > c[2] {
      c = self.season.foliage(c, 0.76, 0.7, [1.; 3]);
    }
    let facing = self.side * normal;
    let lit = [1., 0.96, 0.83].map(|v| v * facing.max(0.));
    let shade = [1., 0.8, 0.45].map(|v| v * (-facing).max(0.));
    let day = std::array::from_fn(|i| c[i] * (1. + 0.21 * lit[i] - 0.28 * shade[i]));
    let warm = [c[0] * 0.96 + c[1] * 0.19 + 28., c[1] * 0.55 + c[0] * 0.16 + 6., c[2] * 0.39 + 12.];
    let cool = [c[0] * 0.37 + 27., c[1] * 0.32 + 17., c[2] * 0.51 + 41.];
    let night = [c[0] * 0.14 + 4., c[1] * 0.27 + 9., c[2] * 0.47 + 22.]
      .map(|v| v * (0.48 + 0.52 * self.moon) * (1. + 0.75 * facing));
    let sunset = mix(cool, warm, (0.38 + facing * 0.8).clamp(0., 1.));
    mix(mix(night, day, self.day), sunset, self.gold)
  }

  pub(super) fn ice(&self, normal: f64) -> Color {
    let mut snow =
      [self.tone(0x83a7ed, 0x8162a3, 0x614f98, 0x4264ae), self.tone(0xfffef6, 0xffe3b2, 0xffba83, 0x9fcffb)];
    sunlight::silver_snow(&mut snow, self.silver);
    let facing = 0.55 - 0.22 * normal + 0.64 * normal * self.side;
    mix(snow[0], snow[1], smooth(facing * (1. - 0.65 * self.cover) + self.cover * 0.35))
  }
}

// Sweep from the sunward edge. In screen coordinates a ray descends as
// it travels inland; a higher peak resets the top of the cast shadow.
pub(super) fn sunlit_edges(p: &mut Canvas, bank: usize, sun_x: f64, alt: f64, direct: f64) {
  let strength = direct * smooth(alt / 6.) * smooth((32. - alt) / 16.);
  if strength <= 0. {
    return;
  }
  let from_left = sun_x < p.width as f64 * 0.5;
  let slope = alt.to_radians().tan();
  let span = (6. * p.scale).round().max(1.) as usize;
  let mut shadow = bank as f64;
  for i in 0..p.width {
    let x = if from_left { i } else { p.width - 1 - i };
    let top = p.skyline[x];
    shadow = (shadow + slope).min(top as f64);
    if top == 0 || top >= bank || top as f64 > shadow || i < span {
      continue;
    }
    let neighbor = if from_left { x - span } else { x + span };
    let rise = p.skyline[neighbor].min(bank).saturating_sub(top) as f64 / span as f64;
    let facing = smooth(rise * 1.6);
    if facing == 0. {
      continue;
    }
    let distance = (x as f64 - sun_x).abs() / p.height as f64;
    let light = strength * facing * (0.42 + 0.58 * smooth(1. - distance));
    let width = p.scale * (1.5 + 2.5 * facing);
    for y in top..bank.min(top + width.ceil() as usize) {
      let depth = (y - top) as f64 / width;
      let (color, weight) = if depth < 0.36 {
        ([255., 236., 161.], 0.92)
      } else {
        ([255., 158., 61.], 0.55)
      };
      let offset = (y * p.width + x) * 3;
      let pixel = &mut p.data[offset..offset + 3];
      for (channel, tint) in pixel.iter_mut().zip(color) {
        let base = *channel as f64;
        *channel = (base + (tint - base).max(0.) * weight * light + 0.5) as u8;
      }
    }
  }
}

// These scenes use drawn silhouettes. Paint the distant layers first,
// then reflect them before adding boats and the frame-relative foreground.
pub(super) fn coast(
  p: &mut Canvas,
  terrain: Terrain,
  r: &Request,
  l: &Light,
  view: &View,
  bank: usize,
  center: (f64, f64),
  alt: f64,
  power: f64,
  open: f64,
  ambient: &Ambient,
  shadow: Option<&clouds::Shadow>,
  inversion: f64,
  bow: f64,
) {
  p.record = true;
  if terrain == Terrain::Meteora {
    meteora::draw(p, l);
  } else if terrain == Terrain::Fuji {
    fuji::draw(p, l, r.pack.map_or(l.settled, |pack| pack.sheltered), inversion);
  } else {
    bora_bora::draw(p, l);
  }
  p.record = false;
  let exposed = p.transmission(center);
  let visibility = open * exposed;
  p.draw(bank);
  sunlit_edges(p, bank, center.0, alt, power * open);
  let direct = 1. - l.cover;
  let w = p.width;
  let h = p.height as f64;
  let sun_x = center.0 / w as f64;
  let diamond = if terrain == Terrain::Fuji && alt > 0. {
    fuji::diamond(view.x(sun_x), exposed, direct) * open
  } else {
    0.
  };
  let pillar = sun_pillar(r, alt, direct) * visibility;
  let damp = r.damp.max(r.pack.map_or(0., |pack| pack.wet));
  if shadow.is_some() || diamond > 0. || pillar > 0. || damp > 0. || r.mist > 0. || bow > 0. {
    let stride = w * 3;
    let air = l.tone(0xdaf4fa, 0xffb196, 0xee949e, 0x73a2c5);
    render_rows(&mut p.data[..stride * bank], stride, |start, band| {
      for (i, line) in band.chunks_exact_mut(stride).enumerate() {
        let row = start + i;
        let y = row as f64 / h;
        let rise = center.1 / h - y;
        let shaft = pillar * smooth(rise / 0.05) * smooth(1. - rise / 0.26);
        let mut shade = shadow.map(|s| s.row(view.y(y), view.span, w));
        let mist = r.mist * smooth(1. - (view.y(y) - terrain.shore() + 0.04).abs() * 8.);
        let mut wisps = texture_line(y * 26.);
        for (j, pix) in line.chunks_exact_mut(3).enumerate() {
          let mut c = std::array::from_fn(|k| pix[k] as f64);
          if row >= p.skyline[j] {
            let s = shade.as_mut().map_or(0., |f| f(j));
            c = c.map(|v| v * (1. - s - 0.18 * damp));
            if mist > 0. {
              c = mix(c, air, mist * (0.6 + 0.4 * wisps((j as f64 / w as f64 + ambient.mist) * 9.)));
            }
          } else {
            let dx = (j as f64 - center.0) / h;
            if diamond > 0. {
              c = fuji::flare(c, dx, rise, diamond);
            }
            if shaft > 0. {
              c = mix(c, rgb(0xffd391), shaft * smooth(1. - dx.abs() / 0.045));
            }
            if bow > 0. {
              let dy = 1. - 0.43 / view.height + alt * 0.011 - y;
              c = rainbow(c, (j as f64 + center.0 - w as f64) / h, dy, bow);
            }
          }
          pix.copy_from_slice(&c.map(|v| (v + 0.5) as u8));
        }
      }
    });
  }
  if terrain == Terrain::Meteora {
    return; // The wooded valley fills the frame down to the bottom.
  }
  let glint = power * visibility;
  if terrain == Terrain::Fuji {
    fuji::water(p, l, bank, center.0, glint, alt > 0., ambient.water);
  } else {
    bora_bora::water(p, l, bank, center.0, glint, alt, ambient.water);
  }
  p.draw(p.height);
}

// Camera-space precipitation is never reflected. Keeping this pass separate
// lets the lake reuse the finished land even in rain and fog.
pub(super) fn weather(
  p: &mut Canvas,
  view: &View,
  bank: usize,
  weather: &Weather,
  air: Color,
  ice: Color,
  fog_centers: &[f64],
) {
  if weather.cover == 0. && weather.fog == 0. {
    return;
  }
  let stride = p.width * 3;
  render_rows(&mut p.data, stride, |start, band| {
    for (i, line) in band.chunks_exact_mut(stride).enumerate() {
      let row = start + i;
      let y = row as f64 / p.height as f64;
      if weather.fog == 0. && weather.rain == 0. && !weather.snow {
        for pix in line.chunks_exact_mut(3) {
          let c = clouds::grade(std::array::from_fn(|k| pix[k] as f64), weather.cover);
          pix.copy_from_slice(&c.map(|v| (v + 0.5) as u8));
        }
        continue;
      }
      let mut paint = weather.row::<false>(y, air, ice);
      for (j, pix) in line.chunks_exact_mut(3).enumerate() {
        let c = std::array::from_fn(|k| pix[k] as f64);
        let ground = row < bank && row >= p.skyline[j];
        let haze = fog_centers.get(j).map_or(0.5, |center| smooth(1. - (view.y(y) - center).abs() / 0.23));
        let c = paint(c, j as f64 / p.width as f64, ground, haze);
        pix.copy_from_slice(&c.map(|v| (v + 0.5) as u8));
      }
    }
  });
}

// Away from the solar limb the daytime gradient varies slowly. Interpolate
// short runs in fixed point; keep dithering at the final pixel spacing.
fn daylight_row(row: &mut [u8], y: usize, step: usize, mut sample: impl FnMut(usize) -> Color) {
  let mut left = sample(0);
  let scale = 65536.;
  let inv = scale / step as f64;
  let bias: [i32; 4] = std::array::from_fn(|x| ((0.5 + grain(y, x)) * scale) as i32);
  for (n, run) in row.chunks_mut(3 * step).enumerate() {
    let right = sample((n + 1) * step);
    let mut rgb = left.map(|c| (c * scale) as i32);
    let delta: [i32; 3] = std::array::from_fn(|k| ((right[k] - left[k]) * inv) as i32);
    for (i, pixel) in run.chunks_exact_mut(3).enumerate() {
      let d = bias[(n * step + i) & 3];
      for k in 0..3 {
        pixel[k] = ((rgb[k] + d) >> 16).clamp(0, 255) as u8;
        rgb[k] += delta[k];
      }
    }
    left = right;
  }
}

pub(super) fn sky(
  p: &mut Canvas,
  bottom: usize,
  l: &Light,
  center: (f64, f64),
  sun: bool,
  moon: &Moon,
  power: f64,
  halo: f64,
  aurora: &[terrain::Curtain],
  terrain: Terrain,
  drift: f64,
  cloud_opacity: f64,
) -> f64 {
  let (cx, cy) = center;
  let tropical = terrain.landscape().render.climate == season::Climate::Tropical;
  let sky = if tropical {
    [
      l.tone(0x0759c6, 0x394690, 0x363884, 0x061039),
      l.tone(0x00bcff, 0xf08c99, 0xdd6087, 0x19367a),
      l.tone(0x56eaff, 0xffbd83, 0xff924f, 0x3667a6),
      l.tone(0xd4ffff, 0xffed9f, 0xffce71, 0x72bace),
    ]
  } else {
    [
      l.tone(0x104bb9, 0x384797, 0x342975, 0x040c32),
      l.tone(0x32bafa, 0xf398a9, 0xf0668e, 0x19367a),
      l.tone(0xaeedff, 0xffd587, 0xff9958, 0x447db9),
      l.tone(0xfff9df, 0xffeda1, 0xffdf7d, 0x83cbde),
    ]
  }
  .map(|c| mix(c, mix(rgb(0x1b2746), rgb(0xbcd2e0), l.day), smooth(l.cover) * 0.85));
  let solar = if sun && l.enhanced_lighting && matches!(terrain, Terrain::Lagoon | Terrain::Fuji | Terrain::Lofoten) {
    power * (1. - l.cover)
  } else {
    0.
  };
  let warmth = mix([1., 0.76, 0.42], [1., 0.39, 0.055], l.gold);
  let light = if sun { rgb(0xffffeb) } else { rgb(0xe2fbff) };
  let disc = if solar > 0. { highlight(light, [1.; 3], 5. * solar) } else { light };
  let stride = p.width * 3;
  let radius = 0.043 * p.height as f64;
  let earth = moonlight::earthshine(moon.fraction, 1. - l.day, 1. - l.cover);
  let horizon = (terrain.shore().min(0.72) * 900. - p.top) * p.scale;
  let span = p.width as f64 / (1600. * p.scale);
  let veil = smooth((l.cover - 0.38) / 0.49);
  let air = mix(rgb(0x1b2d54), rgb(0xb0cae4), l.day);
  let step = ((p.width as f64 / span / if veil > 0. { 210. } else { 124. }) as usize).max(1);
  render_rows(&mut p.data[..stride * bottom], stride, |start, band| {
    for (i, row) in band.chunks_exact_mut(stride).enumerate() {
      let y = start + i;
      let v = (y as f64 / horizon).min(1.);
      let bg = if v < 0.45 {
        mix(sky[0], sky[1], v / 0.45)
      } else if v < 0.78 {
        mix(sky[1], sky[2], (v - 0.45) / 0.33)
      } else {
        mix(sky[2], sky[3], (v - 0.78) / 0.22)
      };
      let dy = (y as f64 - cy) / radius;
      let mut cover = clouds::sample(v, span, drift, p.width, l.cover, air);
      let sample = |x: usize| {
        let dx = (x as f64 - cx) / radius;
        let d = dx * dx + dy * dy;
        let glow = if sun {
          0.78 / (1. + 0.68 * d) + (0.15 + l.gold * 0.32) / (1. + 0.036 * d)
        } else {
          1.48 * moonlight::glow(d, halo)
        };
        let mut c = mix(bg, light, power * glow.min(1.));
        // d is squared distance in solar radii. Taper the outer halo to
        // zero on the sparse sky samples, before cloud and terrain coverage.
        if solar > 0. && d < 100. {
          let haze = (1. - d * 0.01).powi(2) / (1. + 0.22 * d);
          c = highlight(c, warmth, solar * (2. + 6. * l.gold) * haze);
        }
        if veil == 0. {
          return c;
        }
        let (cloud, opacity) = cover(x, c);
        mix(c, moonlight::cloud_edge(cloud, opacity, d, l.moon * (1. - l.day)), veil)
      };
      if l.day == 1. {
        daylight_row(row, y, step, sample);
        if dy.abs() < 1.03 && power > 0. {
          let start = ((cx - 1.03 * radius) as usize).min(p.width);
          let end = ((cx + 1.03 * radius).ceil() as usize).min(p.width);
          for (i, pixel) in row[3 * start..3 * end].chunks_exact_mut(3).enumerate() {
            let dx = ((start + i) as f64 - cx) / radius;
            let alpha = smooth((1.03 - dx * dx - dy * dy) * 17.) * power.sqrt();
            for (channel, value) in pixel.iter_mut().zip(disc) {
              *channel = (*channel as f64 + (value - *channel as f64) * alpha + 0.5) as u8;
            }
          }
        }
        continue;
      }
      let mut diffuse = clouds::sky(p.width, span, l.day, sample);
      for (x, out) in row.chunks_exact_mut(3).enumerate() {
        let dx = (x as f64 - cx) / radius;
        let d = dx * dx + dy * dy;
        let mut c = diffuse(x);
        if let Some(a) = aurora.get(x) {
          c = a.light(c, y as f64 / p.height as f64);
        }
        if d > 1. {
          let star = noise(((x as f64 / p.scale) as u32)
            .wrapping_add(10007_u32.wrapping_mul((y as f64 / p.scale) as u32)));
          if star > 0.9988 {
            c = mix(
              c,
              rgb(0xebffff),
              (1. - l.day)
                * (1. - veil)
                * smooth((star - 0.9988) * 820.)
                * moonlight::star(dx, dy, moon.visible, l.moon),
            );
          }
        }
        if d < 1.05 && power > 0. {
          let [a, b, z] = moon.direction;
          let bright =
            if sun { 1. } else { smooth(0.5 + 24. * (dx * a + dy * b + (1. - d).max(0.).sqrt() * z)) };
          let albedo = if sun { 1. } else { moonlight::surface(dx, dy, moon.rotation) };
          let alpha = if sun {
            power.sqrt()
          } else {
            moon.visible * (1. - l.cover) * (1. - l.day) * smooth(moon.fraction * 100.)
          };
          let lit = bright + (1. - bright) * earth;
          c = mix(c, disc.map(|v| v * albedo), lit * smooth((1.03 - d) * 17.) * alpha);
        }
        let bias = 0.5 + grain(y, x);
        out.copy_from_slice(&c.map(|v| (v + bias) as u8));
      }
    }
  });
  if cloud_opacity == 0. {
    return 1.;
  }
  p.opacity = cloud_opacity;
  clouds(p, l, drift * 1600., terrain, center, warmth, solar);
  let open = 1. - cloud_opacity * (1. - p.transmission(center));
  p.draw(bottom);
  p.opacity = 1.;
  open
}

fn clouds(p: &mut Canvas, l: &Light, drift: f64, terrain: Terrain, sun: (f64, f64), warmth: Color, solar: f64) {
  let gray = l.tone(0x8da1bb, 0x89758c, 0x684a70, 0x213762);
  let tone = |a, b, c, d| mix(l.tone(a, b, c, d), gray, smooth(l.cover) * 0.76);
  let white = tone(0xfffef9, 0xffe6af, 0xffc779, 0x78a7ea);
  let pearl = tone(0xe4f3ff, 0xffb08c, 0xf48175, 0x4f77b6);
  let shade = tone(0xafcaff, 0xa06397, 0x81467f, 0x263e80);
  let base = tone(0x84b7fa, 0x724f8e, 0x573879, 0x192961);
  // Sample once per illustrated bank. Only the two sunlit paints pick up
  // transmitted light; leave the cool undersides and silhouettes intact.
  let rim = |p: &Canvas, y| {
    if solar == 0. {
      return (white, pearl);
    }
    let (x, y) = p.screen_point(0., y);
    let d = ((x - sun.0).powi(2) + (y - sun.1).powi(2)) / (p.height as f64).powi(2);
    let strength = solar * (1. + 7. * l.gold) / (1. + 10. * d).powi(2);
    (highlight(white, warmth, strength), highlight(pearl, warmth, strength * 0.55))
  };
  let left = p.left;
  let high = p.top;
  // A stable arrangement for each place. Dry landscapes get high streamers,
  // ocean air builds taller, denser towers toward the trade-wind horizon.
  let seed =
    terrain.landscape().id.bytes().fold(13u32, |n, b| n.wrapping_mul(31).wrapping_add(u32::from(b))) % 10000;
  let dry = matches!(terrain.landscape().render.climate, season::Climate::Desert | season::Climate::Arid);
  let tower = if dry { 0.27 } else { 0.52 + 0.66 * noise(seed) };
  let build = 1. + 0.38 * smooth(l.cover / 0.6);
  let first = (left / 1600.).floor() as i32;
  let last = ((1600. - left) / 1600.).ceil() as i32;
  for tile in first..last {
    let x = tile as f64 * 1600. - drift;
    if matches!(terrain, Terrain::Lagoon | Terrain::Seychelles) {
      for i in 0..12 {
        let n = (tile + 16384) as u32 * 73 + i;
        let s = 0.13 + 0.31 * noise(n);
        p.at(x + 148. * i as f64, 521. - noise(73 + n) * 39., s, s * 0.66);
        let (white, pearl) = rim(p, -50.);
        p.ramp(
          white,
          mix(pearl, shade, 0.46),
          "M-170 0 Q-154 -25 -115 -22 Q-114 -46 -84 -46
          C-88 -99 -20 -113 -3 -88 Q30 -83 27 -48 Q54 -67 87 -37 Q136 -38 143 -11
          L204 0 Q115 15 51 4 Q-24 25 -101 4Z",
        );
      }
    }
    // Towers are drawn in depth order. Each bank has a cool underside,
    // scalloped half-tones, sunlit rims and detached streamers.
    let trade_winds = matches!(terrain, Terrain::Lagoon | Terrain::Fuji);
    let east = trade_winds || (!dry && seed % 4 != 1);
    let west = trade_winds || (!dry && seed % 3 != 0);
    if tile == 0 && east {
      match terrain {
        Terrain::Lagoon => p.at(x + 1190., 342., 1.35, 1.23 * build),
        Terrain::Fuji => p.at(x + 1492., 349., 1.29, 0.98 * build),
        _ => p.at(
          x + 1000. + 630. * noise(seed + 1),
          155. + 211. * noise(seed + 2),
          (0.74 + 0.62 * noise(seed + 3)) * build * if seed % 2 == 0 { -1. } else { 1. },
          tower * build,
        ),
      }
      let (white, pearl) = rim(p, -100.);
      p.ramp(
        shade,
        base,
        "M-242 4 Q-232 -15 -210 -13 Q-227 -31 -199 -43
        Q-202 -66 -157 -72 Q-168 -119 -110 -126 Q-121 -162 -86 -163
        C-76 -246 26 -240 39 -185 Q95 -203 110 -141 Q143 -142 150 -102
        Q214 -117 207 -66 Q256 -66 255 -35 Q266 -38 277 -20 Q313 -18 324 -5
        L267 -5 Q220 17 155 3 Q82 34 25 12 Q-81 42 -118 13 L-179 15Z",
      );
      p.ramp(
        white,
        pearl,
        "M-262 -11 Q-238 -26 -216 -23 Q-228 -54 -169 -58
        Q-177 -91 -152 -96 Q-148 -144 -94 -130 Q-117 -155 -85 -168
        Q-91 -196 -59 -204 Q-53 -229 -13 -230 C22 -232 43 -215 49 -190
        Q65 -198 75 -185 Q108 -181 108 -144 Q145 -166 162 -124
        Q183 -122 177 -96 Q210 -112 219 -78 Q244 -80 241 -52 Q274 -54 285 -26
        Q261 -40 239 -28 Q210 -40 188 -18 Q186 -67 146 -60 Q138 -95 107 -83
        Q104 -48 66 -40 Q92 -66 63 -90 Q24 -107 -2 -75 Q-53 -66 -40 -35
        Q-88 -43 -112 -15 Q-145 -29 -169 -13 Q-201 -2 -262 -11Z",
      );
      p.ramp(
        white,
        pearl,
        "M-180 -64 Q-161 -110 -118 -98 Q-125 -145 -72 -156
        Q-59 -184 -25 -170 Q-36 -151 -13 -127 Q-5 -171 18 -168 Q39 -154 69 -163
        Q88 -157 87 -126 Q130 -158 156 -123 Q142 -131 107 -106 Q80 -111 77 -94
        Q32 -123 -2 -105 Q-50 -116 -60 -70Z",
      );
      p.ramp(
        pearl,
        shade,
        "M-212 -4 Q-169 -12 -146 -43 Q-142 -75 -111 -77
        Q-80 -112 -40 -87 Q-54 -80 -54 -58 Q-30 -65 -19 -46 Q-7 -64 30 -54
        Q53 -50 46 -24 Q73 -43 103 -32 Q104 -68 127 -71 Q169 -71 169 -45
        Q206 -42 202 -11 Q237 -21 249 -9 Q221 1 176 -3 Q142 17 78 4
        Q29 21 -7 3 Q-47 15 -94 4 Q-121 -11 -145 0Z",
      );
      p.path(
        white,
        "M-180 -64 Q-146 -90 -125 -67 Q-152 -71 -160 -51Z
        M-91 -98 Q-95 -137 -64 -126 Q-85 -121 -91 -98Z
        M-257 0 Q-249 -11 -233 -6 Q-228 -18 -207 -10 L-196 -3Z
        M163 -45 Q165 -72 184 -63 Q170 -62 163 -45Z",
      );
      p.path(
        pearl,
        "M-98 16 Q-44 22 1 15 Q-21 31 -73 21Z M147 15 Q183 4 203 15 L242 14 Q224 20 147 15Z
        M-291 11 Q-289 0 -271 5 L-241 8Z M304 -25 Q302 -36 316 -35 Q339 -32 334 -24Z",
      );
    }
    if tile == 0 && west {
      match terrain {
        Terrain::Lagoon => p.at(x, 0., 1., build),
        Terrain::Fuji => p.at(x + 167., 55., 0.97, 0.9 * build),
        _ => {
          let height = 0.27 + 0.79 * noise(seed + 4);
          p.at(
            x + 412. * noise(seed + 5),
            197. + 159. * noise(seed + 6) - 337. * height,
            (0.62 + 0.57 * noise(seed + 7)) * build,
            height * build,
          );
        }
      }
      let (white, pearl) = rim(p, 245.);
      p.ramp(
        white,
        shade,
        "M-251 342 Q-182 306 -165 253 Q-144 209 -80 210
        Q-75 116 -18 135 Q4 77 56 107 C104 86 144 138 126 181
        Q174 166 185 219 Q235 217 231 277 Q281 261 288 313 Q320 306 342 343
        Q390 332 406 368 Q328 370 305 385 Q223 368 205 402 Q156 392 118 407
        Q88 422 26 395 Q-53 407 -104 376 Q-200 395 -251 342Z",
      );
      p.ramp(
        white,
        pearl,
        "M-98 244 Q-65 190 -32 202 Q-71 162 -42 131
        Q-30 106 -4 113 Q0 81 47 95 C97 75 152 126 121 175 Q165 152 175 208
        Q247 218 216 245 Q197 213 165 226 Q156 244 148 252 Q128 216 105 227
        Q145 167 80 161 Q38 153 31 183 Q74 179 76 208 Q24 186 13 235 Q-23 202 -98 244Z",
      );
      p.ramp(
        pearl,
        base,
        "M-208 354 Q-158 250 -74 285 Q-34 226 5 268
        Q36 256 66 278 Q70 238 111 252 Q75 256 86 289 Q129 299 145 344
        Q169 294 205 303 Q219 332 257 337 Q294 322 310 356 L371 367
        Q298 402 262 378 Q195 381 174 398 Q143 384 101 408 Q66 413 32 392 Q-83 412 -208 354Z",
      );
      p.ramp(
        white,
        pearl,
        "M-79 277 Q-30 226 3 254 Q52 226 58 268
        Q23 252 9 280 Q-30 247 -79 277Z M173 291 Q182 222 222 253 Q234 287 250 282
        Q278 256 297 302 Q292 307 320 315 Q258 301 244 326 Q231 294 212 291Z
        M289 359 Q303 335 332 350 Q362 334 375 358 L430 363 367 366Z",
      );
      p.path(
        pearl,
        "M18 410 Q45 403 84 415 L124 414 Q70 426 18 410Z
        M208 407 Q232 388 263 401 L319 401 Q243 413 208 407Z",
      );
    }
    // A receding, wind-sheared shelf on more exposed or arid horizons.
    if tile == 0 && (!east || !west) {
      let direction = if east { -1. } else { 1. };
      let u = if east { 240. } else { 1320. };
      p.at(x + u, 130. + 210. * noise(seed + 8), direction * (0.74 + noise(seed + 9)), tower);
      p.ramp(
        white,
        pearl,
        "M-383 3 Q-310 -9 -270 -7 Q-240 -21 -174 -19
        Q-123 -60 -43 -43 Q-28 -63 -7 -60 Q42 -107 108 -77
        Q192 -80 196 -34 Q256 -16 302 -21 L382 -9 Q287 -8 221 8
        Q151 19 44 10 Q6 24 -96 10Z",
      );
      p.path(
        shade,
        "M-276 2 Q-158 -14 -86 -4 Q-40 -28 5 -22
        Q64 -54 145 -39 L100 -33 Q128 -34 167 -20 L275 -7
        Q153 13 62 5 Q-10 17 -53 7Z M-199 18 Q-75 17 46 24 L-105 26Z",
      );
      p.path(
        white,
        "M-162 -39 Q-132 -66 -85 -53 L-6 -75 Q-40 -52 -162 -39Z
        M141 -91 L303 -85 Q216 -84 195 -76Z M-441 16 L-270 10  -348 17Z",
      );
    }
    let banks: &[(f64, f64, f64, f64)] = match tile {
      0 if terrain == Terrain::Lagoon => &[
        (398., 161., 0.68, 0.59),
        (1586., 126., -1.10, 1.32),
        (740., 32., 0.54, 0.35),
        (75., 28., -0.82, 0.53),
      ],
      0 if terrain == Terrain::Fuji => &[
        (466., 303., 0.58, 0.41),
        (1143., 207., -0.60, 0.34),
        (669., 61., 0.72, 0.28),
        (1290., 29., -0.81, 0.64),
      ],
      _ => &[],
    };
    let mut bank = |u: f64, v: f64, sx: f64, sy: f64| {
      p.at(x + u, v, sx, sy);
      let (white, pearl) = rim(p, -30.);
      p.ramp(
        white,
        pearl,
        "M-260 0 Q-217 -10 -193 -6 Q-181 -56 -132 -42
        Q-130 -61 -99 -61 Q-102 -105 -61 -91 Q-38 -146 11 -132 Q73 -144 70 -81
        Q106 -83 110 -60 Q156 -83 169 -27 Q210 -32 236 -3 Q144 -7 133 13
        L99 9 Q40 43 -38 15 Q-118 35 -143 4Z",
      );
      p.ramp(
        pearl,
        base,
        "M-214 0 Q-175 -39 -140 -16 Q-133 -49 -94 -43
        Q-74 -82 -22 -62 Q-63 -60 -58 -16 Q-18 -41 13 -24 Q56 -48 106 -32
        Q134 -20 201 -2 Q123 -2 115 13 Q75 12 60 23 Q29 26 -36 14
        Q-93 35 -128 8 L-160 10Z",
      );
      p.path(
        white,
        "M-193 -12 Q-160 -35 -146 -21 Q-147 -44 -112 -46 Q-127 -39 -127 -24Z
        M62 -66 Q105 -87 91 -52 Q84 -66 62 -66Z M-304 8 Q-273 -5 -234 6Z",
      );
      p.path(pearl, "M108 22 Q134 11 185 17 L245 13 216 22Z M-100 29 L-37 24 12 29Z");
    };
    for &(u, v, sx, sy) in banks {
      bank(u, v, sx, sy);
    }
    if tile != 0 {
      // Continue the weather beyond the central drawing without mirroring
      // the same clouds at both edges of an ultrawide display.
      for i in 0..3 {
        let n = seed + (tile + 16384) as u32 * 137 + i * 7;
        let sx = (0.65 + 0.91 * noise(n)) * if i % 2 == 0 { 1. } else { -1. };
        let sy = tower * (0.48 + 1.16 * noise(n + 1));
        bank(297. + 508. * i as f64 + noise(n + 2) * 154., 127. + noise(n + 3) * 248., sx, sy);
      }
    } else if banks.is_empty() || l.cover > 0. {
      for i in 0..(3 + seed % 4) {
        let n = seed + i * 59;
        let sx = (0.32 + noise(n + 16) * 0.47) * build;
        let sy = (0.16 + noise(n + 17) * 0.28) * tower * build;
        bank(
          263. * i as f64 + noise(n + 18) * 293.,
          30. + 357. * noise(n + 19),
          if i % 2 == 0 { sx } else { -sx },
          sy,
        );
      }
    }
    if high < -40. && tile == 0 {
      for i in 0..4 {
        let n = seed + 113 + i * 17;
        let u = if i % 2 == 0 { 172. } else { 1380. } + 418. * (noise(n) - 0.5);
        let v = (i as f64 + 0.27 + noise(n + 1) * 0.6) / 4.;
        let sx = (0.78 + 1.35 * noise(n + 2)) * if i % 2 == 0 { 1. } else { -1. };
        bank(u, v * high, sx, tower * (0.46 + noise(n + 3) * 2.2));
      }
    }
  }
  p.reset();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn low_sun_lights_only_exposed_edges_inside_the_silhouette() {
    let view = View::new(320, 180, Terrain::Fuji);
    let render = |x, alt, direct| {
      let mut p = Canvas::new(&view, 320, 180);
      p.skyline.fill(110);
      p.skyline[100..120].fill(60);
      p.skyline[150..160].fill(90);
      sunlit_edges(&mut p, 110, x, alt, direct);
      p.data
    };
    let dawn = render(60., 15., 1.);
    let dusk = render(260., 15., 1.);
    let red = |data: &[u8], x: usize, y: usize| data[(y * 320 + x) * 3];
    assert!(red(&dawn, 100, 60) > 0);
    assert_eq!(red(&dawn, 100, 59), 0);
    assert_eq!(red(&dawn, 150, 90), 0);
    assert_eq!(red(&dusk, 100, 60), 0);
    assert!(red(&dusk, 119, 60) > 0);
    assert!(red(&dusk, 159, 90) > 0);
    for (alt, direct) in [(-5., 1.), (60., 1.), (15., 0.)] {
      assert!(render(60., alt, direct).iter().all(|&v| v == 0));
    }
  }

  #[test]
  fn cloud_banks_fade_out_without_moving_the_skyline() {
    let terrain = Terrain::Lagoon;
    let view = View::new(320, 180, terrain);
    let moon = moon(1782043200000, 45., 0.);
    let light = Light {
      day: 1.,
      gold: 0.,
      moon: 0.,
      side: 0.,
      cover: 0.,
      season: Season::new(terrain, "").unwrap(),
      occlusion: true,
      enhanced_lighting: true,
      silver: 0.,
      settled: 0.,
    };
    let render = |opacity| {
      let mut p = Canvas::new(&view, 320, 180);
      let open = sky(&mut p, 110, &light, (238., 50.), true, &moon, 1., 0., &[], terrain, 0., opacity);
      if opacity == 0. {
        // The unobstructed core is hotter than the pale yellow sky glow.
        let blue = |x| p.data[(50 * 320 + x) * 3 + 2];
        assert!(blue(238usize) > 250);
        assert!(blue(238usize) > blue(248usize));
      }
      assert!(p.skyline.iter().all(|&top| top == 180));
      assert!(p.data[110 * 320 * 3..].iter().all(|&v| v == 0));
      open
    };
    assert_eq!(render(0.), 1.);
    assert!((render(0.5) - 0.5).abs() < 0.01);
    assert!(render(1.) < 0.01);
  }
}
