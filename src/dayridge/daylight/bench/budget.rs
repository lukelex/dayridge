//! Release-only comparisons. Always build the pinned revision from Git.
use super::super::{clouds, fog, rain_history, snow, Request};
use super::Frame;
use serde_json::json;
use std::{
  fs,
  path::{Path, PathBuf},
  process::{Command, Stdio},
};

const FIXED: &str = "c812e664f5d8f8e9c5ca2abc34ba3b4489938341";
const IMPORT: &str = "7857b0037adfc7a938827bc2cbd269119d0415dd";
const SIZES: [(u32, u32); 3] = [(1920, 1080), (3840, 2160), (5120, 1440)];

fn measure(bin: &Path, cache: &Path, request: &str) -> Frame {
  let frame = super::measure(bin, cache, request);
  super::discard_frame(cache);
  frame
}

fn daily_frames(source: &str, ambient: bool, start: i64, latitude: f64) -> usize {
  use super::super::{next_frame, solar};
  let mut r: Request = serde_json::from_value(json!({
    "source":source, "time":start, "latitude":latitude, "longitude":0,
    "scheduled":true, "preview":false, "ambient":ambient
  }))
  .unwrap();
  let mut count = 0;
  while r.time < start + 86_400_000 {
    let next = next_frame(&r, solar(&r, r.time).unwrap().0).unwrap();
    assert!(
      next > r.time && count < 1440,
      "invalid schedule for {source:?}"
    );
    count += 1;
    r.time = next;
  }
  count
}

#[test]
fn daylight_budget_daily_frames() {
  // Counts from c812e664: normal, ambient water, ambient aurora.
  // Keep the scene groups independent of the renderer's current shore rules.
  for (date, lat, limits) in [
    ("2026-03-20", 45., [361, 382, 443]),
    ("2026-06-21", 0., [305, 326, 389]),
    ("2026-06-21", 68., [605, 605, 605]),
    ("2026-12-21", 68., [512, 544, 644]),
    ("2026-12-21", -45., [415, 427, 463]),
  ] {
    let start = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
      .unwrap()
      .and_hms_opt(0, 0, 0)
      .unwrap()
      .and_utc()
      .timestamp_millis();
    for source in super::super::SCENES {
      let ambient_limit = match source {
        "scene:chongqing" | "scene:angkor-wat" | "scene:golden-gate" | "scene:rio-de-janeiro" => limits[1],
        "scene:kinderdijk" | "scene:venice" | "scene:hong-kong" => limits[1],
        "scene:lofoten" | "scene:jokulsarlon" | "scene:kirkjufell" => limits[2],
        "scene:mont-saint-michel" | "scene:lake-tekapo" | "scene:salar-de-uyuni" => limits[1],
        "scene:santorini" | "scene:ha-long-bay" | "scene:moraine-lake" | "scene:gasadalur" => limits[1],
        "" | "scene:anse" | "scene:iguazu" | "scene:fuji" | "scene:reynisfjara"
        | "scene:bora-bora" | "scene:milford" | "scene:highlands" | "scene:patagonia"
        | "scene:algonquin" | "scene:geiranger" => limits[1],
        _ => limits[0],
      };
      for (ambient, limit) in [(false, limits[0]), (true, ambient_limit)] {
        let count = daily_frames(source, ambient, start, lat);
        assert!(
          count <= limit,
          "{source:?} {date} latitude={lat} ambient={ambient}: {count} frames exceeds {limit}"
        );
      }
    }
  }
}

// Use the same observations and cache writers as the scheduled renderer.
// Previous observations are prepared outside the timed process.
fn weather_cases(source: &str) -> Vec<(&'static str, serde_json::Value, &'static str)> {
  let mut cases = vec![];
  let mut add = |name, hour: i64, icon: &str, temp: i32, previous| {
    let time = 1782043200000_i64 + hour * 3600000;
    cases.push((
      name,
      json!({
        "source":source, "scheduled":true, "preview":false, "time":time,
        "latitude":45, "longitude":0, "weather":icon,
        "temperatureC":temp, "humidity":95, "observation":[time/1000 - 600, "Test"]
      }),
      previous,
    ));
  };
  let terrain = super::super::Terrain::new(source);
  if terrain.effects().cloud_shadow {
    add("cloud-shadow", -4, "cloud-sun", 20, "");
  }
  if super::super::sheltered_water(terrain) {
    add("water-shadow", -4, "sun", 15, "");
  }
  match source {
    "" => {
      add("fog", -4, "cloud-fog", 5, "");
      add("inversion", -7, "sun", 2, "");
      add("clouds-clearing", -4, "sun", 18, "cloud");
    }
    "scene:fuji" => {
      add("lightning", -12, "cloud-lightning", 16, "");
      add("snow", 0, "cloud-snow", -8, "cloud-snow");
      add("pillar", -7, "sun", -12, "");
    }
    "scene:golden-gate" => add("fog", -4, "cloud-fog", 12, ""),
    "scene:dolomites" => add("sunlit-edges", -7, "sun", 14, ""),
    "scene:iguazu" => add("rainbow", -6, "sun", 21, "cloud-rain"),
    "scene:milford" => {
      add("mist", -4, "sun", 7, "cloud-fog");
      add("rainbow", -6, "sun", 15, "cloud-rain");
    }
    "scene:bora-bora" => {
      add("rain", 0, "cloud-rain", 26, "");
      add("clouds-forming", -4, "cloud", 26, "sun");
    }
    "scene:lofoten" | "scene:jokulsarlon" | "scene:kirkjufell" => add("aurora", 60, "moon", 8, ""),
    "scene:mount-bromo" => add("inversion", -7, "sun", 2, ""),
    _ => (),
  }
  cases
}

