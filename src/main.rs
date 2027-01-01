const HELP: &str = "\
Dayridge — landscape rendering and Linux wallpapers

  dayridge scenes
  dayridge render SCENE OUTPUT.png [--size WIDTHxHEIGHT] [--at RFC3339]
                  [--location LAT,LON] [--season YYYY-MM-DD] [--weather ICON]
                  [--enable-effect NAME] [--disable-effect NAME]
                  [--show-place [CORNER]]
  dayridge choose /absolute/image [--output NAME] [--position fill|fit|stretch|center]
  dayridge random [/absolute/folder]
  dayridge previous | restore | status

Run dayridge scenes for scene IDs such as chongqing, angkor-wat and petra.
Render writes a 1920x1080 PNG by default, replacing OUTPUT.png.
It uses the current time and your time zone unless overridden.
Place: top-left, top-right, bottom-left, bottom-right (flag default), or off.
Effects: cloud-shadow, occlusion, aurora, moon-halo, silver-snow.
Repeat flags to override scene defaults for this render. Last flag wins.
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
