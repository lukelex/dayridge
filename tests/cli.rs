use std::{fs, os::unix::fs::symlink, path::Path, process::Command};

#[path = "cli/catalogue.rs"]
mod catalogue;

fn cli(home: &Path) -> Command {
  let mut cmd = Command::new(env!("CARGO_BIN_EXE_dayridge"));
  cmd
    .current_dir(home)
    .env_clear()
    .env("HOME", home)
    .env("PATH", format!("{}:/usr/bin:/bin", home.display()))
    .env("XDG_SESSION_TYPE", "x11");
  cmd
}

#[test]
fn photo_thumbnails_use_the_configured_folder_and_emit_json_lines() {
  let temp = tempfile::tempdir().unwrap();
  let home = temp.path();
  let folder = home.to_str().unwrap();
  let config = home.join("config.json");
  fs::write(&config, serde_json::json!({"wallpaper":{"folder":folder}}).to_string()).unwrap();
  let source = format!("file://{folder}/photo.png");
  assert!(cli(home).args(["render", "fuji", "photo.png", "--size", "320x180"])
    .status().unwrap().success());
  let photos = |dir: &str| cli(home).env("DAYRIDGE_CONFIG", &config)
    .args(["thumbnails", dir, &source, &source]).output().unwrap();
  let stale = photos("/old");
  assert_eq!(stale.status.code(), Some(1));
  assert!(stale.stdout.is_empty());
  let out = photos(folder);
  assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
  let lines = String::from_utf8(out.stdout).unwrap();
  assert_eq!(lines.lines().count(), 2);
  for line in lines.lines() {
    let row: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(row["source"], source);
    assert!(row["url"].as_str().unwrap().starts_with("file://"));
  }
}

#[test]
fn render_every_scene_without_a_desktop() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  let list = cli(dir).arg("scenes").output().unwrap();
  let scenes = String::from_utf8(list.stdout).unwrap();
  assert_eq!(scenes.lines().count(), 52);
  for scene in scenes.lines() {
    let output = cli(dir)
      // Built-in artwork must work without external SVG helpers or loaders.
      .env("PATH", dir)
      .env("GDK_PIXBUF_MODULE_FILE", "/dev/null")
      .env("GDK_PIXBUF_MODULEDIR", dir)
      .args([
        "render",
        scene,
        "view.png",
        "--at",
        "2026-06-21T18:00:00Z",
        "--location",
        "45,0",
        "--size",
        "320x180",
        "--season",
        "2026-04-11",
        "--weather",
        "sun",
      ])
      .output()
      .unwrap();
    assert!(
      output.status.success(),
      "{scene}: {}",
      String::from_utf8_lossy(&output.stderr)
    );
    let size = imagesize::size(dir.join("view.png")).unwrap();
    assert_eq!((size.width, size.height), (320, 180));
    fs::remove_file(dir.join("view.png")).unwrap();
  }
  assert!(!dir.join("wallpaper.png").exists());
}

#[test]
fn place_label_follows_corner_and_overrides_preferences() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  let render = |options: &[&str]| {
    let output = cli(dir)
      .args(["render", "fuji", "view.png", "--at", "2026-06-21T18:00:00Z"])
      .args(options)
      .args(["--size", "640x360"])
      .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let mut reader = png::Decoder::new(fs::File::open(dir.join("view.png")).unwrap())
      .read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size()];
    reader.next_frame(&mut data).unwrap();
    data
  };
  let plain = render(&[]);
  for corner in ["top-left", "top-right", "bottom-left", "bottom-right"] {
    let labeled = render(&["--show-place", corner]);
    assert_ne!(plain, labeled);
    for (i, (a, b)) in plain.iter().zip(&labeled).enumerate() {
      if a != b {
        assert_eq!(i / 3 % 640 < 320, corner.ends_with("left"));
        assert_eq!(i / 3 / 640 < 180, corner.starts_with("top"));
      }
    }
  }
  assert_eq!(render(&["--show-place"]), render(&["--show-place", "bottom-right"]));
  let config = dir.join(".config/dayridge");
  fs::create_dir_all(&config).unwrap();
  fs::write(config.join("config.json"), r#"{"wallpaper":{"showPlace":"top-left"}}"#).unwrap();
  assert_eq!(render(&[]), render(&["--show-place", "top-left"]));
  assert_eq!(render(&["--show-place", "off"]), plain);
}

#[test]
fn cloud_shadows_leave_the_open_sky_unchanged() {
  let temp = tempfile::tempdir().unwrap();
  for scene in ["serengeti", "provence", "white-sands"] {
    let render = |flag: &str| {
      let out = cli(temp.path())
        .args(["render", scene, "view.png", "--size", "640x360", "--at", "2026-06-21T08:00:00Z",
          "--location", "45,0", "--weather", "cloud-sun", flag, "cloud-shadow"])
        .output().unwrap();
      assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
      let mut reader = png::Decoder::new(fs::File::open(temp.path().join("view.png")).unwrap())
        .read_info().unwrap();
      let mut data = vec![0; reader.output_buffer_size()];
      let info = reader.next_frame(&mut data).unwrap();
      data.truncate(info.buffer_size());
      data
    };
    let on = render("--enable-effect");
    let off = render("--disable-effect");
    let third = on.len() / 3;
    assert!(on[..third] == off[..third], "{scene} sky changed");
    assert!(on[2 * third..] != off[2 * third..], "{scene} ground unchanged");
  }
}