fn seed_weather(cache: &Path, request: &serde_json::Value, previous: &str) {
  let dir = cache.join("qs-daylight");
  fs::create_dir_all(&dir).unwrap();
  let mut r: Request = serde_json::from_value(request.clone()).unwrap();
  r.time -= 1_200_000;
  r.observation.as_mut().unwrap().0 -= 1200;
  r.weather = previous.into();
  rain_history(&r, &dir);
  snow::load(&r, &dir);
  fog::remaining(&r, &dir);
  clouds::load(&r, &dir);
}

#[test]
fn weather_cases_activate_the_expected_effects() {
  use super::super::{solar, sun_pillar, Terrain, Weather, SCENES};
  let mut count = 0;
  for source in SCENES {
    for (name, request, previous) in weather_cases(source) {
      let cache = tempfile::tempdir().unwrap();
      let dir = cache.path().join("qs-daylight");
      fs::create_dir_all(&dir).unwrap();
      if !previous.is_empty() {
        seed_weather(cache.path(), &request, previous);
      }
      let r: Request = serde_json::from_value(request).unwrap();
      let (alt, hour) = solar(&r, r.time).unwrap();
      let terrain = Terrain::new(source);
      let weather = Weather::from_icon(&r.weather);
      let cover = clouds::load(&r, &dir).unwrap();
      let direct = 1. - cover;
      let active = match name {
        "sunlit-edges" => (6.0..16.0).contains(&alt) && direct == 1.,
        "water-shadow" => {
          let ridges: Vec<_> = (0..160).map(|i| terrain.ridges(i as f64 / 160.)).collect();
          super::super::water_shade(terrain, &ridges, 1., alt, hour, cover)
            .iter().any(|&reach| reach > 0.055)
        }
        "cloud-shadow" => {
          if matches!(terrain, Terrain::Serengeti | Terrain::Provence | Terrain::Dolomites) {
            use super::super::{shore::{GroundShadow, Shore}, View};
            let view = View::new(320, 180, terrain);
            let art = Shore::new(terrain, &view, 320, [1.; 3], 1., 0., 0.).unwrap();
            assert!(GroundShadow::new(terrain, &art, &view, hour, alt, cover).is_some());
          }
          clouds::Shadow::new(terrain, cover, alt, hour, 0.).is_some()
        }
        "fog" => weather.fog > 0.,
        "rain" => weather.rain > 0.,
        "lightning" => {
          super::super::lightning::Storm::new(
            &r.weather,
            terrain,
            &super::super::View::new(160, 90, terrain),
            160,
            0.,
          )
          .is_some()
            && alt < 0.
        }
        "snow" => weather.snow && snow::load(&r, &dir).unwrap().open > 0.15,
        "mist" => fog::remaining(&r, &dir) > 0.,
        "inversion" => fog::inversion(&r, terrain, alt, hour, direct) > 0.,
        "pillar" => sun_pillar(&r, alt, direct) > 0.,
        "rainbow" => rain_history(&r, &dir).1 > 0. && alt > 0. && alt < 32.,
        "clouds-clearing" | "clouds-forming" => cover > 0. && cover < 0.88,
        "aurora" => !terrain.aurora(alt, direct, 1., r.time, 64).is_empty(),
        _ => panic!("missing activation check for {name}"),
      };
      assert!(active, "{source} {name} at altitude {alt}, cover {cover}");
      count += 1;
    }
  }
  assert_eq!(count, 43);
}

// Read only at replay boundaries. This includes the display and every other
// application, so it is diagnostic and cannot decide a renderer regression.
fn battery_uwh(dir: &Path) -> u64 {
  let read = |name| fs::read_to_string(dir.join(name)).unwrap();
  assert_eq!(
    read("status").trim(),
    "Discharging",
    "battery must be discharging"
  );
  read("energy_now").trim().parse().unwrap()
}

