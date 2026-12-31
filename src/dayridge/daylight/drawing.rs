//! Scene paths use a 1600×900 canvas. Coordinates can extend beyond the
//! canvas on either side to fill panoramic displays.
use super::View;
use cairo::{Context, Format, ImageSurface};
use std::io;

pub(super) type Draw = fn(&Context) -> ResultDraw;
pub(super) type ResultDraw = Result<(), cairo::Error>;

#[derive(Clone, Copy)]
pub(super) enum Paint {
  Solid(u32, f64),
  Linear(f64, f64, &'static [(f64, u32, f64)]),
  Radial(&'static [(f64, u32, f64)]),
  Stroke(u32, f64, f64),
}

// Absolute move, line, quadratic, cubic and close commands.
pub(super) enum Segment {
  M(i16, i16),
  L(i16, i16),
  Q(i16, i16, i16, i16),
  C(i16, i16, i16, i16, i16, i16),
  Z,
}

fn rgb(color: u32) -> [f64; 3] {
  [16, 8, 0].map(|shift| ((color >> shift) & 255u32) as f64 / 255.)
}

fn paint(c: &Context, paint: Paint, bounds: (f64, f64, f64, f64)) -> ResultDraw {
  use Paint::*;
  match paint {
    Solid(color, a) | Stroke(color, a, _) => {
      let [r, g, b] = rgb(color);
      c.set_source_rgba(r, g, b, a);
      if let Stroke(_, _, width) = paint {
        c.set_line_width(width);
        return c.stroke();
      }
    }
    Linear(_, _, stops) | Radial(stops) => {
      let gradient: cairo::Gradient = if let Linear(x, y, _) = paint {
        AsRef::<cairo::Gradient>::as_ref(&cairo::LinearGradient::new(0., 0., x, y)).clone()
      } else {
        AsRef::<cairo::Gradient>::as_ref(&cairo::RadialGradient::new(0.5, 0.5, 0., 0.5, 0.5, 0.5))
          .clone()
      };
      for &(offset, color, a) in stops {
        let [r, g, b] = rgb(color);
        gradient.add_color_stop_rgba(offset, r, g, b, a);
      }
      let (x, y, right, bottom) = bounds;
      let mut matrix = cairo::Matrix::new(right - x, 0., 0., bottom - y, x, y);
      matrix.invert();
      gradient.set_matrix(matrix);
      c.set_source(gradient)?;
    }
  }
  c.fill()
}

pub(super) fn shape(c: &Context, ink: Paint, segments: &[Segment]) -> ResultDraw {
  // Measure gradients before applying the view or rotating a motif.
  let bounds = if matches!(ink, Paint::Linear(..)) {
    let surface = cairo::RecordingSurface::create(cairo::Content::ColorAlpha, None)?;
    let local = Context::new(&surface)?;
    trace(&local, segments);
    local.path_extents()?
  } else {
    (0., 0., 0., 0.)
  };
  trace(c, segments);
  paint(c, ink, bounds)
}

fn trace(c: &Context, segments: &[Segment]) {
  use Segment::*;
  let (mut x, mut y) = (0., 0.);
  for segment in segments {
    match *segment {
      M(a, b) => c.move_to(a.into(), b.into()),
      L(a, b) => c.line_to(a.into(), b.into()),
      Q(a, b, u, v) => {
        let (a, b, u, v) = (a as f64, b as f64, u as f64, v as f64);
        c.curve_to(
          (x + 2. * a) / 3.,
          (y + 2. * b) / 3.,
          (u + 2. * a) / 3.,
          (v + 2. * b) / 3.,
          u,
          v,
        );
      }
      C(a, b, d, e, u, v) => c.curve_to(a.into(), b.into(), d.into(), e.into(), u.into(), v.into()),
      Z => c.close_path(),
    }
    match *segment {
      M(a, b) | L(a, b) | Q(_, _, a, b) | C(_, _, _, _, a, b) => (x, y) = (a.into(), b.into()),
      Z => (),
    }
  }
}

// Keep scales at the original artwork's single precision. Rounding only
// after composing the transforms moves some antialiased edges by a pixel.
pub(super) enum Transform {
  Shift(f64, f64),
  Scale(f32, f32),
  Rotate(f64),
  Skew(f64),
}

pub(super) fn place(
  c: &Context,
  motif: fn(&Context, Paint) -> ResultDraw,
  ink: Paint,
  transforms: &[Transform],
) -> ResultDraw {
  c.save()?;
  for transform in transforms {
    use Transform::*;
    match *transform {
      Shift(x, y) => c.translate(x, y),
      Scale(x, y) => c.scale(x.into(), y.into()),
      Rotate(angle) => c.rotate(angle.to_radians()),
      Skew(angle) => c.transform(cairo::Matrix::new(
        1.,
        0.,
        angle.to_radians().tan(),
        1.,
        0.,
        0.,
      )),
    }
  }
  motif(c, ink)?;
  c.restore()
}

pub(super) fn ellipse(c: &Context, ink: Paint, x: f64, y: f64, rx: f64, ry: f64) -> ResultDraw {
  // Four cubic quadrants keep the mist contour fixed across resolutions.
  let (dx, dy) = (rx * 0.5522847498, ry * 0.5522847498);
  c.move_to(x + rx, y);
  c.curve_to(x + rx, y + dy, x + dx, y + ry, x, y + ry);
  c.curve_to(x - dx, y + ry, x - rx, y + dy, x - rx, y);
  c.curve_to(x - rx, y - dy, x - dx, y - ry, x, y - ry);
  c.curve_to(x + dx, y - ry, x + rx, y - dy, x + rx, y);
  c.close_path();
  paint(c, ink, (x - rx, y - ry, x + rx, y + ry))
}

pub(super) fn raster(
  draw: Draw,
  w: i32,
  h: i32,
  view: &View,
) -> io::Result<cairo::ImageSurfaceDataOwned> {
  let surface = ImageSurface::create(Format::ARgb32, w, h).map_err(io::Error::other)?;
  let c = Context::new(&surface).map_err(io::Error::other)?;
  // Match the same precision for the crop, then fit without stretching.
  let coordinate = |x: f64| x as f32 as f64;
  let width = coordinate(view.span * 1600.);
  let height = coordinate(view.height * 900.);
  let scale = (w as f64 / width).min(h as f64 / height);
  c.translate(
    (w as f64 - width * scale) / 2.,
    (h as f64 - height * scale) / 2.,
  );
  c.scale(scale, scale);
  c.translate(
    coordinate(-view.left * 1600.),
    coordinate(-(1. - view.height) * 900.),
  );
  c.set_miter_limit(4.);
  draw(&c).map_err(io::Error::other)?;
  drop(c);
  let mut pixels = surface.take_data().map_err(io::Error::other)?;
  // Convert premultiplied native ARGB in place. Normalize both channels
  // before division to preserve the original half-step rounding at edges.
  for p in pixels.chunks_exact_mut(4) {
    let [a, r, g, b] = u32::from_ne_bytes([p[0], p[1], p[2], p[3]]).to_be_bytes();
    let channel = |v: u8| ((v as f32 / 255.) / (a as f32 / 255.) * 255. + 0.5) as u8;
    if a == 255 {
      p.copy_from_slice(&[r, g, b, a]);
    } else if a != 0 {
      p.copy_from_slice(&[channel(r), channel(g), channel(b), a]);
    }
  }
  Ok(pixels)
}

#[test]
fn translucent_edges_keep_straight_rgba() {
  let view = View {
    left: 0.,
    span: 1.,
    height: 1.,
  };
  let pixels = raster(
    |c| {
      c.set_source_rgba(0.3, 0.5, 0.2, 10. / 255.);
      c.paint()
    },
    16,
    9,
    &view,
  )
  .unwrap();
  assert_eq!(&pixels[..4], &[76, 128, 51, 10]);
}
