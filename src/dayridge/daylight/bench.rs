//! Build dayridge in release mode, then from the Dayridge root:
//! cargo test --lib scheduled_frames -- --ignored --nocapture
//! Optionally set DAYLIGHT_BASELINE to an earlier dayridge executable.
use serde_json::json;
use std::{
  env,
  io::Read,
  path::Path,
  process::{Command, Stdio},
  time::Instant,
};

mod budget;

// Earlier releases reject unknown scene IDs. Compare new artwork against
// scenes with comparable terrain and the same ambient scheduling class.
fn counterpart<'a>(source: &'a str, catalog: &str) -> &'a str {
  if catalog.lines().any(|id| source.strip_prefix("scene:") == Some(id)) {
    return source;
  }
  match source {
    "scene:chongqing" | "scene:angkor-wat" | "scene:golden-gate" | "scene:rio-de-janeiro" => "scene:geiranger",
    "scene:great-wall" | "scene:shirakawa-go" => "scene:tuscany",
    "scene:petra" => "scene:grand-canyon",
    "scene:tigers-nest" => "scene:dolomites",
    "scene:kinderdijk" | "scene:venice" | "scene:hong-kong" => "scene:geiranger",
    "scene:giza" => "scene:grand-canyon",
    "scene:glenfinnan" => "scene:tuscany",
    "scene:bagan" | "scene:kyoto" | "scene:banaue" => "scene:tuscany",
    "scene:meteora" | "scene:neuschwanstein" => "scene:dolomites",
    "scene:santorini" | "scene:ha-long-bay" | "scene:gasadalur" => "scene:geiranger",
    "scene:moraine-lake" => "scene:patagonia",
    "scene:kirkjufell" => "scene:lofoten",
    "scene:mount-bromo" => "scene:dolomites",
    "scene:lake-tekapo" | "scene:mont-saint-michel" => "scene:geiranger",
    "scene:salar-de-uyuni" => "scene:highlands",
    "scene:provence" | "scene:white-sands" | "scene:serengeti" => "scene:tuscany",
    "scene:monument-valley" | "scene:cappadocia" | "scene:kilauea" => "scene:grand-canyon",
    _ => source,
  }
}

fn catalog(bin: &Path) -> String {
  let output = Command::new(bin).arg("scenes").output().unwrap();
  assert!(output.status.success());
  String::from_utf8(output.stdout).unwrap()
}

#[test]
fn comparisons_keep_every_id_available_in_the_reference() {
  let old = "kirkjufell\nmont-saint-michel\n";
  assert_eq!(counterpart("scene:kirkjufell", old), "scene:kirkjufell");
  assert_eq!(counterpart("scene:kirkjufell", ""), "scene:lofoten");
  assert_eq!(counterpart("scene:kyoto", old), "scene:tuscany");
  assert_eq!(counterpart("scene:kyoto", "kyoto\n"), "scene:kyoto");
}

#[derive(Clone, Copy, Debug)]
struct Frame {
  cpu_us: i64,
  rss_kib: i64,
  next: i64,
}

fn run(bin: &Path, cache: &Path, request: &str, label: &str) {
  let start = Instant::now();
  let frame = measure(bin, cache, request);
  println!(
    "{label},{},{},{}",
    start.elapsed().as_millis(),
    frame.cpu_us / 1000,
    frame.rss_kib
  );
}

// Warm passes reuse the layer and weather history, never the rendered PNG.
fn discard_frame(cache: &Path) {
  std::fs::remove_file(cache.join("qs-daylight/frame.png")).unwrap();
}

#[test]
fn discard_frame_preserves_warm_cache() {
  let cache = tempfile::tempdir().unwrap();
  let dir = cache.path().join("qs-daylight");
  std::fs::create_dir(&dir).unwrap();
  for name in ["frame.png", "frame.layer", "clouds.json"] {
    std::fs::write(dir.join(name), b"test").unwrap();
  }
  discard_frame(cache.path());
  assert!(!dir.join("frame.png").exists());
  assert!(dir.join("frame.layer").exists());
  assert!(dir.join("clouds.json").exists());
}

fn measure(bin: &Path, cache: &Path, request: &str) -> Frame {
  let mut child = Command::new(bin)
    .args(["daylight", request])
    .env("XDG_CACHE_HOME", cache)
    .env("XDG_SESSION_TYPE", "x11")
    .env_remove("DISPLAY")
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
  let mut output = Vec::new();
  child
    .stdout
    .take()
    .unwrap()
    .read_to_end(&mut output)
    .unwrap();
  let mut status = 0;
  let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
  // SAFETY: wait for this specific child, with writable output buffers.
  let pid = unsafe { libc::wait4(child.id() as i32, &mut status, 0, usage.as_mut_ptr()) };
  assert_eq!(pid, child.id() as i32);
  assert_eq!(status, 0);
  // SAFETY: wait4 returned the child's PID and filled the usage record.
  let usage = unsafe { usage.assume_init() };
  let us = |t: libc::timeval| t.tv_sec * 1_000_000 + t.tv_usec;
  let result: serde_json::Value = serde_json::from_slice(&output).unwrap();
  Frame {
    cpu_us: us(usage.ru_utime) + us(usage.ru_stime),
    rss_kib: usage.ru_maxrss,
    next: result["next"].as_i64().unwrap(),
  }
}