#[test]
#[ignore = "replay weather frames with optional whole-system discharge readings"]
fn weather_replay() {
  let battery = std::env::var_os("DAYLIGHT_BATTERY").map(PathBuf::from);
  let bin = Path::new("target/release/dayridge");
  let start = std::time::Instant::now();
  let before = battery.as_deref().map(battery_uwh);
  let mut total = 0;
  let mut frames = 0;
  let mut peak = 0;
  println!("scene,case,width,pass,cpu_us,rss_kib");
  for source in super::super::SCENES {
    for (case, mut request, previous) in weather_cases(source) {
      for (w, h) in SIZES {
        let cache = tempfile::tempdir().unwrap();
        request["displays"] = json!([{"name":"TEST","width":w,"height":h}]);
        let payload = request.to_string();
        for pass in 0..3 {
          if !previous.is_empty() {
            seed_weather(cache.path(), &request, previous);
          }
          let frame = measure(bin, cache.path(), &payload);
          assert!(frame.next > request["time"].as_i64().unwrap());
          let scene = source.strip_prefix("scene:").unwrap_or("alpine");
          println!(
            "{scene},{case},{w},{pass},{},{}",
            frame.cpu_us, frame.rss_kib
          );
          total += frame.cpu_us;
          peak = peak.max(frame.rss_kib);
          frames += 1;
        }
      }
    }
  }
  let elapsed = start.elapsed();
  println!("{frames} frames in {elapsed:?}, {total} CPU us, {peak} KiB peak RSS");
  if let (Some(dir), Some(initial)) = (battery, before) {
    let used = initial
      .checked_sub(battery_uwh(&dir))
      .expect("battery energy increased");
    println!("Whole-system discharge: {used} µWh");
  }
}

fn release(dir: &Path, target: &Path, dest: &Path) {
  let bin = if dir.join("src/main.rs").exists() && !dir.join("src/bin/qs-wallpaper.rs").exists() {
    "dayridge"
  } else {
    "qs-wallpaper"
  };
  let status = Command::new(env!("CARGO"))
    .current_dir(dir)
    .args([
      "build",
      "--locked",
      "--release",
      "--bin",
      bin,
      "--target-dir",
    ])
    .arg(target)
    .status()
    .unwrap();
  assert!(
    status.success(),
    "release build failed in {}",
    dir.display()
  );
  fs::copy(target.join("release").join(bin), dest).unwrap();
}

fn checkout(root: &Path, revision: &str) -> PathBuf {
  let dir = root.join(revision);
  fs::create_dir(&dir).unwrap();
  let mut git = Command::new("git");
  let original = matches!(revision, FIXED | IMPORT);
  if original {
    let repo = std::env::var_os("DAYRIDGE_DOTFILES")
      .expect("set DAYRIDGE_DOTFILES to the full source checkout");
    git
      .current_dir(Path::new(&repo).join("linux/config"))
      .args([
        "archive",
        revision,
        "quickshell",
        "system-settings/schema.json",
        "hypr/lock-quotes.txt",
      ]);
  } else {
    git.args(["archive", revision]);
  }
  let mut archive = git.stdout(Stdio::piped()).spawn().unwrap();
  // Use fresh mtimes: Cargo shares the dependency cache between revisions.
  let status = Command::new("tar")
    .current_dir(&dir)
    .arg("-xm")
    .stdin(archive.stdout.take().unwrap())
    .status()
    .unwrap();
  assert!(archive.wait().unwrap().success() && status.success());
  if original {
    dir.join("quickshell")
  } else {
    dir
  }
}

// Only exempt the reviewed playback timer when its lifecycle still matches.
fn check_preview(player: &str, gallery: &str) -> bool {
  let start = "functionstart(){if(!allowed||busy||!browser.request||!browser.selectedFrame";
  let play = ")returnoriginal=browser.requestsource=browser.scenehour=0playing=truenext()}";
  let current_frame = gallery.contains("readonlypropertystringselectedFrame:loaded===request?sample:\"\"")
    && player.contains(&format!("{start}{play}"));
  player.contains("propertyboolplaying:falsepropertyint")
    && player.contains("onCurrentChanged:if(!current)stop()functionstop(){playing=false")
    && (current_frame || player.contains(&format!("{start}||browser.request!==browser.loaded{play}")))
    && player.contains("if(hour===24){stop();return}")
    && player.matches("playing=").count() == 2
    && player.matches("start(").count() == 1
    && player.contains(PREVIEW)
    && gallery.contains("onClicked:{if(playback.playing)playback.stop()elseplayback.start()}")
    && gallery.matches("playback.start").count() == 1
    && !gallery.contains("playback.playing=")
}

