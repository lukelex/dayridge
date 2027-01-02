//! World coordinates are in the original 1600 × 900 drawing. Clip paths
//! to each worker's strip so the output is the only full-frame color buffer.
use super::{mix, render_rows, Color, View};
use resvg::tiny_skia::{FillRule, Mask, Path, PathBuilder, Transform};
use svgtypes::{SimplePathSegment::*, SimplifyingPathParser};

struct Shape {
  path: Path,
  a: Color,
  b: Color,
  alpha: u32,
  record: bool,
}

pub(super) struct Canvas {
  pub data: Vec<u8>,
  pub width: usize,
  pub height: usize,
  pub scale: f64,
  pub left: f64,
  pub top: f64,
  pub skyline: Vec<usize>,
  pub record: bool,
  pub opacity: f64,
  local: Transform,
  shapes: Vec<Shape>,
  // Plants often reuse the same few outlines with different transforms.
  outlines: Vec<(String, Path)>,
}

impl Canvas {
  pub fn new(view: &View, width: usize, height: usize) -> Self {
    Self {
      data: vec![0; width * height * 3],
      width,
      height,
      scale: width as f64 / (1600. * view.span),
      left: view.left * 1600.,
      top: view.y(0.) * 900.,
      skyline: vec![height; width],
      record: false,
      opacity: 1.,
      local: Transform::identity(),
      shapes: vec![],
      outlines: vec![],
    }
  }

  pub fn at(&mut self, x: f64, y: f64, sx: f64, sy: f64) {
    self.local = Transform::from_row(sx as f32, 0., 0., sy as f32, x as f32, y as f32);
  }

  pub(super) fn screen_point(&self, x: f64, y: f64) -> (f64, f64) {
    let mut point = resvg::tiny_skia::Point::from_xy(x as f32, y as f32);
    self.local.map_point(&mut point);
    ((point.x as f64 - self.left) * self.scale, (point.y as f64 - self.top) * self.scale)
  }

  pub fn reset(&mut self) {
    self.local = Transform::identity();
  }

  pub fn turn(&mut self, angle: f64) {
    self.local = self.local.pre_rotate(angle as f32);
  }

  pub fn path(&mut self, color: Color, d: &str) {
    self.ramp(color, color, d);
  }

  pub fn ramp(&mut self, a: Color, b: Color, d: &str) {
    if let Some((_, path)) = self.outlines.iter().rev().find(|(key, _)| key == d) {
      return self.place(a, b, path.clone());
    }
    let mut p = PathBuilder::new();
    for seg in SimplifyingPathParser::from(d) {
      match seg.expect("invalid landscape path") {
        MoveTo { x, y } => p.move_to(x as f32, y as f32),
        LineTo { x, y } => p.line_to(x as f32, y as f32),
        Quadratic { x1, y1, x, y } => p.quad_to(x1 as f32, y1 as f32, x as f32, y as f32),
        CurveTo { x1, y1, x2, y2, x, y } => {
          p.cubic_to(x1 as f32, y1 as f32, x2 as f32, y2 as f32, x as f32, y as f32)
        }
        ClosePath => p.close(),
      }
    }
    if let Some(path) = p.finish() {
      if self.outlines.len() == 12 {
        self.outlines.remove(0);
      }
      self.outlines.push((d.to_owned(), path.clone()));
      self.place(a, b, path);
    }
  }

  pub fn oval(&mut self, color: Color, x: f64, y: f64, rx: f64, ry: f64) {
    let mut p = PathBuilder::new();
    let rect =
      resvg::tiny_skia::Rect::from_xywh((x - rx) as f32, (y - ry) as f32, (2. * rx) as f32, (2. * ry) as f32)
        .unwrap();
    p.push_oval(rect);
    if let Some(path) = p.finish() {
      self.place(color, color, path);
    }
  }

  fn place(&mut self, a: Color, b: Color, path: Path) {
    let scale = self.scale as f32;
    let t = self.local.post_translate(-self.left as f32, -self.top as f32).post_scale(scale, scale);
    let Some(path) = path.transform(t) else { return };
    let r = path.bounds();
    if r.right() <= 0. || r.left() >= self.width as f32 || r.bottom() <= 0. || r.top() >= self.height as f32 {
      return;
    }
    self.shapes.push(Shape { path, a, b, alpha: (self.opacity * 256.).round() as u32, record: self.record });
  }

