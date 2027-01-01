use super::catalogue::{entries, Scene, CATEGORIES};
use super::*;
use std::io::Read;

// Each size has a permanent slot. A HiDPI client can't evict the standard
// size, and arbitrary dimensions can't fill the user's disk.
const SIZES: &[(i32, i32)] = &[(160, 90), (320, 180), (480, 270), (640, 360), (960, 540)];

struct Selection {
  scenes: Vec<Scene>,
  size: (i32, i32),
  regenerate: bool,
}

fn select(args: &[String]) -> io::Result<Selection> {
  let mut json = false;
  let mut featured = false;
  let mut regenerate = false;
  let mut category = None;
  let mut size = None;
  let mut ids = HashSet::new();
  let mut args = args.iter().map(String::as_str);
  while let Some(flag) = args.next() {
    match flag {
      "--json" if !json => json = true,
      "--featured" if !featured => featured = true,
      "--regenerate" if !regenerate => regenerate = true,
      "--scene" => {
        ids.insert(args.next().ok_or_else(|| invalid("Expected a scene ID."))?);
      }
      "--category" if category.is_none() => {
        let id = args.next().ok_or_else(|| invalid("Expected a category ID."))?;
        if !CATEGORIES.iter().any(|c| c.id == id) {
          return Err(invalid("Unknown category. Run dayridge scenes --json."));
        }
        category = Some(id);
      }
      "--size" if size.is_none() => {
        let value = args.next().ok_or_else(|| invalid("Expected WIDTHxHEIGHT."))?;
        size = SIZES.iter().copied().find(|(w, h)| value == format!("{w}x{h}"));
        if size.is_none() {
          return Err(invalid("Unsupported thumbnail size. See dayridge --help."));
        }
      }
      _ => return Err(invalid("Unknown or repeated thumbnail option. See dayridge --help.")),
    }
  }
  if !json {
    return Err(invalid("Use dayridge thumbnails --json [options]."));
  }
  // Consume requested IDs before filtering so even a disjoint intersection
  // validates every ID before touching the cache.
  let all = ids.is_empty();
  let scenes = entries().filter(|scene| {
    (all || ids.remove(scene.id))
      && (!featured || scene.featured)
      && category.map_or(true, |id| scene.categories.contains(&id))
  }).collect();
  if !ids.is_empty() {
    return Err(invalid("Unknown landscape. Run dayridge scenes."));
  }
  Ok(Selection { scenes, size: size.unwrap_or((320, 180)), regenerate })
}

fn appearance(terrain: Terrain) -> Value {
  // June 21, 2026 UTC. Keep the disc clear of focal points such as
  // Sossusvlei's tree and the balloons over Göreme.
  let hour = match terrain {
    Terrain::Dolomites | Terrain::Patagonia | Terrain::AngkorWat => 8,
    Terrain::Seychelles | Terrain::Dunes | Terrain::MonumentValley => 12,
    Terrain::Pillars | Terrain::Neuschwanstein | Terrain::HaLongBay => 14,
    Terrain::Cappadocia | Terrain::Canyon => 15,
    _ => 9,
  };
  let season = match terrain {
    Terrain::Fuji => "2026-04-11",
    Terrain::Algonquin => "2026-10-12",
    _ => "",
  };
  json!({
    "source": terrain.landscape().id, "time": 1782000000000_i64 + hour * 3600000,
    "latitude": 45, "longitude": 0, "weather": "sun", "seasonDate": season,
    "preview": true, "showPlace": "off"
  })
}

fn artwork_revision(id: &str) -> &'static str {
  include!(concat!(env!("OUT_DIR"), "/revisions.rs"))
}

fn revision(artwork: &str, request: &Value, (w, h): (i32, i32)) -> String {
  let mut hash = Sha256::new();
  hash.update(artwork);
  hash.update(w.to_le_bytes());
  hash.update(h.to_le_bytes());
  hash.update(request.to_string());
  format!("{:x}", hash.finalize())[..16].to_owned()
}

// Check the exact encoded bytes, including the final chunk, without
// decompressing a gallery of PNGs. Limit reads even for a damaged cache.
fn digest(path: &Path, pixels: i32) -> io::Result<String> {
  let limit = (pixels * 4 + 4096) as u64;
  let meta = path.symlink_metadata()?;
  if !meta.is_file() || meta.len() > limit {
    return Err(invalid("Invalid cached thumbnail."));
  }
  let mut hash = Sha256::new();
  io::copy(&mut fs::File::open(path)?.take(limit), &mut hash)?;
  Ok(format!("{:x}", hash.finalize()))
}