const PREVIEW: &str = "Timer{running:playback.playinginterval:833repeat:trueonTriggered:playback.next()}";

#[test]
fn preview_requires_a_click_and_stops_with_playback() {
  let player = concat!(
    "propertyboolplaying:falsepropertyinthour:0",
    "onCurrentChanged:if(!current)stop()functionstop(){playing=false}",
    "functionstart(){if(!allowed||busy||!browser.request||!browser.selectedFrame||",
    "browser.request!==browser.loaded)returnoriginal=browser.request",
    "source=browser.scenehour=0playing=truenext()}",
    "functionnext(){if(hour===24){stop();return}}",
    "Timer{running:playback.playinginterval:833repeat:trueonTriggered:playback.next()}"
  );
  let gallery = "onClicked:{if(playback.playing)playback.stop()elseplayback.start()}";
  assert!(check_preview(player, gallery));
  let indirect = player.replace("||browser.request!==browser.loaded", "");
  assert!(!check_preview(&indirect, gallery));
  let guarded = format!("readonlypropertystringselectedFrame:loaded===request?sample:\"\"{gallery}");
  assert!(check_preview(&indirect, &guarded));
  assert!(!check_preview(&indirect, &guarded.replace("loaded===request", "true")));
  for (from, to) in [
    ("playing:false", "playing:true"),
    ("playing=false", "playing=true"),
    ("running:playback.playing", "running:true"),
    ("stop();return", "return"),
  ] {
    assert!(!check_preview(&player.replace(from, to), gallery));
  }
  assert!(!check_preview(player, &format!("{gallery}Component.onCompleted:playback.start()")));

  let tmp = tempfile::tempdir().unwrap();
  let dir = tmp.path();
  fs::create_dir(dir.join("plugins")).unwrap();
  fs::write(dir.join("plugins/Wallpapers.qml"), "Timer { interval: 60000 }").unwrap();
  let path = dir.join("DaylightGallery.qml");
  let debounce = "Timer{onTriggered:{if(!gallery.request||samples.running||viewer.visible)return}}";
  fs::write(&path, debounce).unwrap();
  let baseline = timers(dir);
  fs::write(&path, format!("{gallery}{}", debounce.replace(")return", "||playback.playing)return"))).unwrap();
  fs::write(dir.join("DaylightPlayback.qml"), player).unwrap();
  assert_eq!(timers(dir), baseline);
  fs::write(dir.join("DaylightPlayback.qml"), format!("{player}{PREVIEW}")).unwrap();
  assert_ne!(timers(dir), baseline);
  fs::write(dir.join("DaylightPlayback.qml"), player).unwrap();
  fs::write(dir.join("plugins/Wallpapers.qml"), "Timer { interval: 1000 }").unwrap();
  assert_ne!(timers(dir), baseline);
}

#[test]
fn catalogue_actions_do_not_mask_idle_wakeups() {
  let tmp = tempfile::tempdir().unwrap();
  let dir = tmp.path();
  fs::create_dir(dir.join("plugins")).unwrap();
  fs::write(dir.join("plugins/Wallpapers.qml"), "").unwrap();
  let gallery = dir.join("DaylightGallery.qml");
  let catalogue = dir.join("DaylightCatalogue.qml");
  let debounce = r#"Timer { id: debounce; interval: 150
    onTriggered: { samples.command = gallery.command("daylightGallery", samples.key) } }"#;
  fs::write(&gallery, debounce).unwrap();
  let baseline = timers(dir);
  let current = format!(r#"
    readonly property bool active: visible && library.browsing && scenes.length > 0
    DaylightCatalogue {{ id: catalogue objectName: "daylightCatalogue" active: gallery.active }}
    function switchView(next, filter = "") {{
      if (discovering) discoverOffset = viewport.contentY - viewport.originY
      category = filter
      mode = next
      search.clear()
      reposition.restart()
    }}
    onClicked: gallery.switchView(index)
    onClicked: {{ gallery.switchView(2, section.modelData.id) }}
    onClicked: catalogue.retry()
    {REPOSITION}
    {}"#, debounce.replace("daylightGallery", "daylight"));
  let batch = format!(r#"
    readonly property bool busy: metadata.running || pictures.running || delay.running
    readonly property string batch: active && entries ? JSON.stringify([size, requested]) : ""
    onBatchChanged: {{
      if (entries) problem = ""
      if (batch) delay.restart()
      else delay.stop()
    }}
    {THUMBNAILS}
    function retry() {{ if (!entries) load() else {{ problem = ""; delay.restart() }} }}
    onExited: (code, status) => {{
      if (batch !== catalogue.batch) {{ if (catalogue.batch) delay.restart(); return }}
    }}"#);
  fs::write(&gallery, &current).unwrap();
  fs::write(&catalogue, &batch).unwrap();
  assert_eq!(timers(dir), baseline);
  for (path, source, from, to) in [
    (&gallery, &current, "interval: 16", "interval: 16 repeat: true"),
    (&gallery, &current, "interval: 150", "interval: 15"),
    (&gallery, &current, "visible && library.browsing", "true"),
    (&gallery, &current, "onClicked: gallery", "onWidthChanged: gallery"),
    (&gallery, &current, "onClicked: catalogue", "onVisibleChanged: catalogue"),
    (&catalogue, &batch, "interval: 100", "interval: 100 running: true"),
    (&catalogue, &batch, "active && entries", "entries"),
    (&catalogue, &batch, "delay.stop()", "delay.restart()"),
  ] {
    fs::write(path, source.replace(from, to)).unwrap();
    assert_ne!(timers(dir), baseline, "{to}");
    fs::write(path, source).unwrap();
  }
  fs::write(&catalogue, format!("{batch}{THUMBNAILS}")).unwrap();
  assert_ne!(timers(dir), baseline);
}

const REPOSITION: &str = r#"Timer {
    id: reposition
    interval: 16
    onTriggered: {
      const view = gallery.viewport
      if (!gallery.active || view.moving) return
      const top = filters.mapToItem(view.contentItem, 0, 0).y - 12
      const target = gallery.discovering && gallery.discoverOffset >= 0
        ? view.originY + gallery.discoverOffset : Math.min(top, view.contentY)
      view.contentY = Math.max(view.originY, Math.min(target, view.originY + view.contentHeight - view.height))
    }
  }"#;

