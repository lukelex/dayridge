use std::{fs, os::unix::fs::symlink, path::Path, process::Command};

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
fn invalid_render_preserves_destination() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  fs::write(dir.join("old.png"), b"original").unwrap();
  for args in [
    ["--size", "99999x1080"],
    ["--at", "yesterday"],
    ["--weather", "unknown"],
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
