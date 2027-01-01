use super::*;
use serde_json::{json, Value};
use std::{collections::HashSet, os::unix::fs::MetadataExt, process::Stdio};

fn response(cmd: &mut Command, code: i32) -> Value {
  let out = cmd.output().unwrap();
  assert_eq!(out.status.code(), Some(code), "{}", String::from_utf8_lossy(&out.stderr));
  assert_eq!(out.stderr.is_empty(), code == 0);
  serde_json::from_slice(&out.stdout).unwrap()
}

fn thumbs(home: &Path, args: &[&str]) -> Value {
  let batch = response(cli(home).args(["thumbnails", "--json"]).args(args), 0);
  assert_eq!(batch["version"], 1);
  assert_eq!(batch["errors"], json!([]));
  batch
}

fn check_png(item: &Value, width: u32, height: u32) {
  assert_eq!(item["width"], width);
  assert_eq!(item["height"], height);
  let path = Path::new(item["path"].as_str().unwrap());
  assert!(path.is_absolute());
  let mut reader = png::Decoder::new(fs::File::open(path).unwrap()).read_info().unwrap();
  let mut pixels = vec![0; reader.output_buffer_size()];
  let info = reader.next_frame(&mut pixels).unwrap();
  assert_eq!((info.width, info.height), (width, height));
  assert!(pixels.iter().any(|&p| p != pixels[0]));
  reader.finish().unwrap();
}

#[test]
fn catalogue_preserves_plain_output_and_covers_every_scene() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  let list = cli(home).arg("scenes").output().unwrap();
  assert!(list.status.success() && list.stderr.is_empty());
  let plain = String::from_utf8(list.stdout).unwrap();
  let published = "alpine-lake anse sossusvlei iguazu zhangjiajie lofoten fuji reynisfjara \
    bora-bora dolomites milford highlands tuscany patagonia algonquin geiranger jokulsarlon \
    arashiyama grand-canyon kirkjufell mount-bromo lake-tekapo provence white-sands kilauea \
    monument-valley serengeti cappadocia salar-de-uyuni mont-saint-michel bagan santorini \
    ha-long-bay moraine-lake meteora kyoto neuschwanstein banaue gasadalur kinderdijk venice \
    giza glenfinnan hong-kong chongqing angkor-wat great-wall petra golden-gate shirakawa-go \
    rio-de-janeiro tigers-nest";
  assert!(plain.starts_with(&(published.replace(' ', "\n") + "\n")));
  let query = || cli(home).args(["scenes", "--json"]).env_remove("HOME").output().unwrap();
  let out = query();
  assert!(out.status.success() && out.stderr.is_empty());
  assert_eq!(out.stdout, query().stdout);
  let catalogue: Value = serde_json::from_slice(&out.stdout).unwrap();
  assert_eq!(catalogue["version"], 1);
  let categories = catalogue["categories"].as_array().unwrap();
  let scenes = catalogue["scenes"].as_array().unwrap();
  let valid = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
  let mut ids = HashSet::new();
  for c in categories {
    let id = c["id"].as_str().unwrap();
    assert!(valid(id) && ids.insert(id));
    assert!(!c["name"].as_str().unwrap().trim().is_empty());
    assert_eq!(scenes.iter().filter(|s| s["featured"] == true && s["categories"][0] == id).count(), 3);
  }
  assert_eq!(categories.iter().map(|c| c["id"].as_str().unwrap()).collect::<Vec<_>>(),
    ["mountains", "coasts-islands", "lakes-waterfalls", "forests-countryside", "deserts-canyons"]);
  let mut registered = HashSet::new();
  let mut lines = String::new();
  for scene in scenes {
    let id = scene["id"].as_str().unwrap();
    assert!(valid(id) && registered.insert(id));
    lines.push_str(&format!("{id}\n"));
    assert!(!scene["name"].as_str().unwrap().trim().is_empty());
    assert_eq!(scene["location"].as_str().unwrap().is_empty(), id == "alpine-lake");
    assert!(scene["featured"].is_boolean());
    let groups = scene["categories"].as_array().unwrap();
    assert!(!groups.is_empty());
    let mut seen = HashSet::new();
    for group in groups {
      let group = group.as_str().unwrap();
      assert!(ids.contains(group) && seen.insert(group));
    }
  }
  assert_eq!(lines, plain);
  assert_eq!(scenes[1]["name"], "Anse Source d’Argent");
  assert_eq!(scenes[16]["name"], "Jökulsárlón");
  assert_eq!(scenes[6], json!({
    "id":"fuji", "name":"Mount Fuji", "location":"Japan",
    "categories":["mountains","lakes-waterfalls"], "featured":true
  }));
  assert_eq!(fs::read_dir(home).unwrap().count(), 0);
}

#[test]
fn filters_intersect_in_catalogue_order_and_render_only_requested_scenes() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  let result = thumbs(home, &["--scene", "dolomites", "--scene", "fuji", "--scene", "fuji"]);
  let items = result["thumbnails"].as_array().unwrap();
  assert_eq!(items.len(), 2);
  assert_eq!(items[0]["id"], "fuji");
  assert_eq!(items[1]["id"], "dolomites");
  assert_eq!(fs::read_dir(home.join(".cache/dayridge/thumbnails")).unwrap().count(), 2);
  check_png(&items[0], 320, 180);
  let intersect = thumbs(home, &["--category", "lakes-waterfalls", "--scene", "fuji",
    "--scene", "dolomites", "--featured"]);
  assert_eq!(intersect["thumbnails"], json!([items[0]]));
  let empty = thumbs(home, &["--scene", "fuji", "--category", "deserts-canyons"]);
  assert_eq!(empty["thumbnails"], json!([]));

  let catalogue = response(cli(home).args(["scenes", "--json"]), 0);
  for filter in [&[][..], &["--featured"], &["--category", "mountains"]] {
    let mut args = vec!["--size", "160x90"];
    args.extend_from_slice(filter);
    let batch = thumbs(home, &args);
    let thumbnails = batch["thumbnails"].as_array().unwrap();
    let expected = catalogue["scenes"].as_array().unwrap().iter().filter(|s| match filter {
      ["--featured"] => s["featured"] == true,
      ["--category", id] => s["categories"].as_array().unwrap().contains(&json!(id)),
      _ => true,
    });
    assert!(thumbnails.iter().map(|t| &t["id"]).eq(expected.map(|s| &s["id"])));
    for item in thumbnails {
      check_png(item, 160, 90);
    }
  }
}