#[test]
#[ignore = "full resolution CPU, wall time and peak RSS benchmark"]
fn scheduled_frames() {
  let baseline = env::var_os("DAYLIGHT_BASELINE");
  let available = baseline.as_ref().map(|bin| catalog(Path::new(bin)));
  let current = env::var_os("DAYLIGHT_BIN").unwrap_or_else(|| "target/release/dayridge".into());
  println!("width,scene,pass,wall_ms,cpu_ms,rss_kib");
  for (width, height) in [(1920, 1080), (3840, 2160), (5120, 1440)] {
    for source in super::SCENES {
      if available.as_ref().is_some_and(|ids| counterpart(source, ids) != source) {
        continue;
      }
      let label = format!(
        "{width},{}",
        source.strip_prefix("scene:").unwrap_or("alpine")
      );
      let root = tempfile::tempdir().unwrap();
      let cache = root.path().join("current");
      let old = root.path().join("old");
      for (pass, time) in [("cold", 1718971200000_i64), ("warm", 1718971800000)] {
        let req = json!({"time":time,"latitude":55,"longitude":12,"source":source,
          "scheduled":true,"preview":false,"displays":[{"name":"TEST","width":width,"height":height}]}).to_string();
        if let Some(bin) = &baseline {
          run(Path::new(bin), &old, &req, &format!("{label},base-{pass}"));
        }
        run(
          Path::new(&current),
          &cache,
          &req,
          &format!("{label},{pass}"),
        );
        // A full-image decode in the parent inflates later children's
        // pre-exec peak RSS. Compare scanlines with bounded memory.
        let image = |dir: &Path| {
          let file = std::fs::File::open(dir.join("qs-daylight/frame.png")).unwrap();
          let reader = png::Decoder::new(file).read_info().unwrap();
          let info = reader.info();
          assert_eq!((info.width, info.height), (width, height));
          assert_eq!(info.color_type, png::ColorType::Rgb);
          assert_eq!(info.bit_depth, png::BitDepth::Eight);
          reader
        };
        let mut frame = image(&cache);
        if baseline.is_some() {
          let mut reference = image(&old);
          for row in 0..height {
            assert!(
              frame.next_row().unwrap().unwrap().data()
                == reference.next_row().unwrap().unwrap().data(),
              "{label} {pass} row {row}"
            );
          }
          drop(reference);
          discard_frame(&old);
        }
        drop(frame);
        discard_frame(&cache);
      }
    }
  }
}

// Unlike scheduled_frames, compare costs across changes to the artwork.
// Alternate the order of each pair to reduce CPU frequency bias.
#[test]
#[ignore = "paired Fuji CPU, wall time and peak RSS benchmark"]
fn fuji_frames() {
  compare(
    &["scene:fuji"],
    4,
    &[
      ("", "", 0),
      ("2026-04-11", "sun", 6),
      ("2026-01-21", "cloud-snow", 1),
      ("2026-07-20", "cloud-sun", 3),
      ("2026-10-20", "moon", 11),
    ],
  );
}

#[test]
#[ignore = "paired gallery CPU, wall time and peak RSS benchmark"]
fn landscape_frames() {
  let selected = env::var("DAYLIGHT_SCENES").ok();
  let scenes: Vec<_> = super::SCENES
    .into_iter()
    .filter(|source| {
      let label = source.strip_prefix("scene:").unwrap_or("alpine");
      selected
        .as_ref()
        .map_or(true, |ids| ids.split(',').any(|id| id == label))
    })
    .collect();
  assert!(!scenes.is_empty());
  let samples = if env::var_os("DAYLIGHT_WEATHER").is_some() {
    [
      ("2026-07-21", "cloud-sun", 0),
      ("2026-01-21", "cloud-snow", 1),
    ]
  } else {
    [("", "", 0), ("2026-10-17", "sun", -6)]
  };
  compare(&scenes, 2, &samples);
}

#[test]
#[ignore = "paired clear frames 10 minutes after fog lifts"]
fn clearing_frames() {
  paired(
    &["", "scene:fuji", "scene:milford", "scene:highlands"],
    4,
    &[("", "", -4), ("", "sun", -4), ("2026-10-17", "sun", -4)],
    Some("mist"),
  );
}

#[test]
#[ignore = "paired frames 10 minutes into a cloud transition"]
fn cloud_frames() {
  paired(
    &["", "scene:fuji", "scene:milford", "scene:highlands"],
    4,
    &[
      ("", "", -4),
      ("", "sun", -4),
      ("2026-10-17", "sun", -4),
      ("", "cloud", -4),
      ("", "moon", -12),
    ],
    Some("clouds"),
  );
}

#[test]
#[ignore = "paired low sunlight frames after rain"]
fn rainbow_frames() {
  paired(
    &["", "scene:fuji", "scene:milford", "scene:highlands"],
    4,
    &[("", "", -6), ("", "sun", -6), ("", "cloud-sun", -6)],
    Some("last-rain"),
  );
}

