use std::{collections::BTreeMap, env, fs, path::PathBuf};

fn main() {
  println!("cargo:rerun-if-changed=effects/scenes.json");
  let input = fs::read("effects/scenes.json").unwrap();
  let scenes: BTreeMap<String, Vec<String>> = serde_json::from_slice(&input).unwrap();
  let mut rows = String::new();
  for (scene, effects) in scenes {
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
  fs::write(out.join("effects.rs"), format!("&[\n{rows}]")).unwrap();
}
