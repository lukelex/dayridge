use super::*;
use std::io::Read;

// Keep the edge treatment in scene coordinates. Strong displacement tears
// the thin branches and railing strokes on the illustrated foregrounds.
pub(super) fn samples(
  terrain: Terrain,
  y: f64,
  h: i32,
  view: &View,
) -> impl FnMut(f64) -> usize + '_ {
  let roughness = terrain.landscape().render.roughness;
  let mut edge = texture_line(view.y(y) * 53.);
  let mut grain = texture_line(view.y(y) * 178.);
  move |x| {
    let u = view.x(x) + 12.;
    let dy = roughness * (edge(u * 109.) - 0.5 + 0.45 * (grain(u * 444.) - 0.5));
    (((y + dy / view.height) * h as f64).round() as usize).min(h as usize - 1)
  }
}

// Only the SVG scenes have expensive static layers. Keep displaced
// RGBA and the original alpha plane (moon shadows and snowfall) together.
// Two desktop sizes, at most 48 MiB each. Previews never evict a desktop.
pub(super) fn load(
  svg: &[u8],
  w: i32,
  h: i32,
  view: &View,
  path: &Path,
  r: &Request,
  terrain: Terrain,
) -> io::Result<Vec<u8>> {
  let len = (w * h) as usize;
  let cache = r.scheduled
    && len * 5 <= 48 * 1024 * 1024
    && matches!(
      path.file_name().and_then(|s| s.to_str()),
      Some("frame.png" | "frame-1.png")
    );
  let file = path.with_extension("layer");
  let mut hash = Sha256::new();
  hash.update(b"warped-rgba-alpha-resvg-0.44-v1");
  hash.update(svg);
  hash.update(terrain.landscape().render.roughness.to_le_bytes());
  hash.update(w.to_le_bytes());
  hash.update(h.to_le_bytes());
  hash.update(view.left.to_le_bytes());
  let key = hash.finalize();
  if cache {
    if let Ok(mut f) = fs::File::open(&file) {
      let mut header = [0; 32];
      if f.read_exact(&mut header).is_ok() && header[..] == key[..] {
        let mut data = vec![0; len * 5];
        if f.read_exact(&mut data).is_ok() {
          return Ok(data);
        }
      }
    }
  }
  let mut data = landscape(svg, w, h, view)?;
  let (rgba, alpha) = data.split_at_mut(len * 4);
  let stride = w as usize * 4;
  let block = (h as usize).div_ceil(3);
  // Both noise terms are within +/-0.5. Keep the last displaced rows
  // until no samples in the following band can read them.
  let displacement = terrain.landscape().render.roughness * h as f64 / view.height;
  let radius = (0.725 * displacement).ceil() as usize + 1;
  // Transparent sky stays empty even after the maximum upward displacement.
  let first = alpha.iter().position(|&a| a != 0).unwrap_or(len) / w as usize;
  let sky = first.saturating_sub(radius);
  let mut tmp = vec![0; (block + radius) * stride];
  for top in (sky..h as usize).step_by(block) {
    let end = (top + block).min(h as usize);
    let begin = top.saturating_sub(radius).max(sky);
    let stop = if end == h as usize {
      end
    } else {
      end.saturating_sub(radius).max(sky)
    };
    let bytes = &*rgba;
    let pending = (top - begin) * stride;
    let used = (end - begin) * stride;
    render_rows(&mut tmp[pending..used], stride, |start, chunk| {
      for (local, line) in chunk.chunks_exact_mut(stride).enumerate() {
        let y = (top + start + local) as f64 / h as f64;
        let mut sample = samples(terrain, y, h, view);
        for (col, pixel) in line.chunks_exact_mut(4).enumerate() {
          let offset = sample(col as f64 / w as f64) * stride + col * 4;
          pixel.copy_from_slice(&bytes[offset..offset + 4]);
          // tiny-skia stores premultiplied colors, the layer uses straight RGBA.
          let a = pixel[3] as u32;
          if a > 0 && a < 255 {
            for c in &mut pixel[..3] {
              *c = ((*c as u32 * 255 + a / 2) / a) as u8;
            }
          }
        }
      }
    });
    let written = (stop - begin) * stride;
    rgba[begin * stride..stop * stride].copy_from_slice(&tmp[..written]);
    tmp.copy_within(written..used, 0);
  }
  if cache {
    let store = || -> io::Result<()> {
      let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
      tmp.write_all(&key)?;
      tmp.write_all(&data)?;
      tmp.persist(file)?;
      Ok(())
    };
    let _ = store();
  }
  Ok(data)
}

#[test]
fn band_warp_matches_full_source() {
  let dir = tempfile::tempdir().unwrap();
  for id in ["scene:anse", "scene:arashiyama", "scene:iguazu", "scene:sossusvlei", "scene:zhangjiajie"] {
    let request: Request = serde_json::from_value(json!({
      "time":1718971200000_i64,"latitude":55,"longitude":12,
      "source":id,"preview":false,"scheduled":false
    })).unwrap();
    let terrain = Terrain::new(id);
    for (w, h) in [(161, 359), (512, 145), (640, 360)] {
      let view = View::new(w, h, terrain);
      let svg = art(id).unwrap();
      let src = landscape(svg, w, h, &view).unwrap();
      let got = load(svg, w, h, &view, &dir.path().join("test.png"), &request, terrain).unwrap();
      let n = (w * h) as usize;
      for y in 0..h {
        let mut sample = samples(terrain, y as f64 / h as f64, h, &view);
        for x in 0..w {
          let index = (y * w + x) as usize;
          assert_eq!(got[n * 4 + index], src[index * 4 + 3]);
          let offset = (sample(x as f64 / w as f64) * w as usize + x as usize) * 4;
          let a = src[offset + 3] as u32;
          for c in 0..4 {
            let v = src[offset + c] as u32;
            let expected = if c == 3 || a == 0 { v } else { (v * 255 + a / 2) / a };
            assert_eq!(got[index * 4 + c] as u32, expected, "{id} {x},{y}");
          }
        }
      }
    }
  }
}

#[test]
fn cached_layer_tracks_scene_and_size_and_recovers_from_truncation() {
  let dir = tempfile::tempdir().unwrap();
  let path = dir.path().join("frame.png");
  let file = path.with_extension("layer");
  let render = |id: &str, w| {
    let request: Request = serde_json::from_value(json!({
      "time":1718971200000_i64,"latitude":55,"longitude":12,
      "source":id,"preview":false,"scheduled":true
    }))
    .unwrap();
    let terrain = Terrain::new(id);
    load(
      art(id).unwrap(),
      w,
      90,
      &View::new(w, 90, terrain),
      &path,
      &request,
      terrain,
    )
    .unwrap()
  };
  let first = render("scene:anse", 160);
  assert!(file.is_file());
  assert!(first == render("scene:anse", 160));
  fs::OpenOptions::new()
    .write(true)
    .open(&file)
    .unwrap()
    .set_len(64)
    .unwrap();
  assert!(first == render("scene:anse", 160));
  assert_ne!(file.metadata().unwrap().len(), 64);
  assert!(first != render("scene:iguazu", 160));
  assert_eq!(render("scene:iguazu", 320).len(), 320 * 90 * 5);
}