#[test]
#[ignore = "paired cold sunrise frames"]
fn pillar_frames() {
  paired(
    &[
      "scene:fuji",
      "scene:zhangjiajie",
      "scene:anse",
      "scene:bora-bora",
    ],
    4,
    &[("", "", -7), ("", "sun", -7), ("", "cloud-sun", -7)],
    Some("pillar"),
  );
}

#[test]
#[ignore = "paired active, partly cloudy and quiet aurora nights"]
fn aurora_frames() {
  compare(
    &["scene:lofoten", "scene:jokulsarlon"],
    6,
    &[
      ("2026-06-24", "", 60),
      ("", "cloud-moon", 60),
      ("2026-06-25", "", 84),
    ],
  );
}

#[test]
#[ignore = "paired humid mountain dawn frames"]
fn inversion_frames() {
  paired(
    &["", "scene:fuji", "scene:milford", "scene:highlands"],
    4,
    &[("", "", -7), ("", "sun", -7), ("", "cloud-sun", -7)],
    Some("inversion"),
  );
}

#[test]
#[ignore = "paired thunderstorm frames"]
fn lightning_frames() {
  compare(
    &["", "scene:fuji", "scene:zhangjiajie"],
    4,
    &[
      ("", "", -12),
      ("2026-01-15", "cloud-lightning", -12),
      ("2026-07-15", "cloud-lightning", 0),
    ],
  );
}

fn compare(scenes: &[&str], runs: usize, samples: &[(&str, &str, i64)]) {
  paired(scenes, runs, samples, None)
}

fn paired(scenes: &[&str], runs: usize, samples: &[(&str, &str, i64)], history: Option<&str>) {
  let baseline = env::var_os("DAYLIGHT_BASELINE").expect("set DAYLIGHT_BASELINE to the old binary");
  let available = catalog(Path::new(&baseline));
  let current = env::var_os("DAYLIGHT_BIN").unwrap_or_else(|| "target/release/dayridge".into());
  println!("width,scene,pass,season,build,wall_ms,cpu_ms,rss_kib");
  for (width, height) in [(1920, 1080), (3840, 2160), (5120, 1440)] {
    for source in scenes {
      let root = tempfile::tempdir().unwrap();
      let scene = source.strip_prefix("scene:").unwrap_or("alpine");
      let mut builds = [("base", &baseline), ("current", &current)];
      for pass in 0..runs {
        for &(date, weather, hour) in samples {
          let mut request = json!({
            "time":1782043200000_i64 + hour * 3600000, "latitude":45, "longitude":0,
            "source":source, "preview":false, "scheduled":true,
            "displays":[{"name":"TEST","width":width,"height":height}]
          });
          if !date.is_empty() {
            request["seasonDate"] = json!(date);
          }
          if !weather.is_empty() {
            request["weather"] = json!(weather);
          }
          if let Some(kind) = history.filter(|_| !weather.is_empty()) {
            let stamp = request["time"].as_i64().unwrap() / 1000 - 600;
            request["observation"] = json!([stamp, "Test"]);
            request["temperatureC"] = json!(match kind {
              "pillar" => -12,
              "inversion" => 2,
              _ => 7,
            });
            if matches!(kind, "pillar" | "inversion") {
              request["humidity"] = json!(95);
            }
            for (name, _) in builds
              .iter()
              .filter(|_| !matches!(kind, "pillar" | "inversion"))
            {
              let dir = root.path().join(name).join("qs-daylight");
              std::fs::create_dir_all(&dir).unwrap();
              let state = if kind == "last-rain" {
                std::fs::write(dir.join("clouds.json"), json!({"city":"Test","start":stamp-900,"observed":stamp-900,"from":0.916,"to":0.916}).to_string()).unwrap();
                json!([stamp - 900, "Test", 0.72])
              } else if kind == "clouds" {
                let cover = if weather == "cloud" { 0. } else { 0.88 };
                json!({"city":"Test","start":stamp-1200,"observed":stamp-1200,"from":cover,"to":cover})
              } else {
                json!({
                  "city":"Test","stamp":stamp-1200,"initial_c":5,"cleared":0,"rate":0
                })
              };
              std::fs::write(dir.join(format!("{kind}.json")), state.to_string()).unwrap();
            }
          }
          let req = request.to_string();
          request["source"] = json!(counterpart(source, &available));
          let base = request.to_string();
          let date = if matches!(
            history,
            Some("clouds" | "last-rain" | "pillar" | "inversion")
          ) && date.is_empty()
            && !weather.is_empty()
          {
            weather
          } else if history.is_some() && weather.is_empty() {
            "default"
          } else {
            date
          };
          for (name, bin) in builds {
            let cache = root.path().join(name);
            run(
              Path::new(bin),
              &cache,
              if name == "base" { &base } else { &req },
              &format!("{width},{scene},{pass},{date},{name}"),
            );
            discard_frame(&cache);
          }
        }
        builds.reverse();
      }
    }
  }
}