fn cached(
  dir: &Path, key: &str, request: Value, (w, h): (i32, i32), regenerate: bool,
) -> io::Result<PathBuf> {
  ensure(dir)?;
  // Lock just this scene and size. A second opener waits for publication,
  // then validates the winner's file instead of rendering a duplicate.
  let guard = fs::File::open(dir)?;
  flock(&guard, FlockOperation::LockExclusive)?;
  let prefix = format!("{key}-");
  let mut stale = Vec::new();
  let mut hit = None;
  for entry in fs::read_dir(dir)? {
    let entry = entry?;
    let name = entry.file_name();
    let name = name.to_string_lossy();
    let path = entry.path();
    if !regenerate && name.starts_with(&prefix) {
      if let Ok(sum) = digest(&path, w * h) {
        if name == format!("{prefix}{sum}.png") {
          hit = Some(path);
          continue;
        }
      }
    }
    if name.ends_with(".png") || name.starts_with(".tmp") || name == ".pending" {
      stale.push(path);
    }
  }
  let path = match hit {
    Some(path) => path,
    None => {
      // paint publishes atomically. Use a private staging name until we
      // have the checksum, then publish the complete content-addressed PNG.
      let pending = dir.join(".pending");
      paint(&serde_json::from_value(request)?, &pending, w, h)?;
      let sum = digest(&pending, w * h)?;
      let path = dir.join(format!("{prefix}{sum}.png"));
      fs::rename(pending, &path)?;
      path
    }
  };
  for old in stale {
    if old != path {
      let _ = fs::remove_file(old);
    }
  }
  Ok(path)
}

fn thumbnail(scene: &Scene, size: (i32, i32), regenerate: bool) -> io::Result<PathBuf> {
  let root = xdg("XDG_CACHE_HOME", ".cache")?;
  if !root.is_absolute() || root.to_str().is_none() {
    return Err(invalid("Expected an absolute UTF-8 cache path."));
  }
  let dir = root.join("dayridge/thumbnails").join(scene.id).join(format!("{}x{}", size.0, size.1));
  let request = appearance(scene.terrain);
  let key = revision(artwork_revision(scene.id), &request, size);
  cached(&dir, &key, request, size, regenerate)
}

#[derive(Serialize)]
pub struct Thumbnail {
  pub id: &'static str,
  pub path: PathBuf,
  pub width: i32,
  pub height: i32,
}

#[derive(Serialize)]
pub struct ThumbnailError {
  pub id: &'static str,
  pub message: String,
}

#[derive(Serialize)]
pub struct ThumbnailBatch {
  version: u8,
  pub thumbnails: Vec<Thumbnail>,
  pub errors: Vec<ThumbnailError>,
}

/// Render only missing entries, one frame at a time. Individual cache and
/// render errors are returned alongside the successful paths.
pub fn thumbnails(args: &[String]) -> io::Result<ThumbnailBatch> {
  let Selection { scenes, size, regenerate } = select(args)?;
  let mut batch = ThumbnailBatch { version: 1, thumbnails: vec![], errors: vec![] };
  for scene in scenes {
    match thumbnail(&scene, size, regenerate) {
      Ok(path) => batch.thumbnails.push(Thumbnail {
        id: scene.id, path, width: size.0, height: size.1,
      }),
      Err(e) => batch.errors.push(ThumbnailError { id: scene.id, message: e.to_string() }),
    }
  }
  Ok(batch)
}

#[test]
fn cache_key_tracks_artwork_conditions_and_dimensions() {
  let temp = tempfile::tempdir().unwrap();
  let request = appearance(Terrain::Tuscany);
  let size = (160, 90);
  let key = revision("first", &request, size);
  assert_ne!(key, revision("second", &request, size));
  assert_ne!(key, revision("first", &request, (320, 180)));
  let old = cached(temp.path(), &key, request.clone(), size, false).unwrap();
  let mut later = request;
  later["time"] = json!(1782054000000_i64);
  let updated = revision("first", &later, size);
  assert_ne!(key, updated);
  let before = fs::read(&old).unwrap();
  let new = cached(temp.path(), &updated, later, size, false).unwrap();
  assert!(!old.exists());
  assert!(before != fs::read(&new).unwrap());
  assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
}