#[test]
fn cache_hits_corruption_and_regeneration_are_isolated_from_desktop_state() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  let root = home.join("cache \"quoted\" \\ 雪\n");
  let config = home.join("config.json");
  let settings = r#"{"wallpaper":{"showPlace":"top-left"}}"#;
  fs::write(&config, settings).unwrap();
  fs::write(home.join("wallpaper.png"), b"active").unwrap();
  let get = |extra: &[&str]| {
    response(cli(home).env("XDG_CACHE_HOME", &root).env("DAYRIDGE_CONFIG", &config)
      .env("TZ", "Pacific/Auckland")
      .args(["thumbnails", "--json", "--scene", "fuji", "--size", "640x360"])
      .args(extra), 0)
  };
  let first = get(&[]);
  let item = &first["thumbnails"][0];
  check_png(item, 640, 360);
  let path = Path::new(item["path"].as_str().unwrap());
  assert!(path.starts_with(&root));
  let original = fs::read(path).unwrap();
  let inode = || fs::metadata(path).unwrap().ino();
  let before = inode();
  assert_eq!(first, get(&[]));
  assert_eq!(before, inode());
  assert_eq!(first, get(&["--regenerate"]));
  assert_ne!(before, inode());
  let mut damaged = original.clone();
  damaged[100] ^= 1;
  for bytes in [&damaged[..], &original[..80], b"broken"] {
    fs::write(path, bytes).unwrap();
    assert_eq!(first, get(&[]));
    assert!(fs::read(path).unwrap() == original);
  }
  fs::remove_file(path).unwrap();
  assert_eq!(first, get(&[]));
  assert_eq!(fs::read_to_string(config).unwrap(), settings);
  assert_eq!(fs::read(home.join("wallpaper.png")).unwrap(), b"active");
  assert_eq!(fs::read_dir(home).unwrap().count(), 3);
  assert!(!root.join("qs-daylight").exists());
  assert!(cli(home).env("TZ", "America/New_York").args(["render", "fuji", "reference.png",
    "--at", "2026-06-21T09:00:00Z", "--location", "45,0", "--size", "640x360",
    "--weather", "sun", "--season", "2026-04-11", "--show-place", "off"]).status().unwrap().success());
  assert!(original == fs::read(home.join("reference.png")).unwrap());
}

#[test]
fn concurrent_openers_share_one_complete_png() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  let children: Vec<_> = (0..4).map(|_| {
    cli(home).env("XDG_CACHE_HOME", "relative")
      .args(["thumbnails", "--json", "--scene", "anse", "--size", "480x270"])
      .stdout(Stdio::piped()).spawn().unwrap()
  }).collect();
  let mut results = Vec::new();
  for child in children {
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let batch: Value = serde_json::from_slice(&out.stdout).unwrap();
    check_png(&batch["thumbnails"][0], 480, 270);
    results.push(batch);
  }
  assert!(results.iter().all(|batch| batch == &results[0]));
  let path = Path::new(results[0]["thumbnails"][0]["path"].as_str().unwrap());
  assert!(path.starts_with(home.join(".cache")));
  assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn invalid_requests_do_no_work_and_failed_publication_keeps_other_results() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  for args in [&[][..], &["--scene", "fuji"], &["--json", "--scene"], &["--json", "--size", "9000x9000"],
    &["--json", "--category", "bogus"], &["--json", "--scene", "fuji", "--scene", "../x"],
    &["--json", "--unknown"], &["--json", "--featured", "--featured"]] {
    let out = cli(home).arg("thumbnails").args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty() && !out.stderr.is_empty());
  }
  assert_eq!(fs::read_dir(home).unwrap().count(), 0);
  // Force the renderer's atomic persist to fail even under a privileged test user.
  let blocked = home.join(".cache/dayridge/thumbnails/fuji/320x180/.pending");
  fs::create_dir_all(&blocked).unwrap();
  let args = ["thumbnails", "--json", "--scene", "fuji"];
  let partial = response(cli(home).args(args).args(["--scene", "tuscany"]), 4);
  assert_eq!(partial["thumbnails"].as_array().unwrap().len(), 1);
  assert_eq!(partial["thumbnails"][0]["id"], "tuscany");
  check_png(&partial["thumbnails"][0], 320, 180);
  assert_eq!(partial["errors"][0]["id"], "fuji");
  assert!(!partial["errors"][0]["message"].as_str().unwrap().is_empty());
  let failed = response(cli(home).args(args), 1);
  assert_eq!(failed["thumbnails"], json!([]));
  assert_eq!(failed["errors"][0]["id"], "fuji");
  fs::remove_dir(blocked).unwrap();
  check_png(&thumbs(home, &["--scene", "fuji"])["thumbnails"][0], 320, 180);
}
