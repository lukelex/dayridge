use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::{Path, PathBuf}};

// Fingerprint the renderer at build time. Keep each scene's module, SVG
// and effect choices separate so editing one painting doesn't evict others.
fn sources(dir: &Path, hash: &mut Sha256) {
  let mut files: Vec<_> = fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).collect();
  files.sort();
  for file in files {
    if file.extension().is_some_and(|ext| ext == "rs")
      && !matches!(file.file_name().unwrap().to_str(), Some("bench.rs" | "catalogue.rs" | "thumbnails.rs"))
    {
      hash.update(fs::read(file).unwrap());
    }
  }
}

fn main() {
  println!("cargo:rerun-if-changed=effects/scenes.json");
  let daylight = Path::new("src/dayridge/daylight");
  let mut shared = Sha256::new();
  for path in ["Cargo.lock", "src/dayridge/daylight.rs"] {
    println!("cargo:rerun-if-changed={path}");
    shared.update(fs::read(path).unwrap());
  }
  println!("cargo:rerun-if-changed=src/dayridge/daylight");
  println!("cargo:rerun-if-changed=assets/svg");
  sources(daylight, &mut shared);
  let mut revisions = String::from("match id {\n");
  let input = fs::read("effects/scenes.json").unwrap();
  let scenes: BTreeMap<String, Vec<String>> = serde_json::from_slice(&input).unwrap();
  let mut rows = String::new();
  for (scene, effects) in scenes {
    let mut hash = shared.clone();
    sources(&daylight.join("scenes").join(&scene), &mut hash);
    let svg = PathBuf::from(format!("assets/svg/{scene}.svg"));
    if svg.exists() {
      hash.update(fs::read(svg).unwrap());
    }
    hash.update(serde_json::to_vec(&effects).unwrap());
    revisions.push_str(&format!("{scene:?} => \"{:x}\",\n", hash.finalize()));
    let id = if scene == "alpine-lake" { String::new() } else { format!("scene:{scene}") };
    rows.push_str(&format!("({id:?}, Effects {{ "));
    for effect in effects {
      assert!(matches!(effect.as_str(),
        "cloud-shadow" | "occlusion" | "aurora" | "moon-halo" | "silver-snow"
      ), "unknown effect {effect} for {scene}");
      // Duplicate fields are rejected by rustc.
      rows.push_str(&format!("{}: true, ", effect.replace('-', "_")));
    }
    rows.push_str("..Effects::OFF }),\n");
  }
  let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
  revisions.push_str("_ => unreachable!(),\n}");
  fs::write(out.join("revisions.rs"), revisions).unwrap();
  fs::write(out.join("effects.rs"), format!("&[\n{rows}]")).unwrap();
}