#[test]
fn every_effect_can_be_switched_individually() {
  let temp = tempfile::tempdir().unwrap();
  for (effect, time, weather) in [
    ("enhanced-lighting", "2026-03-20T07:00:00Z", "cloud-sun"),
    ("cloud-shadow", "2026-06-21T12:00:00Z", "cloud-sun"),
    ("occlusion", "2026-03-20T07:00:00Z", "sun"),
    ("aurora", "2026-06-24T00:00:00Z", "moon"),
    ("moon-halo", "2026-01-03T00:00:00Z", "cloud-moon"),
    ("silver-snow", "2026-01-03T00:00:00Z", "moon"),
  ] {
    let render = |flag: &str| {
      let out = cli(temp.path())
        .args(["render", "fuji", "view.png", "--size", "320x180", "--at", time,
          "--location", "45,0", "--season", &time[..10], "--weather", weather, flag, effect])
        .output().unwrap();
      assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
      fs::read(temp.path().join("view.png")).unwrap()
    };
    assert!(render("--enable-effect") != render("--disable-effect"), "{effect}");
  }
}

#[test]
fn enhanced_lighting_flags_override_saved_preferences_without_changing_them() {
  let temp = tempfile::tempdir().unwrap();
  let config = temp.path().join("config.json");
  let render = |flags: &[&str]| {
    let out = cli(temp.path()).env("DAYRIDGE_CONFIG", &config)
      .args(["render", "bora-bora", "view.png", "--size", "320x180",
        "--at", "2026-03-20T17:20:00Z", "--location", "0,0", "--show-place", "off"])
      .args(flags).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    fs::read(temp.path().join("view.png")).unwrap()
  };
  let enhanced = render(&[]);
  let standard = render(&["--disable-effect", "enhanced-lighting"]);
  assert!(standard != enhanced);
  fs::write(&config, r#"{"wallpaper":{"enhancedLighting":false}}"#).unwrap();
  assert!(render(&[]) == standard);
  assert!(render(&["--disable-effect", "enhanced-lighting", "--enable-effect", "enhanced-lighting"]) == enhanced);
  assert!(render(&[]) == standard);
}

#[test]
fn scene_defaults_keep_seasonal_and_panorama_highlights() {
  let temp = tempfile::tempdir().unwrap();
  // Hold the full moon fixed while varying the landscape's local season.
  for (scene, size, season) in [
    ("milford", "320x180", "2026-07-22"),
    ("cappadocia", "640x180", "2026-01-21"),
  ] {
    let render = |options: &[&str]| {
      let out = cli(temp.path())
        .args([
          "render", scene, "night.png", "--size", size, "--at", "2026-01-03T00:00:00Z",
          "--location", "45,0", "--weather", "moon", "--season", season,
        ])
        .args(options)
        .output()
        .unwrap();
      assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
      fs::read(temp.path().join("night.png")).unwrap()
    };
    let default = render(&[]);
    assert!(default == render(&["--enable-effect", "silver-snow"]), "{scene}");
    assert!(default != render(&["--disable-effect", "silver-snow"]), "{scene}");
  }
}

#[test]
fn effect_overrides_are_local_to_one_render() {
  let temp = tempfile::tempdir().unwrap();
  let render = |options: &[&str]| {
    let out = cli(temp.path())
      .args(["render", "fuji", "night.png", "--size", "320x180",
        "--at", "2026-06-24T00:00:00Z", "--location", "45,0", "--weather", "moon"])
      .args(options).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    fs::read(temp.path().join("night.png")).unwrap()
  };
  let plain = render(&[]);
  let on = render(&["--enable-effect", "aurora"]);
  assert!(on != plain);
  let off = render(&["--disable-effect", "occlusion"]);
  let both = render(&["--enable-effect", "aurora", "--disable-effect", "occlusion"]);
  assert!(off != plain && both != on && both != off);
  assert!(render(&["--disable-effect", "occlusion", "--enable-effect", "aurora"]) == both);
  assert!(render(&["--enable-effect", "aurora", "--disable-effect", "occlusion",
    "--enable-effect", "occlusion"]) == on);
  assert!(render(&["--enable-effect", "aurora", "--disable-effect", "aurora"]) == plain);
  assert!(render(&[]) == plain);
}

#[test]
fn invalid_render_preserves_destination() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  fs::write(dir.join("old.png"), b"original").unwrap();
  for args in [
    ["--size", "99999x1080"],
    ["--at", "yesterday"],
    ["--weather", "unknown"],
    ["--disable-effect", "unknown"],
    ["--enable-effect", "unknown"],
    ["--show-place", "middle"],
    ["--location", "91,0"],
    ["--season", "2026-02-30"],
  ] {
    let out = cli(dir)
      .args(["render", "fuji", "old.png"])
      .args(args)
      .output()
      .unwrap();
    assert_eq!(out.status.code(), Some(1), "{args:?}");
    assert_eq!(fs::read(dir.join("old.png")).unwrap(), b"original");
  }
}

#[test]
fn remember_and_restore_in_an_isolated_home() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  symlink("/usr/bin/true", dir.join("xwallpaper")).unwrap();
  for scene in ["fuji", "tuscany"] {
    let name = format!("{scene}.png");
    assert!(cli(dir)
      .args(["render", scene, &name, "--size", "320x180"])
      .status()
      .unwrap()
      .success());
    assert!(cli(dir)
      .args(["choose", &name, "--remember"])
      .status()
      .unwrap()
      .success());
  }
  for action in ["previous", "restore"] {
    assert!(cli(dir).arg(action).status().unwrap().success());
    assert_eq!(
      fs::read(dir.join("wallpaper.png")).unwrap(),
      fs::read(dir.join("fuji.png")).unwrap()
    );
  }
}
