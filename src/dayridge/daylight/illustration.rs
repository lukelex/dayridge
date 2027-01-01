use super::*;
use std::io::Read;

// Preserve the drawn contours and the alpha channel used for light and snow.
// Two desktop sizes, at most 48 MiB each. Previews never evict a desktop.
pub(super) fn load(
  svg: &[u8],
  w: i32,
  h: i32,
  view: &View,
  path: &Path,
  r: &Request,
) -> io::Result<Vec<u8>> {
  let len = (w * h) as usize;
  let cache = r.scheduled
    && len * 4 <= 48 * 1024 * 1024
    && matches!(
      path.file_name().and_then(|s| s.to_str()),
      Some("frame.png" | "frame-1.png")
    );
  let file = path.with_extension("layer");
  let mut hash = Sha256::new();
  hash.update(b"cel-rgba-resvg-0.44-v3");
  hash.update(svg);
  hash.update(w.to_le_bytes());
  hash.update(h.to_le_bytes());
  hash.update(view.left.to_le_bytes());
  let key = hash.finalize();
  if cache {
    if let Ok(mut f) = fs::File::open(&file) {
      let mut header = [0; 32];
      if f.read_exact(&mut header).is_ok() && header[..] == key[..] {
        let mut data = vec![0; len * 4];
        if f.read_exact(&mut data).is_ok() {
          return Ok(data);
        }
      }
    }
  }
  let mut data = landscape(svg, w, h, view)?;
  // tiny-skia stores premultiplied colors. Convert antialiased edges once,
  // so transparent line work can be lit independently of the background.
  render_rows(&mut data, w as usize * 4, |_, chunk| {
    for pixel in chunk.chunks_exact_mut(4) {
      let a = pixel[3] as u32;
      if a > 0 && a < 255 {
        for c in &mut pixel[..3] {
          *c = ((*c as u32 * 255 + a / 2) / a) as u8;
        }
      }
    }
  });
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
fn drawn_contours_keep_their_coverage_in_every_crop() {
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
      let got = load(svg, w, h, &view, &dir.path().join("test.png"), &request).unwrap();
      assert_eq!(got.len(), (w * h * 4) as usize);
      for y in 0..h {
        for x in 0..w {
          let index = (y * w + x) as usize;
          let offset = index * 4;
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
  assert_eq!(render("scene:iguazu", 320).len(), 320 * 90 * 4);
}