const THUMBNAILS: &str = r#"Timer {
    id: delay
    interval: 100
    onTriggered: {
      if (!catalogue.batch || pictures.running) return
      const keys = catalogue.requested.filter(k => !catalogue.images[k])
      if (!keys.length) return
      const args = ["timeout", "-k", "2", "45", catalogue.studio, "thumbnails", "--json", "--size", catalogue.size]
      for (const k of keys) args.push("--scene", catalogue.entries.byKey[k].id)
      pictures.batch = catalogue.batch
      pictures.command = args
      pictures.running = true
    }
  }"#;

fn compact_qml(source: &str) -> String {
  source.split_whitespace().collect()
}

// Review both ends of the one-shots. An extra caller, a changed gate or a
// modified timer body must leave the timer visible to the historical diff.
fn interactive_catalogue(gallery: &str, catalogue: &str) -> bool {
  gallery.contains("readonlypropertyboolactive:visible&&library.browsing&&scenes.length>0")
    && gallery.contains(r#"DaylightCatalogue{id:catalogueobjectName:"daylightCatalogue"active:gallery.active"#)
    && gallery.contains(concat!(
      r#"functionswitchView(next,filter=""){"#,
      "if(discovering)discoverOffset=viewport.contentY-viewport.originY",
      "category=filtermode=nextsearch.clear()reposition.restart()}"
    ))
    && gallery.matches("reposition.").count() == 1
    && gallery.matches("switchView(").count() == 3
    && gallery.contains("onClicked:gallery.switchView(index)")
    && (gallery.contains("onClicked:{gallery.switchView(2,section.modelData.id)")
      || gallery.contains("onClicked:{gallery.switchView(DaylightGallery.AllScenes,section.modelData.id)"))
    && gallery.matches("catalogue.retry").count() == 1
    && gallery.contains("onClicked:catalogue.retry()")
    && catalogue.contains(r#"readonlypropertystringbatch:active&&entries?JSON.stringify([size,requested]):"""#)
    && catalogue.contains(r#"onBatchChanged:{if(entries)problem=""if(batch)delay.restart()elsedelay.stop()}"#)
    && catalogue.contains(r#"functionretry(){if(!entries)load()else{problem="";delay.restart()}}"#)
    && catalogue.matches("retry(").count() == 1
    && catalogue.contains(concat!(
      "onExited:(code,status)=>{if(batch!==catalogue.batch){",
      "if(catalogue.batch)delay.restart();return}"
    ))
    && catalogue.contains("readonlypropertyboolbusy:metadata.running||pictures.running||delay.running")
    && catalogue.matches("delay.").count() == 5
}

fn timers(dir: &Path) -> Vec<String> {
  let mut blocks = vec![];
  let preview = dir.join("DaylightPlayback.qml").exists();
  let catalogue = dir.join("DaylightCatalogue.qml");
  let interactive = catalogue.exists() && interactive_catalogue(
    &compact_qml(&fs::read_to_string(dir.join("DaylightGallery.qml")).unwrap()),
    &compact_qml(&fs::read_to_string(catalogue).unwrap()),
  );
  let files = fs::read_dir(dir)
    .unwrap()
    .map(|entry| entry.unwrap().path());
  let mut plugin = dir.join("plugins/Wallpapers.qml");
  if !plugin.exists() {
    plugin = dir.join("../pickbolt/plugins/Wallpapers.qml");
  }
  for path in files.chain([plugin]) {
    let name = path.file_name().unwrap().to_str().unwrap();
    if !name.ends_with(".qml") || !(name.starts_with("Wallpaper") || name.starts_with("Daylight")) {
      continue;
    }
    let source = fs::read_to_string(&path).unwrap();
    for line in source
      .lines()
      .filter(|s| s.contains("property bool scheduled:"))
    {
      blocks.push(line.trim().into());
    }
    let mut compact = compact_qml(&source);
    if interactive && name == "DaylightCatalogue.qml" {
      // Tracking the requested keys changes result handling only.
      compact = compact.replacen(
        "pictures.batch=catalogue.batchpictures.pending=newSet(keys)pictures.command=args",
        "pictures.batch=catalogue.batchpictures.command=args",
        1,
      );
      compact = compact.replacen(&compact_qml(THUMBNAILS), "", 1);
    }
    if interactive && name == "DaylightGallery.qml" {
      compact = compact.replacen(&compact_qml(REPOSITION), "", 1);
      // The standalone CLI renamed the preview action; the debounce is unchanged.
      compact = compact.replacen(
        r#"samples.command=gallery.command("daylight",samples.key)"#,
        r#"samples.command=gallery.command("daylightGallery",samples.key)"#,
        1,
      );
    }
    if name == "DaylightPlayback.qml" {
      let gallery = fs::read_to_string(dir.join("DaylightGallery.qml")).unwrap();
      let gallery: String = gallery.split_whitespace().collect();
      assert!(check_preview(&compact, &gallery), "review preview timer and playback lifecycle");
      compact = compact.replacen(PREVIEW, "", 1);
    } else if preview && name == "DaylightGallery.qml" {
      compact = compact.replacen(
        "if(!gallery.request||samples.running||viewer.visible||playback.playing)return",
        "if(!gallery.request||samples.running||viewer.visible)return",
        1,
      );
    }
    for timer in compact.split("Timer{").skip(1) {
      let mut depth = 1;
      for (i, c) in timer.char_indices() {
        match c {
          '{' => depth += 1,
          '}' => depth -= 1,
          _ => (),
        }
        if depth == 0 {
          blocks.push(format!("{name}:{}", &timer[..i]));
          break;
        }
      }
      assert_eq!(depth, 0, "unclosed timer in {name}");
    }
  }
  blocks.sort();
  blocks
}

fn median(mut values: Vec<f64>) -> f64 {
  values.sort_by(f64::total_cmp);
  let mid = values.len() / 2;
  (values[mid] + values[(values.len() - 1) / 2]) / 2.
}

fn within_budget(samples: &[(Frame, Frame)]) -> bool {
  let cpu = median(
    samples
      .iter()
      .map(|(a, b)| b.cpu_us as f64 / a.cpu_us as f64)
      .collect(),
  );
  let rss = median(
    samples
      .iter()
      .map(|(a, b)| (b.rss_kib - a.rss_kib) as f64)
      .collect(),
  );
  println!("CPU {:+.2}%, peak RSS {rss:+.0} KiB", (cpu - 1.) * 100.);
  cpu <= 1.05 && rss <= 2048. && samples.iter().all(|(a, b)| b.next >= a.next)
}

#[test]
fn cumulative_limits_do_not_compound() {
  let fixed = Frame {
    cpu_us: 100_000,
    rss_kib: 40_000,
    next: 900_000,
  };
  let previous = Frame {
    cpu_us: 105_000,
    rss_kib: 42_048,
    ..fixed
  };
  assert!(within_budget(&[(fixed, previous)]));
  for candidate in [
    Frame {
      cpu_us: 105_001,
      ..previous
    },
    Frame {
      rss_kib: 42_049,
      ..previous
    },
  ] {
    assert!(within_budget(&[(previous, candidate)]));
    assert!(!within_budget(&[(fixed, candidate)]));
  }
  assert!(!within_budget(&[(
    fixed,
    Frame {
      next: fixed.next - 1,
      ..fixed
    }
  )]));
}

const LIGHTING: [(&str, i64); 5] = [
  ("dawn", 1773986400000),
  ("dusk", 1774029600000),
  ("noon", 1782043200000),
  ("night", 1713916800000),
  ("winter", 1713916800000),
];

// One render per landscape in gallery order. Prefer conditions that exercise
// the scene's distinctive materials, weather, reflections or lit landmarks.
const SMOKE: &[(&str, u32, &str)] = &[
  ("", 1920, "noon"),
  ("scene:anse", 3840, "noon"),
  ("scene:sossusvlei", 5120, "dusk"),
  ("scene:iguazu", 3840, "rainbow"),
  ("scene:zhangjiajie", 1920, "dawn"),
  ("scene:lofoten", 3840, "aurora"),
  ("scene:fuji", 1920, "snow"),
  ("scene:reynisfjara", 5120, "dusk"),
  ("scene:bora-bora", 3840, "night"),
  ("scene:dolomites", 1920, "sunlit-edges"),
  ("scene:milford", 5120, "mist"),
  ("scene:highlands", 3840, "cloud-shadow"),
  ("scene:tuscany", 5120, "dusk"),
  ("scene:patagonia", 3840, "winter"),
  ("scene:algonquin", 1920, "winter"),
  ("scene:geiranger", 5120, "winter"),
  ("scene:jokulsarlon", 1920, "aurora"),
  ("scene:arashiyama", 1920, "noon"),
  ("scene:grand-canyon", 3840, "dawn"),
  ("scene:kirkjufell", 5120, "aurora"),
  ("scene:mount-bromo", 1920, "inversion"),
  ("scene:lake-tekapo", 5120, "night"),
  ("scene:provence", 3840, "cloud-shadow"),
  ("scene:white-sands", 1920, "cloud-shadow"),
  ("scene:kilauea", 3840, "night"),
  ("scene:monument-valley", 5120, "dusk"),
  ("scene:serengeti", 5120, "cloud-shadow"),
  ("scene:cappadocia", 1920, "dawn"),
  ("scene:salar-de-uyuni", 5120, "dusk"),
  ("scene:mont-saint-michel", 3840, "night"),
  ("scene:bagan", 5120, "dawn"),
  ("scene:santorini", 1920, "dusk"),
  ("scene:ha-long-bay", 5120, "dawn"),
  ("scene:moraine-lake", 3840, "winter"),
  ("scene:meteora", 1920, "dusk"),
  ("scene:kyoto", 1920, "night"),
  ("scene:neuschwanstein", 3840, "winter"),
  ("scene:banaue", 5120, "cloud-shadow"),
  ("scene:gasadalur", 1920, "dusk"),
  ("scene:kinderdijk", 5120, "dawn"),
  ("scene:venice", 3840, "dusk"),
  ("scene:giza", 1920, "dusk"),
  ("scene:glenfinnan", 5120, "dawn"),
  ("scene:hong-kong", 3840, "night"),
  ("scene:chongqing", 3840, "night"),
  ("scene:angkor-wat", 1920, "dawn"),
  ("scene:great-wall", 5120, "dawn"),
  ("scene:petra", 1920, "dusk"),
  ("scene:golden-gate", 3840, "fog"),
  ("scene:shirakawa-go", 3840, "winter"),
  ("scene:rio-de-janeiro", 5120, "dusk"),
  ("scene:tigers-nest", 1920, "dawn"),
];

#[test]
fn smoke_covers_every_scene_once() {
  for source in super::super::SCENES {
    let mut selected = SMOKE.iter().filter(|entry| entry.0 == source);
    let &(_, width, case) = selected.next().unwrap_or_else(|| panic!("missing smoke case: {source}"));
    assert!(selected.next().is_none(), "duplicate smoke case: {source}");
    assert!(SIZES.iter().any(|&(w, _)| w == width), "{source}: invalid width {width}");
    let matches = LIGHTING.iter().filter(|c| c.0 == case).count()
      + weather_cases(source).iter().filter(|c| c.0 == case).count();
    assert_eq!(matches, 1, "{source}: expected one fixture for {case}");
  }
  assert_eq!(SMOKE.len(), super::super::SCENES.len(), "unknown smoke scene");
}

#[test]
#[ignore = "build historical releases and enforce the Daylight performance budget"]
fn daylight_budget() {
  smoke_covers_every_scene_once();
  daylight_budget_daily_frames();
  weather_cases_activate_the_expected_effects();
  let temp = tempfile::tempdir().unwrap();
  let root = temp.path();
  let parent = match Command::new("git")
    .args(["diff", "--quiet", "HEAD", "--", "."])
    .status()
    .unwrap()
    .code()
  {
    Some(0) => "HEAD^",
    Some(1) if std::env::var_os("GITHUB_ACTIONS").is_none() => "HEAD",
    Some(1) => panic!("CI must benchmark a clean Quickshell checkout"),
    _ => panic!("cannot determine the preceding revision"),
  };
  let previous = Command::new("git")
    .args(["rev-parse", "--verify", parent])
    .output()
    .unwrap();
  assert!(previous.status.success(), "fetch the full Git history");
  let previous = std::str::from_utf8(&previous.stdout).unwrap().trim();
  // The initial filtered tree predates Dayridge's Cargo manifest.
  let previous = if Command::new("git")
    .args(["cat-file", "-e", &format!("{previous}:Cargo.toml")])
    .status()
    .unwrap()
    .success()
  {
    previous
  } else {
    IMPORT
  };
  let target = std::env::current_dir()
    .unwrap()
    .join("target/daylight-budget");
  let candidate = root.join("candidate");
  release(Path::new("."), target.parent().unwrap(), &candidate);
  let mut references = Vec::new();
  for revision in [FIXED, previous] {
    let reference = root.join(format!("{revision}.bin"));
    if reference.exists() {
      continue;
    }
    let dir = checkout(root, revision);
    if matches!(revision, FIXED | IMPORT) {
      let repo = std::env::var_os("DAYRIDGE_DOTFILES").unwrap();
      assert_eq!(
        timers(&dir),
        timers(&Path::new(&repo).join("linux/config/quickshell")),
        "review idle wakeups vs {revision}"
      );
      release(&dir.join("backend"), &target, &reference);
    } else {
      release(&dir, &target, &reference);
    }
    fs::remove_dir_all(root.join(revision)).unwrap();
    println!("Comparing against {revision}");
    if Command::new("cmp")
      .arg("-s")
      .arg(&candidate)
      .arg(&reference)
      .status()
      .unwrap()
      .success()
    {
      println!("Identical release executables");
      fs::remove_file(&reference).unwrap();
      continue;
    }
    // The original dotfiles worker predates the standalone scenes command.
    let available = if matches!(revision, FIXED | IMPORT) {
      String::new()
    } else {
      super::catalog(&reference)
    };
    references.push((revision, reference, available));
  }
  let failures = check_budget(|smoke| compare(root, &candidate, &references, smoke));
  assert!(
    failures.is_empty(),
    "Daylight budget exceeded: {failures:#?}"
  );
}

fn check_budget(mut run: impl FnMut(bool) -> Vec<String>) -> Vec<String> {
  let mut failures = run(true);
  if !failures.is_empty() {
    eprintln!("Confirmed smoke failures: {failures:#?}. Running remaining cases.");
    failures.extend(run(false));
  }
  failures
}

#[test]
fn only_smoke_failures_expand_the_matrix() {
  assert!(check_budget(|smoke| {
    assert!(smoke);
    vec![]
  })
  .is_empty());
  let failures = check_budget(|smoke| {
    vec![if smoke { "sample" } else { "remaining" }.to_string()]
  });
  assert_eq!(failures, ["sample", "remaining"]);
}

fn compare(
  root: &Path,
  candidate: &Path,
  references: &[(&str, PathBuf, String)],
  smoke: bool,
) -> Vec<String> {
  let mut failures = Vec::new();
  for (revision, reference, available) in references {
    for source in super::super::SCENES {
      for (w, h) in SIZES {
        let mut cases = weather_cases(source);
        if source == "scene:fuji" {
          cases.push(("place", json!({
            "source":source, "time":1782043200000_i64, "latitude":0, "longitude":0,
            "scheduled":true, "preview":false, "showPlace":"bottom-right"
          }), ""));
        }
        for (case, time) in LIGHTING {
          let mut request = json!({
            "source":source, "time":time, "latitude":0, "longitude":0,
            "scheduled":true, "preview":false
          });
          if case == "winter" {
            request["seasonDate"] = json!("2026-01-15");
            request["weather"] = json!("moon");
          }
          cases.push((case, request, ""));
        }
        for (case, mut request, previous) in cases {
          if SMOKE.contains(&(source, w, case)) != smoke {
            continue;
          }
          request["displays"] = json!([{"name":"TEST","width":w,"height":h}]);
          let scratch = tempfile::tempdir_in(root).unwrap();
          let caches = [scratch.path().join("old"), scratch.path().join("new")];
          let payload = request.to_string();
          let mut old_request = request.clone();
          old_request["source"] = json!(super::counterpart(source, available));
          let old_payload = old_request.to_string();
          let scene = source.strip_prefix("scene:").unwrap_or("alpine");
          let label = format!("{revision} {scene} {w} {case}");
          let mut pairs = vec![];
          for pass in 0..18 {
            if !previous.is_empty() {
              for cache in &caches {
                seed_weather(cache, &request, previous);
              }
            }
            let old = || measure(reference, &caches[0], &old_payload);
            let new = || measure(candidate, &caches[1], &payload);
            let pair = if pass % 2 == 0 {
              (old(), new())
            } else {
              let b = new();
              (old(), b)
            };
            pairs.push(pair);
            if matches!(pass, 5 | 17) {
              print!("{label} n={} ", pairs.len());
              if within_budget(&pairs) {
                break;
              }
              if pass == 17 {
                failures.push(label.clone());
              }
            }
          }
        }
      }
    }
  }
  failures
}
