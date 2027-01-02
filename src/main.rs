const HELP: &str = "\
Dayridge — landscape rendering and Linux wallpapers

  dayridge scenes [--json]
  dayridge thumbnails --json [--scene ID ...] [--category ID] [--featured]
                      [--size WIDTHxHEIGHT] [--regenerate]
  dayridge render SCENE OUTPUT.png [--size WIDTHxHEIGHT] [--at RFC3339]
                  [--location LAT,LON] [--season YYYY-MM-DD] [--weather ICON]
                  [--enable-effect NAME] [--disable-effect NAME]
                  [--show-place [CORNER]]
  dayridge choose /absolute/image [--output NAME] [--position fill|fit|stretch|center]
  dayridge random [/absolute/folder]
  dayridge previous | restore | status
  dayridge thumbnails FOLDER URL ...  (configured wallpaper folder, JSON lines)

Run dayridge scenes for cel-shaded landscapes such as fuji and bora-bora.
Use scenes --json for categories and featured scenes. Thumbnail filters
intersect. Sizes: 160x90, 320x180 (default), 480x270, 640x360, 960x540.
Scene thumbnail exits: 0 success, 1 all failed, 2 invalid request, 4 partial.
Render writes a 1920x1080 PNG by default, replacing OUTPUT.png.
It uses the current time and your time zone unless overridden.
Omit --weather for the scene's clouds. Use sun or moon for a clear sky.
Place: top-left, top-right, bottom-left, bottom-right (flag default), or off.
Effects: cloud-shadow, occlusion, aurora, moon-halo, silver-snow, enhanced-lighting.
Enhanced lighting brightens sunlight and reflections on SDR displays (default on).
Repeat flags to override scene defaults for this render. Last flag wins.
Visibility depends on light, weather and terrain. Use silver-snow to light existing snow.
Weather: sun, moon, cloud, cloud-sun, cloud-moon, cloud-fog, cloud-rain,
         cloud-drizzle, cloud-snow, cloud-lightning.
Desktop commands use ~/wallpaper.png. See wiki/ for setup and examples.";

fn main() {
  let args: Vec<_> = std::env::args().skip(1).collect();
  let result = (|| {
    match args.as_slice() {
      [] => return Ok(println!("{HELP}")),
      [s] if s == "--help" || s == "-h" => return Ok(println!("{HELP}")),
      [s] if s == "--version" || s == "-V" => {
        println!("dayridge {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
      }
      [s] if s == "scenes" => {
        for name in dayridge::scenes() {
          println!("{name}");
        }
        return Ok(());
      }
      [s, flag] if s == "scenes" && flag == "--json" => {
        println!("{}", dayridge::catalogue());
        return Ok(());
      }
      [s, folder, ..] if s == "thumbnails" && !folder.starts_with('-') => {
        return dayridge::run(&args);
      }
      [s, rest @ ..] if s == "thumbnails" => {
        let batch = dayridge::thumbnails(rest).unwrap_or_else(|error| {
          eprintln!("{error}");
          std::process::exit(2);
        });
        println!("{}", serde_json::to_string(&batch)?);
        for error in &batch.errors {
          eprintln!("{}: {}", error.id, error.message);
        }
        if !batch.errors.is_empty() {
          std::process::exit(if batch.thumbnails.is_empty() { 1 } else { 4 });
        }
        return Ok(());
      }
      [s, rest @ ..] if s == "render" => return dayridge::export(rest),
      _ => {}
    }
    if args.iter().any(|a| a == "--skip-fullscreen") && dayridge::fullscreen()? {
      std::process::exit(3);
    }
    // Accept the same internal worker invocation as qs-backend.
    if matches!(args.as_slice(), [cmd, op, ..] if cmd == "wallpaper" && op == "--raster") {
      return dayridge::run(&args[1..]);
    }
    dayridge::run(&args)
  })();
  if let Err(error) = result {
    eprintln!("{error}");
    std::process::exit(1);
  }
}