  // Sample coverage independently of color. A pale cloud crossing a white
  // sun must still interrupt the glitter path, including during clearing.
  pub fn transmission(&self, (cx, cy): (f64, f64)) -> f64 {
    let r = (0.043 * self.height as f64) as f32;
    let (x, y) = (cx as f32 - r, cy as f32 - r);
    let t = Transform::from_translate(-x, -y).post_scale(12. / r, 12. / r);
    let mut mask = Mask::new(24, 24).unwrap();
    for shape in &self.shapes {
      let b = shape.path.bounds();
      if b.left() < x + 2. * r && b.right() > x && b.bottom() > y && b.top() < y + 2. * r {
        mask.fill_path(&shape.path, FillRule::Winding, true, t);
      }
    }
    let mut open = 0;
    let mut total = 0;
    for (i, &alpha) in mask.data().iter().enumerate() {
      let dx = i as i32 % 24 * 2 - 23;
      let dy = i as i32 / 24 * 2 - 23;
      if dx * dx + dy * dy <= 24 * 24 {
        open += 255 - alpha as u32;
        total += 255;
      }
    }
    open as f64 / total as f64
  }

  pub fn draw(&mut self, end: usize) {
    let stride = self.width * 3;
    let shapes = std::mem::take(&mut self.shapes);
    // Only the far shore contributes to the reflection. Clip the branch
    // and boat independently of the earlier landscape pass.
    let start = shapes.iter().map(|s| s.path.bounds().top().floor() as usize).min().unwrap_or(end).min(end);
    let record = shapes.iter().any(|s| s.record);
    let height = self.height;
    let skyline = std::sync::Mutex::new(&mut self.skyline);
    render_rows(&mut self.data[start * stride..end * stride], stride, |offset, strip| {
      let top = start + offset;
      let mut peaks = vec![height; stride / 3];
      for shape in &shapes {
        shape.draw(strip, &mut peaks, top);
      }
      if record {
        let mut skyline = skyline.lock().unwrap();
        for (y, other) in skyline.iter_mut().zip(peaks) {
          *y = (*y).min(other);
        }
      }
    });
  }
}

impl Shape {
  fn draw(&self, strip: &mut [u8], skyline: &mut [usize], top: usize) {
    let Self { ref path, a, b, alpha, record } = *self;
    let stride = skyline.len() * 3;
    let bounds = path.bounds();
    let y = top.max(bounds.top().floor() as usize);
    let bottom = (top + strip.len() / stride).min(bounds.bottom().ceil() as usize);
    if y >= bottom {
      return;
    }
    let x = bounds.left().floor() as usize;
    let right = skyline.len().min(bounds.right().ceil() as usize);
    if x >= right {
      return;
    }
    let width = right - x;
    let mut mask = Mask::new(width as u32, (bottom - y) as u32).unwrap();
    let t = Transform::from_translate(-(x as f32), -(y as f32));
    mask.fill_path(path, FillRule::Winding, true, t);
    for (j, row) in mask.data().chunks_exact(width).enumerate() {
      let k = ((y + j) as f64 + 0.5 - bounds.top() as f64) / bounds.height() as f64;
      let rgb = mix(a, b, k.clamp(0., 1.)).map(|v| (v + 0.5) as u8);
      let start = (y + j - top) * stride + x * 3;
      let mut pos = 0;
      while pos < width {
        // Interior spans dominate large opaque slopes. Keep the per-pixel
        // blend for their antialiased boundaries and translucent weather.
        if pos + 16 <= width {
          let span = &row[pos..pos + 16];
          if span == [0; 16] {
            pos += 16;
            continue;
          }
          if alpha == 256 && span == [255; 16] {
            let i = start + pos * 3;
            for out in strip[i..i + 48].chunks_exact_mut(3) {
              out.copy_from_slice(&rgb);
            }
            if record {
              for peak in &mut skyline[x + pos..x + pos + 16] {
                *peak = (*peak).min(y + j);
              }
            }
            pos += 16;
            continue;
          }
        }
        let coverage = row[pos];
        let i = start + pos * 3;
        let out = &mut strip[i..i + 3];
        let peak = &mut skyline[x + pos];
        pos += 1;
        if coverage == 0 {
          continue;
        }
        if record && coverage > 127 {
          *peak = (*peak).min(y + j);
        }
        if coverage == 255 && alpha == 256 {
          out.copy_from_slice(&rgb);
        } else {
          let weight = (coverage as u32 * alpha + 127) / 255;
          for (o, c) in out.iter_mut().zip(rgb) {
            *o = ((*o as u32 * (256 - weight) + c as u32 * weight + 128) >> 8) as u8;
          }
        }
      }
    }
  }
}

#[test]
fn disc_visibility_depends_on_shape_and_position() {
  let mut p = Canvas::new(&View::new(800, 450, super::Terrain::Fuji), 800, 450);
  p.path([255.; 3], "M0 0H800V900H0Z");
  assert_eq!(p.transmission((300., 150.)), 0.);
  assert!((p.transmission((400., 150.)) - 0.5).abs() < 0.01);
  assert_eq!(p.transmission((500., 150.)), 1.);
}
