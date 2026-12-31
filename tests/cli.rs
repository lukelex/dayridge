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
  assert_eq!(scenes.lines().count(), 19);
  for scene in scenes.lines() {
    let output = cli(dir)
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
fn invalid_render_preserves_destination() {
  let temp = tempfile::tempdir().unwrap();
  let dir = temp.path();
  fs::write(dir.join("old.png"), b"original").unwrap();
  for args in [
    ["--size", "99999x1080"],
    ["--at", "yesterday"],
    ["--weather", "unknown"],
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
