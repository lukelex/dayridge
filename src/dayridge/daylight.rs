use super::*;
use chrono::{DateTime, Datelike, Timelike};

#[cfg(test)]
mod bench;
mod catalogue;
pub use catalogue::catalogue;
mod cel;
mod ink;
mod paint;
mod clouds;
mod fog;
mod lightning;
mod illustration;
mod frame_png;
mod moonlight;
mod place;
mod relief;
mod season;
mod shore;
mod snow;
mod sunlight;
mod terrain;
mod thumbnails;
pub use thumbnails::{thumbnails, Thumbnail, ThumbnailBatch, ThumbnailError};
struct Landscape {
  id: &'static str,
  base: Color,
  shore: f64,
  snowline: f64,
  ridges: fn(f64) -> [f64; 5],
  render: Render,
  artwork: Option<&'static [u8]>,
}

#[derive(Clone, Copy, PartialEq)]
enum Artwork { Standard, Pillars, Falls, Dunes }

#[derive(Clone, Copy, PartialEq)]
enum Water { Plain, Reef(f64), Surf, Channel, Ice, Northern }

#[derive(Clone, Copy, PartialEq)]
enum Painter { Relief, Farmland, Mesas }

#[derive(Clone, Copy)]
struct Effects {
  cloud_shadow: bool,
  occlusion: bool,
  aurora: bool,
  moon_halo: bool,
  silver_snow: bool,
}

impl Effects {
  fn set(&mut self, name: &str, enabled: bool) -> io::Result<()> {
    match name {
      "cloud-shadow" => self.cloud_shadow = enabled,
      "occlusion" => self.occlusion = enabled,
      "aurora" => self.aurora = enabled,
      "moon-halo" => self.moon_halo = enabled,
      "silver-snow" => self.silver_snow = enabled,
      _ => return Err(invalid("Unknown effect. See dayridge --help.")),
    }
    Ok(())
  }

  const OFF: Self = Self {
    cloud_shadow: false, occlusion: false, aurora: false, moon_halo: false, silver_snow: false,
  };

  const TABLE: &'static [(&'static str, Self)] = include!(concat!(env!("OUT_DIR"), "/effects.rs"));

  // Resolve each scene at compile time, including the catalog coverage check.
  const fn for_scene(id: &str) -> Self {
    let mut i = 0;
    while i < Self::TABLE.len() {
      let (key, effects) = Self::TABLE[i];
      let mut j = 0;
      while j < key.len() && j < id.len() && key.as_bytes()[j] == id.as_bytes()[j] {
        j += 1;
      }
      if j == id.len() && j == key.len() {
        return effects;
      }
      i += 1;
    }
    panic!("missing scene in effects/scenes.json")
  }
}

struct Render {
  landmark: Option<shore::Landmark>,
  mist: terrain::Mist,
  climate: season::Climate,
  south: bool,
  painter: Painter,
  layers: [relief::Palette; 5],
  haze_by_layer: [f64; 5],
  folds: (f64, f64),
  focus: f64,
  lightning_x: Option<f64>,
  inversion: bool,
  relief_samples: f64,
  moon_trail: (f64, f64),
  pigment: Color,
  water: Water,
  artwork: Artwork,
  haze: f64,
}

impl Render {
  const DEFAULT: Self = Self {
    landmark: None,
    mist: terrain::Mist::None,
    climate: season::Climate::Alpine,
    south: false,
    painter: Painter::Relief,
    layers: [relief::ROCK; 5],
    haze_by_layer: [0.33, 0.14, 0.09, 0.04, 0.01],
    folds: (0.5, 0.64),
    focus: 0.5,
    lightning_x: None,
    inversion: false,
    relief_samples: 620.,
    moon_trail: (0., 0.),
    pigment: [29., 103., 129.],
    water: Water::Plain,
    artwork: Artwork::Standard,
    haze: 0.26,
  };
}

macro_rules! landscapes {
  ($($variant:ident => $module:ident: $path:literal),+ $(,)?) => {
    $(#[path = $path] mod $module;)+

    #[derive(Clone, Copy, PartialEq)]
    enum Terrain { $($variant),+ }

    const TERRAINS: &[Terrain] = &[$(Terrain::$variant),+];
    pub(super) const SCENES: [&str; [$($module::LANDSCAPE.id),+].len()] =
      [$($module::LANDSCAPE.id),+];
    const _: () = assert!(Effects::TABLE.len() == SCENES.len());

    impl Terrain {
      fn effects(self) -> Effects {
        match self {
          $(Self::$variant => const { Effects::for_scene($module::LANDSCAPE.id) },)+
        }
      }

      fn new(id: &str) -> Self {
        match id {
          $(key if key == $module::LANDSCAPE.id => Self::$variant,)+
          _ => Self::Alpine,
        }
      }

      fn landscape(self) -> &'static Landscape {
        match self { $(Self::$variant => &$module::LANDSCAPE,)+ }
      }
    }
  };
}

// Keep the published order: rotation and cached gallery slots depend on it.
landscapes! {
  Alpine => alpine_lake: "daylight/scenes/alpine-lake/mod.rs",
  Seychelles => anse: "daylight/scenes/anse/mod.rs",
  Dunes => sossusvlei: "daylight/scenes/sossusvlei/mod.rs",
  Iguazu => iguazu: "daylight/scenes/iguazu/mod.rs",
  Pillars => zhangjiajie: "daylight/scenes/zhangjiajie/mod.rs",
  Lofoten => lofoten: "daylight/scenes/lofoten/mod.rs",
  Fuji => fuji: "daylight/scenes/fuji/mod.rs",
  Iceland => reynisfjara: "daylight/scenes/reynisfjara/mod.rs",
  Lagoon => bora_bora: "daylight/scenes/bora-bora/mod.rs",
  Dolomites => dolomites: "daylight/scenes/dolomites/mod.rs",
  Milford => milford: "daylight/scenes/milford/mod.rs",
  Highlands => highlands: "daylight/scenes/highlands/mod.rs",
  Tuscany => tuscany: "daylight/scenes/tuscany/mod.rs",
  Patagonia => patagonia: "daylight/scenes/patagonia/mod.rs",
  Algonquin => algonquin: "daylight/scenes/algonquin/mod.rs",
  Fjord => geiranger: "daylight/scenes/geiranger/mod.rs",
  Glacier => jokulsarlon: "daylight/scenes/jokulsarlon/mod.rs",
  Bamboo => arashiyama: "daylight/scenes/arashiyama/mod.rs",
  Canyon => canyon: "daylight/scenes/grand-canyon/mod.rs",
  Kirkjufell => kirkjufell: "daylight/scenes/kirkjufell/mod.rs",
  MountBromo => mount_bromo: "daylight/scenes/mount-bromo/mod.rs",
  LakeTekapo => lake_tekapo: "daylight/scenes/lake-tekapo/mod.rs",
  Provence => provence: "daylight/scenes/provence/mod.rs",
  WhiteSands => white_sands: "daylight/scenes/white-sands/mod.rs",
  Kilauea => kilauea: "daylight/scenes/kilauea/mod.rs",
  MonumentValley => monument_valley: "daylight/scenes/monument-valley/mod.rs",
  Serengeti => serengeti: "daylight/scenes/serengeti/mod.rs",
  Cappadocia => cappadocia: "daylight/scenes/cappadocia/mod.rs",
  SalarDeUyuni => salar_de_uyuni: "daylight/scenes/salar-de-uyuni/mod.rs",
  MontSaintMichel => mont_saint_michel: "daylight/scenes/mont-saint-michel/mod.rs",
  Bagan => bagan: "daylight/scenes/bagan/mod.rs",
  Santorini => santorini: "daylight/scenes/santorini/mod.rs",
  HaLongBay => ha_long_bay: "daylight/scenes/ha-long-bay/mod.rs",
  MoraineLake => moraine_lake: "daylight/scenes/moraine-lake/mod.rs",
  Meteora => meteora: "daylight/scenes/meteora/mod.rs",
  Kyoto => kyoto: "daylight/scenes/kyoto/mod.rs",
  Neuschwanstein => neuschwanstein: "daylight/scenes/neuschwanstein/mod.rs",
  Banaue => banaue: "daylight/scenes/banaue/mod.rs",
  Gasadalur => gasadalur: "daylight/scenes/gasadalur/mod.rs",
  Kinderdijk => kinderdijk: "daylight/scenes/kinderdijk/mod.rs",
  Venice => venice: "daylight/scenes/venice/mod.rs",
  Giza => giza: "daylight/scenes/giza/mod.rs",
  Glenfinnan => glenfinnan: "daylight/scenes/glenfinnan/mod.rs",
  HongKong => hong_kong: "daylight/scenes/hong-kong/mod.rs",
  Chongqing => chongqing: "daylight/scenes/chongqing/mod.rs",
  AngkorWat => angkor_wat: "daylight/scenes/angkor-wat/mod.rs",
  GreatWall => great_wall: "daylight/scenes/great-wall/mod.rs",
  Petra => petra: "daylight/scenes/petra/mod.rs",
  GoldenGate => golden_gate: "daylight/scenes/golden-gate/mod.rs",
  ShirakawaGo => shirakawa_go: "daylight/scenes/shirakawa-go/mod.rs",
  RioDeJaneiro => rio_de_janeiro: "daylight/scenes/rio-de-janeiro/mod.rs",
  TigersNest => tigers_nest: "daylight/scenes/tigers-nest/mod.rs",
}

pub(super) fn today() -> io::Result<String> {
  let now = gio::glib::DateTime::now_local().map_err(io::Error::other)?;
  Ok(format!(
    "{:04}-{:02}-{:02}",
    now.year(),
    now.month(),
    now.day_of_month()
  ))
}

pub(super) const COLLECTIONS: &[(&str, &[&str])] = &[
  (
    "Mountains",
    &[
      "",
      "scene:zhangjiajie",
      "scene:lofoten",
      "scene:fuji",
      "scene:dolomites",
      "scene:milford",
      "scene:highlands",
      "scene:patagonia",
      "scene:geiranger",
      "scene:jokulsarlon",
    ],
  ),
  (
    "Tropical",
    &["scene:anse", "scene:iguazu", "scene:bora-bora"],
  ),
  (
    "Forests",
    &[
      "",
      "scene:zhangjiajie",
      "scene:milford",
      "scene:algonquin",
      "scene:arashiyama",
    ],
  ),
  (
    "Coastal",
    &[
      "scene:anse",
      "scene:lofoten",
      "scene:reynisfjara",
      "scene:bora-bora",
      "scene:milford",
      "scene:geiranger",
      "scene:jokulsarlon",
    ],
  ),
  ("Deserts", &["scene:sossusvlei", "scene:grand-canyon"]),
];

fn pool(state: &Library) -> Vec<&'static str> {
  let scenes = if state.landscape_collection.is_empty() {
    &SCENES[..]
  } else {
    COLLECTIONS
      .iter()
      .find(|(name, _)| *name == state.landscape_collection)
      .map_or(&[][..], |(_, members)| *members)
  };
  scenes
    .iter()
    .copied()
    .filter(|id| {
      let choice = state.landscape_choices.get(*id).map(String::as_str);
      choice != Some("exclude") && (!state.landscape_favorites_only || choice == Some("favorite"))
    })
    .collect()
}

pub(super) fn validate_pool(state: &Library) -> io::Result<()> {
  if pool(state).len() < 2 {
    return Err(invalid(
      "Keep at least two landscapes in the midnight rotation.",
    ));
  }
  Ok(())
}

// Give matches three entries in the draw. Only duplicate scenes that
// survived the collection, favorites, exclusions and current-scene filters.
fn weight_weather(eligible: &mut Vec<&'static str>, icon: &str) {
  let preferred: &[&str] = match icon {
    "cloud-snow" => &["", "scene:fuji", "scene:dolomites"],
    "cloud-fog" => &["scene:zhangjiajie", "scene:highlands", "scene:milford"],
    "sun" | "moon" => &["scene:anse", "scene:bora-bora", "scene:tuscany"],
    "cloud-drizzle" | "cloud-rain" | "cloud-lightning" => {
      &["scene:iguazu", "scene:arashiyama", "scene:geiranger"]
    }
    "cloud" | "cloud-sun" | "cloud-moon" => {
      &["scene:lofoten", "scene:reynisfjara", "scene:patagonia"]
    }
    _ => return,
  };
  for i in 0..eligible.len() {
    let id = eligible[i];
    if preferred.contains(&id) {
      eligible.extend([id, id]);
    }
  }
}

// Persist the last local date alongside the rule under the collection lock.
// A missed midnight advances once, even after several days away.
pub(super) fn advance(state: &mut Library, date: String, icon: &str) {
  if state.mode != "daylight" || !state.midnight_rotation || date <= state.daylight_date {
    return;
  }
  let current = state.rules.get("daylight").map_or("", String::as_str);
  let mut eligible = pool(state);
  eligible.retain(|id| *id != current);
  let next = if state.landscape_shuffle {
    if state.landscape_weather {
      weight_weather(&mut eligible, icon);
    }
    fastrand::choice(eligible)
  } else {
    let start = SCENES
      .iter()
      .position(|id| *id == current)
      .map_or(0, |i| i + 1);
    SCENES
      .into_iter()
      .cycle()
      .skip(start)
      .take(SCENES.len())
      .find(|id| eligible.contains(id))
  };
  state.daylight_date = date;
  let Some(next) = next else { return };
  if next.is_empty() {
    state.rules.remove("daylight");
  } else {
    state.rules.insert("daylight".into(), next.into());
  }
}
use gdk_pixbuf::Pixbuf;

#[cfg(test)]
fn art(source: &str) -> Option<&'static [u8]> {
  Terrain::new(source).landscape().artwork
}

// Keep the original 1600×900 drawing in square pixels. Widen the view
// on panoramas; on narrow screens balance a closer crop with extra sky.
struct View {
  left: f64,
  span: f64,
  height: f64,
}
impl View {
  fn new(w: i32, h: i32, terrain: Terrain) -> Self {
    let ratio = w as f64 * 9. / (h as f64 * 16.);
    let span = ratio.max(0.68);
    let focus = if span >= 1. {
      0.5
    } else {
      terrain.landscape().render.focus
    };
    Self {
      left: (1. - span) * focus,
      span,
      height: span / ratio,
    }
  }
  fn x(&self, x: f64) -> f64 {
    self.left + x * self.span
  }
  fn y(&self, y: f64) -> f64 {
    1. + (y - 1.) * self.height
  }
}

#[derive(Deserialize)]
struct Output {
  name: String,
  width: u32,
  height: u32,
}

fn landscape(svg: &[u8], w: i32, h: i32, view: &View) -> io::Result<Vec<u8>> {
  let adapted;
  let source = if view.span == 1. && view.height == 1. {
    svg
  } else {
    let header = format!(
      "width=\"{w}\" height=\"{h}\" viewBox=\"{} {} {} {}\"",
      view.left * 1600.,
      (1. - view.height) * 900.,
      view.span * 1600.,
      view.height * 900.
    );
    adapted = std::str::from_utf8(svg)
      .map_err(io::Error::other)?
      .replacen(
        "width=\"1600\" height=\"900\" viewBox=\"0 0 1600 900\"",
        &header,
        1,
      );
    adapted.as_bytes()
  };
  let tree = resvg::usvg::Tree::from_data(source, &Default::default()).map_err(io::Error::other)?;
  let len = (w * h) as usize;
  let mut buf = vec![0; len * 4];
  let mut pix = resvg::tiny_skia::PixmapMut::from_bytes(&mut buf, w as _, h as _)
    .ok_or_else(|| invalid("Invalid landscape size"))?;
  let scale = resvg::tiny_skia::Transform::from_scale(
    w as f32 / tree.size().width(),
    h as f32 / tree.size().height(),
  );
  resvg::render(&tree, scale, &mut pix);
  Ok(buf)
}

#[derive(Deserialize)]
struct Request {
  #[serde(skip)]
  effects: Option<Effects>,
  #[serde(default, rename = "enhancedLighting")]
  enhanced_lighting: Option<bool>,
  time: i64,
  #[serde(default = "unspecified")]
  latitude: f64,
  #[serde(default = "unspecified")]
  longitude: f64,
  source: String,
  preview: bool,
  #[serde(default)]
  scheduled: bool,
  #[serde(default)]
  weather: String,
  #[serde(default)]
  observation: Option<(i64, String)>,
  #[serde(default, rename = "temperatureC")]
  temperature: Option<f64>,
  #[serde(default)]
  humidity: Option<f64>,
  #[serde(skip)]
  pack: Option<snow::Pack>,
  #[serde(skip)]
  mist: f64,
  #[serde(skip)]
  cloud_cover: Option<f64>,
  #[serde(skip)]
  damp: f64,
  #[serde(skip)]
  droplets: f64,
  #[serde(default, rename = "seasonDate")]
  season_date: String,
  #[serde(default)]
  ambient: bool,
  #[serde(default, rename = "showPlace")]
  show_place: Option<place::Position>,
  #[serde(default)]
  displays: Vec<Output>,
}

fn unspecified() -> f64 {
  f64::NAN
}

// zone.tab uses signed DDMM[SS] latitude and DDDMM[SS] longitude.
fn zone_location(table: &str, zone: &str) -> Option<(f64, f64)> {
  fn degrees(value: &str, width: usize) -> Option<f64> {
    let sign = match value.as_bytes().first()? {
      b'-' => -1.,
      b'+' => 1.,
      _ => return None,
    };
    let d = value.get(1..=width)?.parse::<f64>().ok()?;
    let m = value.get(width + 1..width + 3)?.parse::<f64>().ok()?;
    let s = match value.get(width + 3..)? {
      "" => 0.,
      seconds => seconds.parse::<f64>().ok()?,
    };
    Some(sign * (d + m / 60. + s / 3600.))
  }
  let coords = table.lines().find_map(|line| {
    let mut fields = line.split('\t');
    let coords = fields.nth(1)?;
    (fields.next()? == zone).then_some(coords)
  })?;
  let (lat, lon) = coords.split_at(coords.get(1..)?.find(['+', '-'])? + 1);
  Some((degrees(lat, 2)?, degrees(lon, 3)?))
}

pub(super) fn local_location(time: i64) -> (f64, f64) {
  let zone = gdk_pixbuf::glib::TimeZone::local();
  let table = fs::read_to_string("/usr/share/zoneinfo/zone.tab").unwrap_or_default();
  zone_location(&table, &zone.identifier()).unwrap_or_else(|| {
    // Fixed-offset zones have no representative city. Center daylight on local noon.
    let interval = zone.find_interval(gdk_pixbuf::glib::TimeType::Universal, time / 1000);
    let longitude = zone.offset(interval) as f64 / 240.;
    (0., (longitude + 180.).rem_euclid(360.) - 180.)
  })
}

fn request_at_location(input: &str) -> io::Result<Request> {
  let mut r: Request = serde_json::from_str(input)?;
  if r.show_place.is_none() || r.enhanced_lighting.is_none() {
    // A standalone export must also work without a desktop config.
    if let Ok(config) = preferences() {
      if r.show_place.is_none() {
        r.show_place = serde_json::from_value(config["wallpaper"]["showPlace"].clone())?;
      }
      if r.enhanced_lighting.is_none() {
        r.enhanced_lighting = config["wallpaper"]["enhancedLighting"].as_bool();
      }
    }
  }
  if r.latitude.is_nan() && r.longitude.is_nan() {
    (r.latitude, r.longitude) = local_location(r.time);
  } else if r.latitude.is_nan() || r.longitude.is_nan() {
    return Err(invalid("Expected both latitude and longitude"));
  }
  Ok(r)
}

// Prefer the active physical mode: fractional scaling can round Qt's
// logical screen size. Qt's pixel dimensions remain the fallback.
fn resolutions(outputs: &[Output]) -> io::Result<Vec<((i32, i32), Vec<String>)>> {
  if outputs.len() > 32 {
    return Err(invalid("Too many daylight displays."));
  }
  let modes = display::native_sizes();
  let mut groups = BTreeMap::<_, Vec<_>>::new();
  let mut seen = HashSet::new();
  let mut total = 0u64;
  for output in outputs {
    display::validate_output(&output.name)?;
    if !seen.insert(&output.name) {
      return Err(invalid("Duplicate daylight display."));
    }
    let (w, h) = modes
      .get(&output.name)
      .copied()
      .unwrap_or((output.width, output.height));
    size(w, h)?;
    if w * h > 36_000_000 {
      return Err(invalid("Unsupported daylight resolution."));
    }
    let group = groups.entry((w as i32, h as i32)).or_default();
    if group.is_empty() {
      total += u64::from(w) * u64::from(h);
    }
    if total > 100_000_000 {
      return Err(invalid("Combined daylight resolution is too large."));
    }
    group.push(output.name.clone());
  }
  let mut groups: Vec<_> = groups.into_iter().collect();
  groups.sort_by_key(|((w, h), _)| std::cmp::Reverse(w * h));
  Ok(groups)
}

// Sample slow, bounded changes only when producing a still. Each offset
// stays fixed across the shorter twilight renders in the same time slot.
#[derive(Default, Debug, PartialEq)]
struct Ambient {
  clouds: f64,
  mist: f64,
  water: f64,
  aurora_ms: i64,
}

impl Ambient {
  fn at(time: i64, enabled: bool) -> Self {
    if !enabled {
      return Self::default();
    }
    let wave = |minutes: i64, slots: i64| {
      let slot = time.div_euclid(minutes * 60_000).rem_euclid(slots);
      (std::f64::consts::TAU * slot as f64 / slots as f64).sin()
    };
    Self {
      clouds: 0.012 * (1. + wave(10, 24)),
      mist: 0.018 * (1. + wave(15, 16)),
      water: 0.0012 * wave(10, 14),
      aurora_ms: (wave(5, 18) * 900_000.) as i64,
    }
  }
}

#[derive(Default)]
struct Weather {
  cover: f64,
  fog: f64,
  rain: f64,
  snow: bool,
  settled: f64,
  clear: bool,
}

impl Weather {
  fn from_icon(icon: &str) -> Self {
    let mut w = Self::default();
    w.cover = match icon {
      "sun" | "moon" => {
        w.clear = true;
        0.
      }
      "cloud-sun" | "cloud-moon" => 0.38,
      "cloud" => 0.88,
      "cloud-fog" => {
        w.fog = 0.8;
        0.75
      }
      "cloud-snow" => {
        w.snow = true;
        w.settled = 1.;
        w.fog = 0.32;
        0.84
      }
      "cloud-drizzle" | "cloud-rain" | "cloud-lightning" => {
        w.rain = match icon {
          "cloud-drizzle" => 0.32,
          "cloud-rain" => 0.72,
          _ => 1.,
        };
        w.fog = 0.25 * w.rain;
        0.7 + 0.3 * w.rain
      }
      _ => 0.,
    };
    w
  }

  fn row<const PHOTO: bool>(&self, y: f64, air: Color, ice: Color) -> impl FnMut(Color, f64, bool, f64) -> Color + '_ {
    let mut fog = texture_line(y * 23.);
    let mut streaks = texture_line(y * 46.);
    let mut sheen = texture_line(y * 340.);
    let mut drift = texture_line(y * 43.);
    let mut flakes = texture_line(y * 220.);
    let wet_ground = self.rain * smooth((y - 0.29) / 0.57);
    let fog_height = 1. - 0.72 * smooth((y - 0.5) / 0.5);
    move |mut color, x, ground, fog_bank| {
      if self.cover == 0. && self.fog == 0. {
        return color;
      }
      color = clouds::grade(color, self.cover);
      if self.fog > 0. {
        let haze = self.fog
          * (0.65 + 0.35 * fog(x * 5.))
          * (0.32 + 0.8 * fog_bank)
          * fog_height;
        color = mix(color, air, haze);
      }
      if self.rain > 0. {
        let wet = if ground { wet_ground } else { 0. };
        color = color.map(|v| v * (1. - 0.22 * wet));
        let shine = if PHOTO {
          let streak = streaks((x + y * 0.12) * 1100.);
          0.24 * wet * smooth((sheen(x * 27.) - 0.6) / 0.4)
            + self.rain * 0.32 * smooth((streak - 0.76) / 0.24)
        } else {
          let streak = streaks((x + y * 0.12) * 832.);
          let sheen = if wet > 0. { smooth((sheen(x * 24.) - 0.67) * 9.) } else { 0. };
          0.16 * wet * sheen + self.rain * 0.46 * smooth((streak - 0.83) * 12.)
        };
        if shine > 0. {
          color = mix(color, ice, shine);
        }
      }
      if self.snow {
        let settled = if ground && y > 0.69 {
          let drift = drift(x * 19.);
          smooth((y - 0.78 + 0.09 * drift) / 0.23)
        } else {
          0.
        };
        let flakes = if PHOTO {
          0.5 * smooth((flakes(x * 390.) - 0.895) / 0.105)
        } else {
          0.68 * smooth((flakes(x * 325.) - 0.89) * 21.) * (1. - 0.4 * settled)
        };
        color = mix(color, ice, 0.5 * self.settled * settled + flakes);
      }
      color
    }
  }
}

// NOAA fractional-year approximation. UTC plus east-positive longitude
// avoids local time offsets and discontinuities at daylight saving changes.
fn solar(r: &Request, time: i64) -> io::Result<(f64, f64)> {
  let t = DateTime::from_timestamp_millis(time).ok_or_else(|| invalid("Invalid date"))?;
  if r.latitude.abs() > 90. || r.longitude.abs() > 180. {
    return Err(invalid("Check your display location."));
  }
  let minutes = t.num_seconds_from_midnight() as f64 / 60.;
  let g = std::f64::consts::TAU / 365. * (t.ordinal0() as f64 + minutes / 1440. - 0.5);
  let correction = 229.18
    * (0.000075 + 0.001868 * g.cos()
      - 0.032077 * g.sin()
      - 0.014615 * (2. * g).cos()
      - 0.040849 * (2. * g).sin());
  let dec = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2. * g).cos()
    + 0.000907 * (2. * g).sin()
    - 0.002697 * (3. * g).cos()
    + 0.00148 * (3. * g).sin();
  let angle = ((minutes + correction) / 4. + r.longitude - 180.).to_radians();
  let lat = r.latitude.to_radians();
  let elevation = (lat.sin() * dec.sin() + lat.cos() * dec.cos() * angle.cos())
    .clamp(-1., 1.)
    .asin()
    .to_degrees();
  Ok((elevation, angle))
}

struct Moon {
  x: f64,
  y: f64,
  altitude: f64,
  fraction: f64,
  visible: f64,
  direction: [f64; 3],
  rotation: (f64, f64),
}

// Truncated Meeus lunar series, degrees from J2000. Accuracy is intended
// for landscape lighting, not predicting occultations or exact rise times.
fn moon(time: i64, latitude: f64, longitude: f64) -> Moon {
  let d = time as f64 / 86400000. - 10957.5;
  let rad = f64::to_radians;
  let anomaly = rad(134.963 + 13.06499295 * d);
  let elong = rad(297.85 + 12.19074912 * d);
  let f = rad(93.272 + 13.22935024 * d);
  let m = rad(357.529 + 0.98560028 * d);
  let lon = rad(
    218.316
      + 13.17639648 * d
      + 6.289 * anomaly.sin()
      + 1.274 * (2. * elong - anomaly).sin()
      + 0.658 * (2. * elong).sin()
      + 0.214 * (2. * anomaly).sin()
      - 0.186 * m.sin()
      - 0.114 * (2. * f).sin(),
  );
  let lat = rad(
    5.128 * f.sin()
      + 0.28 * (anomaly + f).sin()
      + 0.277 * (anomaly - f).sin()
      + 0.173 * (2. * elong - f).sin(),
  );
  let sun = rad(280.466 + 0.98564736 * d + 1.915 * m.sin() + 0.02 * (2. * m).sin());
  let (s, c) = rad(23.4393 - 0.000000356 * d).sin_cos();
  let equatorial = |l: f64, b: f64| {
    let y = l.sin() * b.cos() * c - b.sin() * s;
    (
      y.atan2(l.cos() * b.cos()),
      (l.sin() * b.cos() * s + b.sin() * c).asin(),
    )
  };
  let (ra, dec) = equatorial(lon, lat);
  let (sun_ra, sun_dec) = equatorial(sun, 0.);
  let h = rad(280.460618 + 360.985647366 * d + longitude) - ra;
  let phi = rad(latitude);
  let altitude = (phi.sin() * dec.sin() + phi.cos() * dec.cos() * h.cos())
    .clamp(-1., 1.)
    .asin();
  let apparent = altitude.to_degrees() - 0.95 * altitude.cos();
  // Rotate the bright limb from celestial north to the local vertical.
  let delta = sun_ra - ra;
  let limb = delta
    .sin()
    .atan2(sun_dec.tan() * dec.cos() - dec.sin() * delta.cos());
  let tilt = h.sin().atan2(phi.tan() * dec.cos() - dec.sin() * h.cos());
  let z = -(lon - sun).cos() * lat.cos();
  let side = (1. - z * z).sqrt();
  Moon {
    x: 0.5 + 0.31 * h.sin() * dec.cos(),
    y: 0.57 - 0.46 * (apparent / 55.).tanh(),
    altitude: apparent,
    fraction: (1. + z) / 2.,
    visible: smooth(apparent / 5.),
    direction: [-side * (limb - tilt).sin(), -side * (limb - tilt).cos(), z],
    rotation: tilt.sin_cos(),
  }
}

// Look ahead so a long nighttime interval ends as soon as twilight begins.
fn next_frame(r: &Request, alt: f64) -> io::Result<i64> {
  let interval = |angle: f64| match angle {
    a if a < -10. => 15,
    a if a <= 10. => 1,
    a if a < 21. => 3,
    _ => 10,
  };
  let mut minutes = interval(alt);
  if r.ambient && SCENES.contains(&r.source.as_str()) {
    let terrain = Terrain::new(&r.source);
    if terrain.effects().aurora && alt < -4. {
      minutes = minutes.min(5);
    } else if terrain.shore() < 1. || terrain.landscape().render.artwork == Artwork::Falls {
      minutes = minutes.min(10);
    }
  }
  for minute in 1..minutes {
    let time = r.time + minute * 60_000;
    if interval(solar(r, time)?.0) < minutes {
      return Ok(time);
    }
  }
  Ok(r.time + minutes * 60_000)
}

fn smooth(x: f64) -> f64 {
  let t = x.clamp(0., 1.);
  t * t * (3. - 2. * t)
}

type Color = [f64; 3];
fn mix(a: Color, b: Color, t: f64) -> Color {
  std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn noise(i: u32) -> f64 {
  let a = i.wrapping_mul(0x9e3779b9);
  let b = (a ^ (a >> 16)).wrapping_mul(0x85ebca6b);
  (b ^ (b >> 13)) as f64 / u32::MAX as f64
}

// Keep detail anchored to the landscape across resolutions and refreshes.
fn texture(x: f64, y: f64) -> f64 {
  // The saturated cell index also gives the integer part. Negative
  // coordinates clamp to zero in smooth(), just as negative fractions do.
  let (ix, iy) = (x as u32, y as u32);
  let i = ix + 8192 * iy;
  let t = smooth(x - ix as f64);
  let line = |j| noise(j) * (1. - t) + noise(j + 1) * t;
  let a = line(i);
  a + (line(i + 8192) - a) * smooth(y - iy as f64)
}

// Adjacent samples on the same scanline usually share all four lattice
// values. Keep interpolation in the same order as texture().
fn texture_line(y: f64) -> impl FnMut(f64) -> f64 {
  let iy = y as u32;
  let ty = smooth(y - iy as f64);
  let mut last = u32::MAX;
  let mut cell = [0.; 4];
  move |x| {
    let ix = x as u32;
    if ix != last {
      let i = ix + 8192 * iy;
      // Dense rain streaks cross hundreds of adjacent cells per row.
      cell = if last.checked_add(1) == Some(ix) {
        [cell[1], noise(i + 1), cell[3], noise(i + 8193)]
      } else {
        [noise(i), noise(i + 1), noise(i + 8192), noise(i + 8193)]
      };
      last = ix;
    }
    let t = smooth(x - ix as f64);
    let a = cell[0] * (1. - t) + cell[1] * t;
    let b = cell[2] * (1. - t) + cell[3] * t;
    a + (b - a) * ty
  }
}

// Compress distant waves toward the shore. Anchor the pattern to the
// landscape so changing display resolution doesn't change the reflection.
fn water_row(y: f64, shore: f64) -> (f64, f64, f64) {
  let distance = (y - shore).max(0.);
  let depth = (distance / (1. - shore).max(0.01)).min(1.);
  let phase = distance * (565. - 186. * depth);
  let wave = 0.68 * texture(17., phase) + 0.32 * texture(5., phase * 0.29);
  (
    depth,
    phase,
    (wave - 0.5) * distance * (0.07 + 0.13 * depth),
  )
}

fn mirror_line(
  line: &mut [u8],
  reflected: &[u8],
  columns: &[f64],
  mut sample: impl FnMut(f64) -> (usize, f64),
  mut shade: impl FnMut(Color, usize, f64, f64) -> Color,
) {
  let stride = line.len();
  let last = reflected.len() / stride - 1;
  for (col, (out, column)) in line.chunks_exact_mut(3).zip(columns).enumerate() {
    let x = *column;
    let (row, wave) = sample(x);
    let offset = row.min(last) * stride + col * 3;
    let image = std::array::from_fn(|i| reflected[offset + i] as f64);
    let c = shade(image, col, x, wave);
    out.copy_from_slice(&c.map(|channel| (channel + 0.5) as u8));
  }
}

fn sheltered_water(terrain: Terrain) -> bool {
  matches!(
    terrain,
    Terrain::Fjord | Terrain::Milford | Terrain::HaLongBay | Terrain::MoraineLake
    | Terrain::Alpine | Terrain::Algonquin | Terrain::Lofoten | Terrain::Highlands
    | Terrain::Patagonia | Terrain::LakeTekapo | Terrain::Kirkjufell
    | Terrain::Gasadalur | Terrain::RioDeJaneiro
  )
}

// Project the nearest banks onto the water in scene coordinates. Sweep
// away from the sun so a tall headland also shelters adjacent columns.
fn water_shade(
  terrain: Terrain,
  ridges: &[[f64; 5]],
  span: f64,
  alt: f64,
  hour: f64,
  cover: f64,
) -> Vec<f64> {
  if !sheltered_water(terrain) || alt <= 0. || cover >= 0.88 {
    return vec![];
  }
  let shore = terrain.shore();
  let reach = 0.92 / (0.68 + alt.to_radians().tan());
  let side = hour.sin();
  let drop = span / ridges.len() as f64 / (0.04 + side.abs() * 0.85);
  let mut extent = vec![0.; ridges.len()];
  let mut shadow = 0_f64;
  for i in 0..ridges.len() {
    let col = if side > 0. { ridges.len() - 1 - i } else { i };
    let [_, _, back, middle, front] = ridges[col];
    let height = ((shore - back) * 0.36).max((shore - middle) * 0.85).max(shore - front);
    shadow = (shadow - drop).max(height * reach).max(0.);
    extent[col] = shadow;
  }
  extent
}

fn glint(base: Color, light: Color, dx: f64, wave: f64, intensity: f64, scale: f64) -> Color {
  if intensity == 0. {
    return base;
  }
  let crest = smooth((wave - 0.56) * 10.);
  let flash = (0.12 + 0.88 * crest) / (1. + 390. * dx * dx * scale * scale);
  mix(base, light, intensity * flash)
}

// Width of the silver path at the distant bank and in the foreground.
// Keep the surf below Iceland's sand mask and the falls in their own pool.
fn moon_trail(terrain: Terrain, depth: f64) -> f64 {
  let (far, spread) = terrain.landscape().render.moon_trail;
  far + spread * smooth(depth)
}

fn ridge(x: f64, layer: u32) -> f64 {
  let mut y = 0.39 + 0.082 * layer as f64 - 0.21 * (2. * x - 1.).abs();
  for octave in 0..9 {
    let p = x * (5 << octave) as f64;
    let i = p as u32 + layer * 10000;
    y += (noise(i) + (noise(i + 1) - noise(i)) * p.fract()) * 0.14 * 0.55_f64.powi(octave);
  }
  y
}

pub(super) fn gallery(request: &str, inspect: bool) -> io::Result<()> {
  let mut r = request_at_location(request)?;
  let dir = xdg("XDG_CACHE_HOME", ".cache")?.join("qs-daylight/gallery");
  ensure(&dir)?;
  let _guard = lock(&dir.join("gallery.lock"))?;
  if inspect {
    let path = dir.join("inspect.png");
    let (w, h) = if r.displays.is_empty() {
      (1920, 1080)
    } else {
      resolutions(&r.displays)?[0].0
    };
    paint(&r, &path, w, h)?;
    println!("{}", uri(&path));
    return Ok(());
  }
  // One bounded cache entry per scene. Invalidate on renderer upgrades.
  let version = fs::metadata(env::current_exe()?)?.modified()?;
  let mut frames = vec![];
  let custom = (!SCENES.contains(&r.source.as_str())).then(|| r.source.clone());
  for (i, id) in SCENES.into_iter().chain(custom.as_deref()).enumerate() {
    r.source = id.into();
    let path = dir.join(format!("{i}.png"));
    let marker = dir.join(format!("{i}.key"));
    let key = format!(
      "{:x}",
      Sha256::digest(format!(
        "{version:?}:{id}:{}:{}:{}:{}:{}:{}:{:?}:{}",
        r.time, r.latitude, r.longitude, r.weather, r.season_date, r.ambient, r.show_place,
        r.enhanced_lighting.unwrap_or(true)
      ))
    );
    if i >= SCENES.len()
      || !path.is_file()
      || fs::read_to_string(&marker).ok().as_ref() != Some(&key)
    {
      if let Err(e) = paint(&r, &path, 384, 216) {
        if i < SCENES.len() {
          return Err(e);
        }
        frames.push(String::new());
        continue;
      }
      fs::write(marker, key)?;
    }
    frames.push(uri(&path));
  }
  println!("{}", json!(frames));
  Ok(())
}

// Keep only the last rain observation, shared by all monitors.
// Cache failures must never prevent a scheduled frame.
fn rain_history(r: &Request, dir: &Path) -> (f64, f64) {
  let Some((observed, city)) = &r.observation else {
    return (0., 0.);
  };
  let now = r.time.div_euclid(1000);
  let weather = Weather::from_icon(&r.weather);
  if !r.scheduled
    || r.preview
    || city.is_empty()
    || *observed > now
    || now.saturating_sub(*observed) >= 1200
    || (!weather.clear && weather.cover == 0.)
  {
    return (0., 0.);
  }
  let path = dir.join("last-rain.json");
  let previous: Option<(i64, String, f64)> = fs::read(&path)
    .ok()
    .and_then(|bytes| serde_json::from_slice(&bytes).ok());
  if weather.rain > 0. {
    let record = (*observed, city.clone(), weather.rain);
    if previous.as_ref() != Some(&record) {
      // Disposable cache: atomic replacement without forcing a disk flush.
      if let Ok(mut tmp) = tempfile::NamedTempFile::new_in(dir) {
        if serde_json::to_writer(&mut tmp, &record).is_ok() {
          let _ = tmp.persist(path);
        }
      }
    }
    return (0., 0.);
  }
  let Some((last, location, amount)) = previous else {
    return (0., 0.);
  };
  if location != *city || last > *observed || weather.snow {
    return (0., 0.);
  }
  let age = now.saturating_sub(last) as f64;
  let rain = amount.clamp(0., 1.);
  let droplets = if matches!(r.weather.as_str(), "sun" | "cloud-sun") {
    rain * smooth(1. - age / 2700.)
  } else {
    0.
  };
  (rain * smooth(1. - age / 5400.), droplets)
}

// Project a faint arc opposite the illustrated sun. Its center sinks below
// the horizon as the sun climbs. Only the narrow band needs color blending.
fn rainbow(c: Color, dx: f64, dy: f64, strength: f64) -> Color {
  if strength == 0. {
    return c;
  }
  let d = (dx * dx + dy * dy - 0.46 * 0.46) / 0.022;
  if d.abs() >= 1. {
    return c;
  }
  let green = [165., 248., 183.];
  let tint = if d < 0. {
    mix(green, [162., 134., 255.], smooth(-d * 1.6))
  } else {
    mix(green, [255., 135., 93.], smooth(d * 1.6))
  };
  mix(c, tint, strength * smooth(1. - d.abs().powi(2)))
}

pub(super) fn render(request: &str) -> io::Result<()> {
  let mut r = request_at_location(request)?;
  let dir = xdg("XDG_CACHE_HOME", ".cache")?.join("qs-daylight");
  ensure(&dir)?;
  (r.damp, r.droplets) = rain_history(&r, &dir);
  r.pack = snow::load(&r, &dir);
  r.mist = fog::remaining(&r, &dir);
  r.cloud_cover = clouds::load(&r, &dir);
  if let Some(pack) = r.pack {
    r.damp = r.damp.max(pack.wet);
  }
  let path = dir.join(if r.preview {
    "preview.png"
  } else {
    "frame.png"
  });
  let mut native = BTreeMap::new();
  let (w, h) = if r.preview {
    (640, 360)
  } else if r.displays.is_empty() {
    (3200, 1800)
  } else {
    let groups = resolutions(&r.displays)?;
    for (slot, ((w, h), names)) in groups.iter().enumerate().skip(1) {
      paint(&r, &dir.join(format!("frame-{slot}.png")), *w, *h)?;
      for name in names {
        native.insert(name.clone(), slot);
      }
    }
    groups[0].0
  };
  let alt = paint(&r, &path, w, h)?;
  if r.scheduled {
    println!(
      "{}",
      json!({"url": uri(&path), "native":native, "next": next_frame(&r, alt)?})
    );
  } else {
    println!("{}", uri(&path));
  }
  Ok(())
}

pub fn scenes() -> impl Iterator<Item = &'static str> {
  SCENES.into_iter().map(scene_id)
}

fn scene_id(source: &'static str) -> &'static str {
  source.strip_prefix("scene:").unwrap_or("alpine-lake")
}

/// Render one PNG without querying displays or updating desktop state.
pub fn export(args: &[String]) -> io::Result<()> {
  let [name, file, options @ ..] = args else {
    return Err(invalid("Usage: dayridge render SCENE OUTPUT.png [options]"));
  };
  let source = scenes()
    .position(|s| s == name)
    .ok_or_else(|| invalid("Unknown landscape. Run dayridge scenes."))?;
  if !file.ends_with(".png") {
    return Err(invalid("Use a .png output path."));
  }
  let now = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_err(io::Error::other)?
    .as_millis() as i64;
  let mut input = json!({"time":now, "source":SCENES[source], "preview":false});
  let mut effects = Terrain::new(SCENES[source]).effects();
  let (mut width, mut height) = (1920u32, 1080u32);
  let mut pairs = options.iter().peekable();
  while let Some(flag) = pairs.next() {
    if flag == "--show-place" {
      let corner = pairs
        .next_if(|arg| !arg.starts_with("--"))
        .map(String::as_str)
        .unwrap_or("bottom-right");
      input["showPlace"] = json!(corner);
      continue;
    }
    let value = pairs
      .next()
      .ok_or_else(|| invalid("Missing render option value."))?;
    match flag.as_str() {
      "--enable-effect" | "--disable-effect" if value == "enhanced-lighting" => {
        input["enhancedLighting"] = json!(flag == "--enable-effect");
      }
      "--enable-effect" => effects.set(value, true)?,
      "--disable-effect" => effects.set(value, false)?,
      "--size" => {
        let (w, h) = value
          .split_once('x')
          .ok_or_else(|| invalid("Use WIDTHxHEIGHT."))?;
        width = w.parse().map_err(|_| invalid("Invalid width."))?;
        height = h.parse().map_err(|_| invalid("Invalid height."))?;
        size(width, height)?;
        if width.min(height) < 64 || width * height > 36_000_000 {
          return Err(invalid(
            "Use at least 64 pixels per side and at most 36 megapixels.",
          ));
        }
      }
      "--at" => {
        input["time"] = json!(DateTime::parse_from_rfc3339(value)
          .map_err(|_| invalid("Expected a timestamp such as 2026-04-11T18:00:00Z."))?
          .timestamp_millis())
      }
      "--location" => {
        let (lat, lon) = value
          .split_once(',')
          .ok_or_else(|| invalid("Use LAT,LON."))?;
        for (key, number) in [("latitude", lat), ("longitude", lon)] {
          let n = number
            .parse::<f64>()
            .map_err(|_| invalid("Invalid coordinate."))?;
          if !n.is_finite() {
            return Err(invalid("Invalid coordinate."));
          }
          input[key] = json!(n);
        }
      }
      "--season" => input["seasonDate"] = json!(value),
      "--weather"
        if matches!(
          value.as_str(),
          "sun"
            | "moon"
            | "cloud"
            | "cloud-sun"
            | "cloud-moon"
            | "cloud-fog"
            | "cloud-rain"
            | "cloud-drizzle"
            | "cloud-snow"
            | "cloud-lightning"
        ) =>
      {
        input["weather"] = json!(value)
      }
      _ => {
        return Err(invalid(
          "Unknown render option or weather. See dayridge --help.",
        ))
      }
    }
  }
  let mut request = request_at_location(&input.to_string())?;
  request.effects = Some(effects);
  paint(
    &request,
    &env::current_dir()?.join(file),
    width as i32,
    height as i32,
  )?;
  Ok(())
}

pub(super) fn showcase(request: Value, path: &Path) -> io::Result<()> {
  paint(&serde_json::from_value(request)?, path, 1600, 900).map(|_| ())
}

// The farthest spires in zhangjiajie.svg have 44% opacity. That encodes
// atmospheric distance, not holes in the rock. Only the antialiased edges
// should reveal any of the sky behind them.
fn pillar_coverage(alpha: u8) -> f64 {
  (alpha as f64 / 112.).min(1.)
}

// Keep the caller busy and take short bands: a row with rays through
// the pillars costs much more than a row of opaque foreground.
fn render_rows(data: &mut [u8], stride: usize, paint: impl Fn(usize, &mut [u8]) + Sync) {
  let rows = data.len() / stride;
  // Leave headroom for the compositor. Beyond six workers, PNG encoding
  // dominates and extra cores buy little on the desktop benchmark.
  let limit = if data.len() >= 12_000_000 { 6 } else { 4 };
  let threads = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2).min(limit));
  if threads == 1 || rows < 64 || data.len() < 1_000_000 {
    return paint(0, data);
  }
  let bands = std::sync::Mutex::new(data.chunks_mut(stride * 32).enumerate());
  let work = || loop {
    let next = bands.lock().unwrap().next();
    let Some((n, chunk)) = next else { break };
    paint(n * 32, chunk);
  };
  std::thread::scope(|scope| {
    for _ in 1..threads {
      scope.spawn(work);
    }
    work();
  });
}

// A ray's column indices depend only on x, its row indices only on y.
fn ray_axis(index: usize, size: usize, target: f64) -> [usize; 32] {
  let p = index as f64 / size as f64;
  std::array::from_fn(|step| {
    let t = (step + 1) as f64 / 32.;
    (((p + (target - p) * t) * size as f64) as usize).min(size - 1)
  })
}

// The twilight band lingers below the solar horizon. Sample the gradient
// once per scanline, including the displaced rows reflected in the lake.
fn twilight(alt: f64) -> f64 {
  smooth((alt + 13.) / 8.) * smooth((6. - alt) / 11.)
}

// Sample the same disc as the vector sky. Both the ridgeline and the
// foreground silhouettes can interrupt the trail on the water.
fn disc_clearance(
  ridges: &[[f64; 5]], view: &View, center: (f64, f64), rows: usize,
  shore: Option<&shore::Shore>, rgba: Option<&[u8]>,
) -> f64 {
  let radius = 0.043 * rows as f64;
  let width = ridges.len();
  let mut visible = 0.;
  let mut samples = 0.;
  for i in -12..12 {
    let u = (i as f64 + 0.5) / 12.;
    let col = ((center.0 + u * radius) as usize).min(width - 1);
    let top = ridges[col].iter().copied().fold(1., f64::min);
    for j in -12..12 {
      let v = (j as f64 + 0.5) / 12.;
      if u * u + v * v > 1. {
        continue;
      }
      samples += 1.;
      let y = center.1 + v * radius;
      let surface = view.y(y / rows as f64);
      if surface >= top || shore.and_then(|art| art.sample(col, surface)).is_some() {
        continue;
      }
      let alpha = rgba.map_or(0, |pixels| {
        let row = (y as usize).min(rows - 1);
        pixels[(row * width + col) * 4 + 3]
      });
      visible += 1. - alpha as f64 / 255.;
    }
  }
  visible / samples
}

// Surface readings only approximate the likelihood of suspended ice crystals.
fn sun_pillar(r: &Request, alt: f64, direct: f64) -> f64 {
  let (Some(temp), Some(humidity), Some((stamp, city))) =
    (r.temperature, r.humidity, &r.observation)
  else {
    return 0.;
  };
  if !r.scheduled
    || r.preview
    || city.is_empty()
    || !(0..1200).contains(&r.time.div_euclid(1000).saturating_sub(*stamp))
    || !matches!(r.weather.as_str(), "sun" | "cloud-sun")
    || !(-90. ..0.).contains(&temp)
    || !(70. ..=100.).contains(&humidity)
  {
    return 0.;
  }
  0.36
    * smooth(-temp / 10.)
    * smooth((humidity - 70.) / 20.)
    * smooth(alt / 3.)
    * smooth((15. - alt) / 9.)
    * direct
}

fn paint(r: &Request, path: &Path, w: i32, h: i32) -> io::Result<f64> {
  if Terrain::new(&r.source).landscape().artwork.is_none() {
    paint_frame::<false>(r, path, w, h)
  } else {
    paint_frame::<true>(r, path, w, h)
  }
}

// Photographs retain continuous lighting, fine precipitation and random
// grain. They have no landscape masks, skyline, cloud paths or reflections.
fn paint_photo(
  r: &Request, path: &Path, w: i32, h: i32, gain: Color, weather: &Weather, air: Color, ice: Color,
) -> io::Result<()> {
  let source = image(&r.source)?;
  let (width, height) = image_size(&source).ok_or_else(|| invalid("Cannot read daylight image."))?;
  size(width as u32, height as u32)?;
  let pix = Pixbuf::from_file_at_scale(source, w, h, true).map_err(io::Error::other)?;
  let pix = pix.apply_embedded_orientation().unwrap_or(pix);
  let (w, h) = (pix.width() as usize, pix.height() as usize);
  let bytes = pix.read_pixel_bytes();
  let (stride, channels) = (pix.rowstride() as usize, pix.n_channels() as usize);
  let mut data = vec![0; w * h * 3];
  let bytes: &[u8] = bytes.as_ref();
  render_rows(&mut data, w * 3, |start, band| {
    for (i, line) in band.chunks_exact_mut(w * 3).enumerate() {
      let row = start + i;
      let mut light = weather.row::<true>(row as f64 / h as f64, air, ice);
      for (col, pixel) in line.chunks_exact_mut(3).enumerate() {
        let offset = row * stride + col * channels;
        let raw = std::array::from_fn(|k| bytes[offset + k] as f64 * gain[k]);
        let color = light(raw, col as f64 / w as f64, true, 0.5);
        let grain = noise((row * w + col) as u32) * 2. - 1.;
        pixel.copy_from_slice(&color.map(|v| (v + grain) as u8));
      }
    }
  });
  publish(r, path, w as i32, h as i32, data, Terrain::new(&r.source), false)
}

fn paint_frame<const ART: bool>(
  r: &Request, path: &Path, w: i32, h: i32,
) -> io::Result<f64> {
  let (alt, hour) = solar(r, r.time)?;
  let mut weather = Weather::from_icon(&r.weather);
  if let Some(pack) = r.pack {
    weather.settled = pack.open;
  }
  let snowy = weather.snow || r.pack.is_some_and(|p| p.sheltered > 0.);
  let cover = r.cloud_cover.unwrap_or(weather.cover);
  let direct = 1. - cover;
  weather.cover = cover;
  let cloud_fade = if r.cloud_cover.is_some() || weather.clear {
    smooth(cover / 0.38)
  } else { 1. };
  let daylight = smooth((alt + 10.) / 26.);
  let gold = smooth((alt + 10.) / 10.) * smooth((21. - alt) / 21.);
  let moon = moon(r.time, r.latitude, r.longitude);
  let lunar = moon.visible * moon.fraction * direct;
  let air = mix([32., 43., 66.], [195., 209., 220.], daylight);
  let ice = mix([89., 110., 145.], [244., 249., 255.], daylight);
  let night = 1. - daylight;
  let blue = twilight(alt) * (1. - cover * 0.68);
  let top = mix(
    mix([5., 12., 42.], [23., 47., 101.], lunar),
    [19., 98., 215.],
    daylight,
  );
  let top = mix(top, [30., 43., 100.], blue * 0.78);
  let horizon = mix(
    mix(
      mix([23., 32., 62.], [65., 81., 125.], lunar),
      [225., 245., 244.],
      daylight,
    ),
    [255., 168. - 23. * hour.sin(), 97.],
    gold * (1. - 0.65 * cover),
  );
  let horizon = mix(horizon, [242., 132., 141.], blue * 0.52);
  let terrain = Terrain::new(&r.source);
  let render = &terrain.landscape().render;
  let effects = r.effects.unwrap_or_else(|| terrain.effects());
  let pillars = render.artwork == Artwork::Pillars;
  let falls = render.artwork == Artwork::Falls;
  let dunes = render.artwork == Artwork::Dunes;
  let light_x = if alt > 0. {
    0.5 + 0.31 * hour.sin()
  } else {
    moon.x
  };
  let highlight = mix(
    [168., 207., 255.],
    [255., 247. - gold * 44., 198. - gold * 65.],
    daylight,
  );
  let sun_x = 0.5 + 0.31 * hour.sin();
  let view = View::new(w, h, terrain);
  let storm = lightning::Storm::new(&r.weather, terrain, &view, w, daylight);
  let aspect = w as f64 / h as f64;
  let sky_scale = (1. - 0.43 / view.height) / 0.57;
  let sun_y = (0.57 - 0.46 * (alt / 55.).tanh()) * sky_scale;
  let bow = 0.6 * r.droplets * smooth(alt / 5.) * smooth((32. - alt) / 14.) * smooth(direct / 0.5);
  let layer = terrain.landscape().artwork
    .map(|svg| illustration::load(svg, w, h, &view, path, r))
    .transpose()?;
  let rgba = layer.as_deref();
  let season = season::Season::new(terrain, &r.season_date)?;
  let gain = mix(
    mix([0.16, 0.22, 0.36], [0.37, 0.48, 0.69], lunar),
    [1.03, 1.02, 1.],
    daylight,
  );
  let gain = mix(gain, [1.04, 0.81, 0.66], gold);
  if !SCENES.contains(&r.source.as_str()) {
    paint_photo(r, path, w, h, gain, &weather, air, ice)?;
    return Ok(alt);
  }
  let painting = paint::scene(terrain);
  let painted = painting.is_some() && render.painter == Painter::Relief;
  let mut ridges: Vec<[f64; 5]> = if painted {
    Vec::new()
  } else {
    (0..w).map(|col| terrain.ridges(view.x(col as f64 / w as f64))).collect()
  };
  let shore = terrain.shore();
  let shade_strength = smooth(alt / 8.) * smooth(1. - cover / 0.88);
  let moonlight = lunar * night;
  let moonbow = if falls {
    iguazu::moonbow(moon.altitude, moonlight)
  } else {
    0.
  };
  let halo = if effects.moon_halo { moonlight::halo(cover) } else { 0. };
  let width = w as usize;
  let rows = h as usize;
  let mut canvas = ink::Canvas::new(&view, width, rows);
  let ambient = Ambient::at(r.time, r.ambient);
  let inversion = fog::inversion(r, terrain, alt, hour, direct);
  let cloud_shadow = effects.cloud_shadow.then(|| {
    clouds::Shadow::new(terrain, cover, alt, hour, ambient.clouds)
  }).flatten();
  let aurora = if effects.aurora {
    terrain.aurora(alt, direct, lunar, r.time + ambient.aurora_ms, w)
  } else {
    vec![]
  };
  // Low mist pools toward the shore, above the nearest ridges. Its shape
  // is stable between the same slow ambient updates as the other mist.
  let fog_centers = |ridges: &[[f64; 5]]| if weather.fog > 0. {
    ridges
      .iter()
      .enumerate()
      .map(|(col, heights)| {
        let x = col as f64 / w as f64 + ambient.mist;
        0.46 * shore.min(0.79)
          + 0.54 * heights[2].clamp(0.28, 0.72)
          + 0.11 * (texture(x * 6., 3.) - 0.5)
      })
      .collect()
  } else {
    vec![]
  };
  let side = if alt > 0. {
    sunlight::lateral(hour.sin(), alt, direct)
  } else {
    sunlight::lateral((moon.x - 0.5) / 0.31, moon.altitude, 0.32 * moonlight * smooth(-alt / 8.))
  };
  let silver = if effects.silver_snow {
    moonlight * smooth(moon.altitude / 25.) * smooth((-alt - 5.) / 5.)
  } else { 0. };
  let light = cel::Light {
    day: daylight, gold: smooth((alt + 9.) / 12.) * smooth((24. - alt) / 21.) * (1. - cover * 0.77),
    moon: lunar, side, cover, season, occlusion: effects.occlusion, silver, settled: weather.settled,
    enhanced_lighting: r.enhanced_lighting.unwrap_or(true),
  };
  let season = &light.season;
  let bank = (0..rows).find(|&row| view.y(row as f64 / h as f64) > shore).unwrap_or(rows);
  let drawn = matches!(terrain, Terrain::Fuji | Terrain::Lagoon | Terrain::Meteora);
  let center = (light_x * w as f64, if alt > 0. { sun_y } else { moon.y * sky_scale } * h as f64);
  let power = if alt > 0. { direct * smooth(alt / 5.) } else { moonlight * smooth(-alt / 7.) };
  let mut bottom = bank;
  if painting.is_some() || terrain == Terrain::Meteora {
    // Each painted backdrop covers the entire frame below the horizon.
    let horizon = if terrain == Terrain::Meteora { 440. } else { 565. };
    bottom = bottom.min(((horizon - canvas.top) * canvas.scale).ceil() as usize);
  }
  if !drawn && painting.is_none() {
    bottom = 0;
    for (edge, heights) in canvas.skyline.iter_mut().zip(&ridges) {
      let y = heights.iter().copied().fold(1., f64::min);
      *edge = ((1. - (1. - y) / view.height) * h as f64).ceil() as usize;
      bottom = bottom.max(*edge);
    }
  }
  let open = cel::sky(&mut canvas, bottom.min(bank), &light, center, alt > 0., &moon,
    power, halo, &aurora, terrain, ambient.clouds, cloud_fade);
  // Lightning is behind all silhouettes, including the gaps in the
  // landmark masks. Its reflection follows the same ripples as the sky.
  if let Some(storm) = &storm {
    storm.draw(&mut canvas, &view, bottom.min(bank));
  }
  if drawn {
    cel::coast(&mut canvas, terrain, r, &light, &view, bank, center, alt, power, open,
      &ambient, cloud_shadow.as_ref(), inversion, bow);
    cel::weather(&mut canvas, &view, bank, &weather, air, ice, &fog_centers(&ridges));
    publish(r, path, w, h, canvas.data, terrain, r.scheduled)?;
    return Ok(alt);
  }
  let shore_art = shore::Shore::new(terrain, &view, width, gain, daylight, side, season.winter);
  // Paint into the sky buffer itself. Keep a single contour per column
  // for the weather pass and for sampling the light above the water.
  if let Some((paint, _)) = painting {
    canvas.record = true;
    paint(&mut paint::Brush::new(&mut canvas, &light));
    canvas.record = false;
    let end = if painted {
      bank
    } else {
      // No background is visible below the lowest foreground crest.
      let lowest = ridges.iter().map(|r| r[2].min(r[3]).min(r[4])).fold(0., f64::max);
      bank.min(((lowest * 900. - canvas.top) * canvas.scale).ceil() as usize + 1)
    };
    canvas.draw(end);
    cel::sunlit_edges(&mut canvas, end, center.0, alt, power * open);
    // The farm and canyon have their own detailed foreground painters.
    if painted {
      // One painted silhouette replaces the five procedural relief layers.
      ridges = canvas.skyline.iter().map(|&y| [view.y(y as f64 / rows as f64); 5]).collect();
    } else {
      for (edge, heights) in canvas.skyline.iter_mut().zip(&ridges) {
        let y = heights[2..].iter().copied().fold(1., f64::min);
        *edge = (*edge).min(((1. - (1. - y) / view.height) * h as f64).ceil() as usize);
      }
    }
  }
  let fog_centers = fog_centers(&ridges);
  let shelter = water_shade(terrain, &ridges, view.span, alt, hour, cover);
  let surface_moon = alt <= 0. && moon_trail(terrain, 0.) > 0.;
  let exposed_disc = if power > 0. {
    let contour = painting.filter(|_| !painted).map(|_| {
      canvas.skyline.iter().map(|&y| [view.y(y as f64 / rows as f64); 5]).collect::<Vec<_>>()
    });
    open * disc_clearance(contour.as_deref().unwrap_or(&ridges), &view, center, rows, shore_art.as_ref(), rgba)
  } else {
    0.
  };
  let clearance = if alt > 0. { exposed_disc } else { 0. };
  let trail = cel::SunTrail::new(&light, highlight);
  let roughness = match render.water {
    Water::Surf | Water::Reef(_) => 1.15,
    Water::Channel | Water::Ice => 0.72,
    _ => 1.,
  };
  let reflection = if alt > 0. {
    smooth(alt / 7.) * direct * clearance
  } else {
    power * exposed_disc
  };
  let reflected_light = if alt > 0. {
    highlight
  } else {
    [200., 222., 251.]
  };
  let sample_radius = (0.005 * w as f64 / view.span).round().max(1.) as usize;
  // A ridge's exposure is shared by every row, including its reflection.
  let mut sunlight = if alt <= -5. && moonlight > 0. {
    sunlight::Sunlight::moonlit(&ridges, rgba, &view, &moon, moonlight * smooth((-alt - 5.) / 5.))
  } else {
    sunlight::Sunlight::new(&ridges, rgba, h as usize, &view, alt, hour, direct)
  };
  let snow_cover: Vec<[(f32, f32); 5]> = if snowy {
    (0..ridges.len())
      .map(|col| {
        let left = ridges[col.saturating_sub(sample_radius)];
        let right = ridges[(col + sample_radius).min(ridges.len() - 1)];
        std::array::from_fn(|k| {
          let rise = (right[k] - left[k]).abs();
          let amount = r
            .pack
            .map_or(1., |p| p.cover(ridges[col][k], sunlight.shade(col, k)));
          let x = view.x(col as f64 / w as f64) + 12.;
          let drift = 0.66 * texture(x * 92., k as f64) + 0.34 * texture(x * 381., k as f64);
          let cover = amount
            * (0.28 + 0.61 * drift)
            * (1. - 0.75 * smooth(rise / 0.055))
            * (1. - 0.105 * k as f64);
          (cover as f32, (1. / (0.005 + 0.034 * drift * amount)) as f32)
        })
      })
      .collect()
  } else {
    vec![]
  };
  // Snow retention uses direct exposure, before we account for ambient shade.
  if effects.occlusion && render.painter == Painter::Relief && !painted {
    sunlight.occlude(&ridges, &view, render.haze_by_layer);
  }
  let base = mix([8., 16., 34.], season.base(terrain.base()), daylight);
  let bank_light = mix(air, horizon, 0.38);
  let valley = if inversion > 0. {
    fog::columns(&ridges, &view, shore, inversion)
  } else {
    vec![]
  };
  let mist = if r.mist > 0. {
    fog::columns(&ridges, &view, shore, r.mist)
  } else {
    vec![]
  };
  let ground_shadow = shore_art.as_ref().and_then(|art| {
    shore::GroundShadow::new(terrain, art, &view, hour, alt, cover)
  });
  let mut relief = relief::Relief::new(terrain, season, gain, horizon, side, gold * direct);
  if terrain == Terrain::Glacier {
    relief.ice_sun = (view.x(sun_x), clearance * direct * smooth((65. - alt) / 26.));
  }
  let tuscany = (render.painter == Painter::Farmland).then(|| {
    let shadow = if alt > 0. {
      tuscany::Shadow::new(hour.sin(), alt, direct)
    } else {
      let strength = 0.32 * moonlight * smooth(-alt / 8.);
      tuscany::Shadow::new((moon.x - 0.5) / 0.31, moon.altitude, strength)
    };
    tuscany::Scene::new(season, gain, horizon, side, shadow, effects.occlusion)
  });
  let canyon = (render.painter == Painter::Mesas).then(|| {
    canyon::Scene::new(gain, horizon, side, season.winter, effects.occlusion, silver)
  });
  if silver > 0. {
    relief.silver_snow(silver);
  }
  // Compute visibility before shading so ray sampling is independent of
  // the order in which worker threads paint the rows.
  let mut sky = Vec::new();
  let mut exposed = 0.;
  let mut disc = 0.;
  if pillars && alt > 0. {
    let bytes = rgba.unwrap();
    let skyline: Vec<_> = ridges
      .iter()
      .map(|r| r.iter().copied().fold(1., f64::min))
      .collect();
    sky.resize(width * rows, 0u8);
    for (row, line) in sky.chunks_exact_mut(width).enumerate() {
      let y = row as f64 / h as f64;
      let scene_y = view.y(y);
      for (col, visibility) in line.iter_mut().enumerate() {
        let x = col as f64 / w as f64;
        if scene_y < skyline[col] {
          let alpha = bytes[(row * width + col) * 4 + 3];
          *visibility = ((1. - pillar_coverage(alpha)) * 255.) as u8;
        }
        if (y - sun_y).abs() < 0.043 {
          let d = ((x - sun_x) * aspect).powi(2) + (y - sun_y).powi(2);
          let weight = smooth((0.0018 - d) / 0.0002);
          exposed += weight * *visibility as f64 / 255.;
          disc += weight;
        }
      }
    }
  }
  let visibility = if pillars && disc > 0. {
    open * exposed / disc
  } else {
    clearance
  };
  let pillar = sun_pillar(r, alt, direct) * visibility;
  let cascade = if pillars && hour < 0. {
    daylight * smooth((40. - alt) / 23.) * (1. - weather.fog)
  } else {
    0.
  };
  let banks: Vec<_> = if cascade > 0. {
    (0..width)
      .map(|i| zhangjiajie::banks(view.x(i as f64 / w as f64), ambient.mist))
      .collect()
  } else {
    Vec::new()
  };
  let ray_columns: Vec<_> = if exposed > 0. {
    (0..width).map(|col| ray_axis(col, width, sun_x)).collect()
  } else {
    vec![]
  };
  let transmission: [f64; 256] = std::array::from_fn(|a| a as f64 / 255.);
  // The illustrated beach has palms and granite in front of the water.
  // Reflect the other scenes in place, before the precipitation pass.
  let mirror = shore < 1. && !ART;
  let split = if mirror { bank } else { rows };
  let surface_weather = !mirror && painting.is_none() && (weather.cover > 0. || weather.fog > 0.);
  // The sky is already complete. Only start the land pass at the highest
  // occupied row, allowing for a landmark that rises above the ridges.
  let first = if !ART && !surface_weather && mist.is_empty()
    && pillar == 0. && bow == 0.
  {
    let crest = canvas.skyline.iter().copied().min().unwrap_or(0);
    let landmark = render.landmark.map_or(rows, |((_, _, height, foot), _)| {
      ((foot - height - canvas.top) * canvas.scale) as usize
    });
    crest.min(landmark.saturating_sub(2)).min(split)
  } else { 0 };
  let foam = light.tone(0xd9ffff, 0xffdb9c, 0xffac8e, 0x7dabdf);
  let columns: Vec<_> = (0..width).map(|i| i as f64 / w as f64).collect();
  // Moon shadow taps project independently in x and y. The same alpha
  // channel now serves the drawn contour, moon shadows and settled snow.
  let project = |p: f64, target: f64, size: usize| {
    [0.015, 0.03, 0.045, 0.06].map(|t| ((p + (target - p) * t) * size as f64) as usize)
  };
  let shadow_columns: Vec<_> = if ART && rgba.is_some() && moonlight > 0. {
    columns.iter().map(|column| project(*column, moon.x, width)).collect()
  } else {
    Vec::new()
  };
  let paint_rows = |start_row: usize, chunk: &mut [u8], reflected: &[u8]| {
    for (local, line) in chunk.chunks_exact_mut(width * 3).enumerate() {
      let row = start_row + local;
      let y = row as f64 / h as f64;
      let scene_y = view.y(y);
      let water = scene_y > shore;
      let mist_y = scene_y - shore.min(0.75);
      // The two overlapping layers use the same vertical profile across a row.
      let low_mist = !mist.is_empty() && (-0.17..0.03).contains(&mist_y);
      let (upper, lower) = if low_mist {
        (
          smooth(1. - (mist_y + 0.09).abs() / 0.08),
          smooth(1. - (mist_y + 0.05).abs() / 0.08),
        )
      } else {
        (0., 0.)
      };
      let damp = 0.22 * r.damp * smooth((y - 0.29) / 0.57);
      let (depth, phase, ripple) = water_row(scene_y, shore);
      let edge = smooth(depth / 0.055);
      let tint = terrain.water_tint(top, gain, depth);
      let opacity = edge * (0.29 + 0.34 * depth + ripple * 1.8).clamp(0., 0.71);
      let mut waves = texture_line(if water {
        phase + ambient.water * 680.
      } else {
        (y + ambient.water) * 680.
      });
      // The fixed offset keeps the lattice positive in panoramas. Scaling
      // the offset with depth would move each crest several cells per row.
      let frequency = 66. - 45. * depth;
      let phase_x = 16384. + (view.left - 0.5) * frequency;
      let step_x = view.span * frequency;
      let terrain_v = if water {
        2. * shore - scene_y + ripple
      } else {
        scene_y
      };
      let v = if water {
        1. - (1. - terrain_v) / view.height
      } else {
        y
      };
      // A shallow, almost level cloud top behind the two nearest ridges.
      let band = !valley.is_empty() && (0.36..0.58).contains(&terrain_v);
      let layer = |top| smooth((terrain_v - top) / 0.045) * smooth((0.58 - terrain_v) / 0.12);
      let bank_weights = if band {
        (layer(0.36), layer(0.405))
      } else {
        (0., 0.)
      };
      let sky_y = v / (0.63 * sky_scale);
      let background = mix(top, horizon, smooth(sky_y));
      let trail_depth = if falls { ((y - 0.84) / 0.16).max(0.) } else { depth };
      let glint_scale = if alt > 0. {
        view.span * 1600. / ((12. + 65. * trail_depth) * roughness)
      } else if surface_moon {
        aspect / moon_trail(terrain, depth)
      } else {
        aspect / (0.68 + 0.94 * smooth(depth))
      };
      let intensity = reflection * edge;
      let chop = if clearance > 0. && (water || falls) {
        noise((((scene_y + ambient.water) * 680.) as u32) + 132)
      } else {
        0.
      };
      let highlight_water = |lake, x: f64, wave, power| {
        if alt <= 0. {
          return glint(lake, reflected_light, x - light_x, wave, power, glint_scale);
        }
        let dx = (x - light_x) * glint_scale;
        if power > 0. && dx.abs() < 4.2 {
          trail.paint(lake, power, dx, wave, chop, false)
        } else {
          lake
        }
      };
      let moon_glint = |lake, x: f64, wave: f64| {
        if intensity == 0. {
          return lake;
        }
        let dx = (x - light_x) * glint_scale;
        let crest = smooth((wave - 0.51) * 10.);
        let silver = (0.12 + 0.84 * crest) / (1. + 220. * dx * dx);
        mix(lake, reflected_light, intensity * silver)
      };
      let mut water_line = terrain.water_line(scene_y, ripple, gain);
      let mut season_line = season.water_line(scene_y, gain);
      let surface_color = |c, col: usize, wave: f64| {
        let mut lake = mix(c, tint, opacity);
        let mut intensity = intensity;
        if let Some(&reach) = shelter.get(col) {
          // Break the outer edge with the same crests as the reflection.
          let distance = scene_y - shore + (wave - 0.5) * 0.018;
          let shade = shade_strength * smooth((reach - distance) / 0.022);
          // Keep blue skylight in the shadow and warm the exposed channel.
          let sun = (shade_strength - shade) * edge;
          lake[0] *= 1. + 0.13 * sun - 0.42 * shade;
          lake[1] *= 1. + 0.10 * sun - 0.35 * shade;
          lake[2] *= 1. + 0.04 * sun - 0.23 * shade;
          intensity *= 1. - shade;
        }
        // Broken light along just the windward lips. Ink below the crest
        // uses the local pigment so the salt flats stay paler than a fjord.
        if wave > 0.81 {
          lake = mix(lake, foam, 0.49 * edge * smooth((wave - 0.81) * 24.));
        } else if wave < 0.19 {
          lake = mix(lake, tint, 0.42 * edge * smooth((0.19 - wave) * 17.));
        }
        (lake, intensity)
      };
      let mut lake_color = |c, col, x, wave: f64| {
        let (mut lake, intensity) = surface_color(c, col, wave);
        // Keep surf, sand and ice masks above the glitter. Clear reef
        // pigment sits below the sunlit surface.
        let reef_sun = alt > 0. && matches!(render.water, Water::Reef(_));
        if !surface_moon && !reef_sun {
          lake = highlight_water(lake, x, wave, intensity);
        }
        let lake = water_line(lake, view.x(x), aurora.get(col));
        // Surface highlights sit above the reef tint, but below seasonal ice.
        let lake = if surface_moon {
          moon_glint(lake, x, wave)
        } else if reef_sun {
          highlight_water(lake, x, wave, intensity)
        } else {
          lake
        };
        season_line(lake, x)
      };
      if !reflected.is_empty() {
        let scale = h as f64 / view.height;
        let center = h as f64 - (1. - terrain_v) * scale;
        let amplitude = (0.004 + 0.038 * depth) * scale;
        let sample = |x: f64| {
          let wave = waves(phase_x + x * step_x);
          ((center + (wave - 0.5) * amplitude + 0.5) as usize, wave)
        };
        if surface_moon && render.water == Water::Plain && !season.changes_water() {
          mirror_line(line, reflected, &columns, sample, |c, _, x, wave| {
            moon_glint(mix(c, tint, opacity), x, wave)
          });
        } else if surface_moon {
          mirror_line(line, reflected, &columns, sample, |c, col, x, wave| {
            let (lake, _) = surface_color(c, col, wave);
            let lake = water_line(lake, view.x(x), aurora.get(col));
            season_line(moon_glint(lake, x, wave), x)
          });
        } else if alt > 0. && matches!(render.water, Water::Plain | Water::Northern | Water::Ice | Water::Channel)
          && aurora.is_empty() && !season.changes_water()
        {
          // Outside the trail only the underlying waves and bank shadows remain.
          let radius = 4.2 / glint_scale;
          let wash = render.water.wash(scene_y, gain);
          let left = light_x - radius;
          let right = light_x + radius;
          mirror_line(line, reflected, &columns, sample, |c, col, x, wave| {
            let (lake, power) = surface_color(c, col, wave);
            let lake = if x >= left && x <= right && power > 0. {
              trail.paint(lake, power, (x - light_x) * glint_scale, wave, chop, false)
            } else {
              lake
            };
            wash.map_or(lake, |(color, amount)| mix(lake, color, amount))
          });
        } else {
          mirror_line(line, reflected, &columns, sample, lake_color);
        }
        continue;
      }
      let bow_y = 0.57 * sky_scale + alt * 0.011 - v;
      let rise = sun_y - v;
      let shaft = pillar * smooth(rise / 0.05) * smooth(1. - rise / 0.26);
      let sky_light = |c, x: f64| {
        if shaft > 0. {
          let dx = ((x - sun_x) * aspect).abs();
          let glow = 0.7 * smooth(1. - dx / 0.025) + 0.3 * smooth(1. - dx / 0.065);
          mix(c, [255., 211., 145.], shaft * glow)
        } else if bow > 0. {
          rainbow(c, (x - (1. - sun_x)) * aspect, bow_y, bow)
        } else {
          c
        }
      };
      let mut weather_row = weather.row::<false>(y, air, ice);
      let lightning = storm.as_ref().filter(|_| water).map(|s| s.row(terrain_v, true));
      let mut fields = tuscany.as_ref().map(|scene| scene.row(terrain_v));
      let mut mesas = canyon.as_ref().map(|scene| {
        let mut rocks = scene.row(terrain_v);
        let tree = scene.tree(terrain_v);
        let mut scan = relief::scanline(&view, &ridges, render.relief_samples, move |_, x, k, v, heights| {
          rocks(x, k, (v - heights[k]).max(0.))
        });
        move |col, x, k| tree(x).unwrap_or_else(|| scan(col, k, terrain_v))
      });
      // Evaluate diffuse light with the material. The native-resolution
      // silhouette and the narrow snow line still use each column's height.
      let mut material = relief.row(terrain_v);
      let snow_light = relief.snow(terrain_v);
      let mut landscape = relief::scanline(&view, &ridges, render.relief_samples, |col, x, k, v, heights| {
        let color = material(x, k, v, heights);
        sunlight.light(color, col, k, (v - heights[k]).max(0.), snow_light)
      });
      let mut terrain_mist = render.mist.row(terrain_v, water, gain, ambient.mist);
      let mut cloud_row = cloud_shadow.as_ref().map(|s| s.row(terrain_v, view.span, width));
      // On clear days only the indexed landmarks remain to be composited.
      // Don't shade every pixel of finished vector artwork a second time.
      if painted && !water && !low_mist && !band && !snowy && shaft == 0. && bow == 0.
        && damp == 0. && cloud_row.is_none() && terrain_mist.is_none()
      {
        if let Some(art) = &shore_art {
          for (col, out) in line.chunks_exact_mut(3).enumerate() {
            if let Some(c) = art.sample(col, terrain_v) {
              out.copy_from_slice(&c.map(|v| v as u8));
            }
          }
        }
        if let Some(shadow) = &ground_shadow {
          shadow.paint(line, scene_y);
        }
        continue;
      }
      // Finished vector land already has its colors and silhouette. Apply
      // weather directly to those pixels without reconstructing ridge layers.
      if painted && !ART && !water && !band && !snowy && shaft == 0. {
        for (col, (out, &x)) in line.chunks_exact_mut(3).zip(&columns).enumerate() {
          let ink = shore_art.as_ref().and_then(|art| art.sample(col, terrain_v));
          let ground = ink.is_some() || row >= canvas.skyline[col];
          if !ground && !low_mist && bow == 0. {
            continue;
          }
          let mut c = ink.unwrap_or_else(|| std::array::from_fn(|k| out[k] as f64));
          if ground {
            if ink.is_none() {
              if let Some(sample) = &mut terrain_mist {
                c = sample(c, 2, view.x(x), terrain_v);
              }
              if damp > 0. {
                c = c.map(|v| v * (1. - damp));
              }
            }
            if let Some(shade) = &mut cloud_row {
              let light = 1. - shade(col);
              c = c.map(|v| v * light);
            }
          } else if bow > 0. {
            c = sky_light(c, x);
          }
          if low_mist {
            let (high, low) = mist[col];
            c = mix(c, air, high * upper + low * lower);
          }
          let dither = grain(row, col);
          out.copy_from_slice(&c.map(|v| (v + dither) as u8));
        }
        if let Some(shadow) = &ground_shadow {
          shadow.paint(line, scene_y);
        }
        continue;
      }
      let mut mist_line = texture_line(scene_y * 34.);
      let art_y = scene_y.max(0.);
      let pillar_haze = mix(top, horizon, smooth(y / 0.63));
      let mut foam = texture_line(art_y * 630.);
      let mut streams = texture_line(art_y * 9.);
      let art_gain = gain.map(|v| v * (1.02 - 0.16 * smooth((art_y - 0.78) / 0.22)));
      let art_haze = 0.61 * render.haze * smooth((0.92 - art_y) / 0.67);
      let mist_band = if falls {
        smooth((art_y - 0.55) / 0.28) * smooth((0.96 - art_y) / 0.15)
      } else {
        smooth((art_y - 0.25) / 0.39) * smooth((0.86 - art_y) / 0.25)
      };
      let art_mist = if pillars || falls { mist_band * 0.33 } else { 0. };
      let shadow_rows = project(y, moon.y, rows).map(|sy| width * sy);
      let shadows = !shadow_columns.is_empty() && y > moon.y;
      // The arc is anchored to the spray in the landscape, opposite the moon.
      let bow_height = 0.57 + moon.altitude * 0.011 - scene_y;
      let spray = moonbow * smooth((scene_y - 0.43) * 8.) * smooth((0.85 - scene_y) * 9.);
      let rays = exposed > 0. && y > sun_y + 0.043;
      let ray_rows = if rays {
        ray_axis(row, rows, sun_y).map(|sy| sy * width)
      } else {
        [0; 32]
      };
      let bare_sky = !water && !low_mist && !surface_weather && shaft == 0. && bow == 0.
        && !rays && !shadows;
      for (col, (out, column)) in line.chunks_exact_mut(3).zip(&columns).enumerate() {
        let i = row * w as usize + col;
        let x = *column;
        let mut ground;
        let mut color = {
          let offset = i * 4;
          let opaque =
            ART && rgba.is_some_and(|bytes| bytes[offset + 3] >= if pillars { 112 } else { 255 });
          let heights = &ridges[col];
          let wave = if water && !opaque {
            waves(phase_x + x * step_x)
          } else {
            0.
          };
          let surface = if water {
            terrain_v + (wave - 0.5) * (0.004 + 0.038 * depth)
          } else {
            terrain_v
          };
          let ink = shore_art.as_ref().and_then(|art| art.sample(col, surface));
          let ridge = if opaque || ink.is_some() { None } else if painting.is_some() {
            if render.painter != Painter::Relief {
              heights.iter().rposition(|height| surface >= *height).filter(|&k| k >= 2)
                .or_else(|| (row >= canvas.skyline[col]).then_some(0))
            } else {
              (row >= canvas.skyline[col]).then_some(2)
            }
          } else {
            heights.iter().rposition(|height| surface >= *height)
          };
          ground = !water && ridge.is_some();
          let mut c = background;
          if !opaque {
            if let Some(ink) = ink {
              c = ink;
              ground = !water;
            } else if ridge.is_none() {
              if bare_sky && (!ART || rgba.unwrap()[offset + 3] == 0) {
                continue;
              }
              if !water {
                c = std::array::from_fn(|k| out[k] as f64);
              }
              c = sky_light(c, x);
              if let Some(bolt) = &lightning {
                c = bolt(c, col);
              }
            }
            // Even the illustrated foregrounds sit in the same layered atmosphere.
            if let Some(k) = ridge {
              let depth = if painted {
                (row - canvas.skyline[col]) as f64 * view.height / rows as f64
              } else { surface - heights[k] };
              let world_x = view.x(x);
              c = if painting.is_some() && (render.painter == Painter::Relief || k < 2) {
                let paint = std::array::from_fn(|k| out[k] as f64);
                match &mut terrain_mist {
                  Some(sample) => sample(paint, k, world_x, surface),
                  None => paint,
                }
              } else if let Some(shade) = &mut fields {
                shade(world_x, k, depth)
              } else if let Some(shade) = &mut mesas {
                shade(col, world_x, k)
              } else {
                let color = landscape(col, k, surface);
                match &mut terrain_mist {
                  Some(sample) => sample(color, k, world_x, surface),
                  None => color,
                }
              };
              if snowy && depth >= 0. && depth < 0.039 {
                let (cover, falloff) = snow_cover[col][k];
                let cap = smooth((0.71 - depth * f64::from(falloff)) * 5.);
                c = mix(c, ice, f64::from(cover) * cap);
              }
              if ground && damp > 0. {
                c = c.map(|value| value * (1. - damp));
              }
              if band && k < 3 {
                let (high, low) = valley[col];
                let density = high * bank_weights.0 + low * bank_weights.1;
                c = mix(c, bank_light, density * [1.65, 1.25, 0.65][k]);
              }
            }
            if let Some(shade) = &mut cloud_row {
              if ground || ridge.is_some() {
                let light = 1. - shade(col);
                c = c.map(|v| v * light);
              }
            }
            if water {
              c = lake_color(c, col, x, wave);
            }
          }
          if let Some(bytes) = rgba.filter(|_| ART) {
            let alpha = bytes[offset + 3];
            let coverage = if pillars { pillar_coverage(alpha) } else { alpha as f64 / 255. };
            if alpha != 0 {
              let mut foreground = std::array::from_fn(|k| bytes[offset + k] as f64 * art_gain[k]);
              let y = art_y;
              let u = view.x(x) + 12.;
              let [red, blue] = [bytes[offset], bytes[offset + 2]];
              let pool = falls && blue > 115 && y >= 0.84;
              if bytes[offset + 3] >= 96 {
                ground = !pool && !(falls && red > 145 && blue > 160);
              }
              // Keep the painted rock and dune faces flat. Only the falls
              // need extra strokes: vertical streams above a choppy pool.
              if falls && !ground {
                let detail = if pool { foam(u * 62.) } else { streams(u * 620.) - 0.15 };
                let shade = 0.96 + cel::bands(detail) * 0.08;
                foreground = foreground.map(|v| v * shade);
              } else if ground && (damp > 0. || cloud_row.is_some()) {
                let shade = 1. - damp - cloud_row.as_mut().map_or(0., |shade| shade(col));
                foreground = foreground.map(|v| v * shade);
              }
              // On Anse the painted tide line crosses the transparent
              // reef wash. Neither contour is an upright cliff.
              if !pool && !water {
                foreground = sunlight.foreground(foreground, col, y);
              }
              foreground = mix(foreground, base, if dunes { 0.07 } else { 0.04 });
              let green = bytes[offset + 1];
              if !r.season_date.is_empty() && green > red && green > blue && red < 100 {
                foreground = season.foliage(foreground, 0.66, green as f64 / 200., gain);
              }
              foreground = mix(foreground, horizon, art_haze);
              if pool {
                foreground = highlight_water(
                  mix(foreground, top, 0.32),
                  x,
                  waves((x - light_x + 1.) * 85.),
                  0.45 * reflection,
                );
              }
              if weather.settled > 0. && row > 0 && ground {
                let above = row.saturating_sub((h / 100) as usize);
                let exposed = 1. - bytes[(above * width + col) * 4 + 3] as f64 / 255.;
                foreground = mix(foreground, ice, 0.75 * weather.settled * exposed);
              }
              if !banks.is_empty() && (0.35..0.86).contains(&y) {
                let veil = zhangjiajie::cascade(banks[col], view.x(x), y, red, blue);
                foreground = mix(foreground, horizon, cascade * veil * 0.76);
              }
              if art_mist > 0. {
                foreground = mix(foreground, horizon, art_mist * mist_line((u + ambient.mist) * 8.));
              }
              if spray > 0. && blue > 80 && !pool {
                let dx = (view.x(x) - 0.5 - 0.55 * (0.5 - moon.x)) * 1.78;
                let droplets = smooth((blue as f64 - 80.) / 75.);
                foreground = rainbow(foreground, dx, bow_height, 0.33 * spray * droplets);
              }
              if pillars {
                foreground = mix(pillar_haze, foreground, alpha as f64 / (255. * coverage));
              }
              c = if opaque { foreground } else { mix(c, foreground, coverage) };
            }
            // Project nearby silhouettes into the mist toward the viewer.
            if shadows && !opaque {
              let mut shadow = 0.;
              for (start, sx) in shadow_rows.into_iter().zip(shadow_columns[col]) {
                shadow += bytes[(start + sx) * 4 + 3].saturating_sub(alpha) as f64 / 1020.;
              }
              c = c.map(|channel| channel * (1. - 0.35 * shadow * lunar * night));
            }
            // Integrate sky visibility towards the moving sun through the mist.
            // Opaque foreground cliffs occlude both the glow and the shafts.
            // Below the disc we know how much sunlight clears the skyline.
            // Fade the rays continuously as a peak crosses the sun.
            if rays && coverage < 1. && ((x - sun_x) * aspect).abs() < 1.15 {
              let mut sum = 0.;
              for (&start, &sx) in ray_rows.iter().zip(&ray_columns[col]) {
                sum += transmission[sky[start + sx] as usize];
              }
              let distance = ((x - sun_x) * aspect).hypot(y - sun_y);
              let angle = ((x - sun_x) * aspect).atan2(y - sun_y);
              let shafts = 0.55 + 0.3 * (17. * angle).cos() + 0.15 * (39. * angle).sin();
              let beam = smooth(alt / 9.)
                * visibility
                * shafts
                * direct
                * smooth((y - sun_y - 0.043) / 0.12)
                * (1. - smooth(distance / 1.15))
                * (1. - smooth(coverage));
              c = mix(c, [255., 235. - gold * 39., 174.], beam * sum / 37.);
            }
          }
          c
        };
        if low_mist {
          let (high, low) = mist[col];
          color = mix(color, air, high * upper + low * lower);
        }
        if surface_weather {
          let bank = fog_centers
            .get(col)
            .map_or(0.5, |center| smooth(1. - (scene_y - center).abs() / 0.23));
          color = weather_row(color, x, ground, bank);
        }
        let grain = grain(row, col);
        out.copy_from_slice(&color.map(|channel| (channel + grain) as u8));
      }
      if let Some(shadow) = &ground_shadow {
        shadow.paint(line, scene_y);
      }
    }
  };
  let (land, water) = canvas.data.split_at_mut(split * width * 3);
  render_rows(&mut land[first * width * 3..], width * 3, |start, chunk| {
    paint_rows(first + start, chunk, &[])
  });
  if !water.is_empty() {
    render_rows(water, width * 3, |start, chunk| {
      paint_rows(start + bank, chunk, land)
    });
  }
  if let Some((_, foreground)) = painting {
    foreground(&mut paint::Brush::new(&mut canvas, &light));
    canvas.draw(rows);
  }
  if mirror || painting.is_some() {
    cel::weather(&mut canvas, &view, bank, &weather, air, ice, &fog_centers);
  }
  drop(shore_art);
  drop(layer);
  drop(sky);
  drop(sunlight);
  drop(shadow_columns);
  drop(columns);
  drop(ridges);
  publish(r, path, w, h, canvas.data, terrain, r.scheduled)?;
  Ok(alt)
}

fn publish(
  r: &Request, path: &Path, w: i32, h: i32, mut data: Vec<u8>, terrain: Terrain, scheduled: bool,
) -> io::Result<()> {
  if let Some(position) = r.show_place {
    if SCENES.contains(&r.source.as_str()) {
      position.draw(terrain, &mut data, w, h)?;
    }
  }
  let tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
  let mut encoder = png::Encoder::new(tmp.as_file(), w as u32, h as u32);
  encoder.set_color(png::ColorType::Rgb);
  encoder.set_filter(png::FilterType::Sub);
  encoder.set_compression(png::Compression::Fast);
  let mut writer = encoder.write_header()?;
  if scheduled {
    frame_png::write(&mut writer, &data, w as usize * 3)?;
  } else {
    writer.write_image_data(&data)?;
  }
  writer.finish()?;
  tmp.persist(path)?;
  Ok(())
}

// Ordered dither keeps gradients free of bands and compresses well.
fn grain(row: usize, col: usize) -> f64 {
  const DITHER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
  DITHER[(row & 3) * 4 + (col & 3)] as f64 / 16. - 0.46875
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn scene_profiles_cover_crops_and_panorama_edges() {
    for id in SCENES {
      let terrain = Terrain::new(id);
      let scene = terrain.landscape();
      assert_eq!(scene.id, id);
      assert!((0. ..=1.).contains(&scene.render.focus));
      for x in [-0.4, 0., 0.5, 1., 1.4] {
        assert!(terrain.ridges(x).into_iter().all(f64::is_finite), "{id} at {x}");
      }
      if scene.render.artwork != Artwork::Standard {
        assert!(scene.artwork.is_some(), "{id}");
      }
    }
  }

  #[test]
  fn reef_and_ice_samples_are_independent_of_scan_order() {
    let winter = season::Season::new(Terrain::Alpine, "2026-01-15").unwrap();
    let gain = [0.4, 0.5, 0.7];
    let lake = [18., 31., 72.];
    for y in [0.71, 0.86, 0.98] {
      let mut reef = Terrain::Lagoon.water_line(y, 0., gain);
      let mut ice = winter.water_line(y, gain);
      for x in [0., 0.01, 0.015, 0.7, 0.99, 0.01] {
        assert_eq!(
          reef(lake, x, None),
          Terrain::Lagoon.water_line(y, 0., gain)(lake, x, None)
        );
        assert_eq!(ice(lake, x), winter.water_line(y, gain)(lake, x));
      }
    }
  }

  #[test]
  fn water_shade_follows_the_sun_and_shortens_at_noon() {
    let mut ridges = [[1.; 5]; 101];
    ridges[50][4] = 0.32;
    let cast = |alt, hour, cover| water_shade(Terrain::Fjord, &ridges, 1., alt, hour, cover);
    let morning = cast(20., -1., 0.);
    let evening = cast(20., 1., 0.);
    assert!(morning[55] > 0. && morning[45] == 0.);
    assert_eq!(morning[55], evening[45]);
    assert!(morning[50] > cast(65., 0., 0.)[50]);
    assert!(cast(-1., 0., 0.).is_empty());
    assert!(cast(30., 0., 0.88).is_empty());
    assert!(water_shade(Terrain::Fuji, &ridges, 1., 30., 0., 0.).is_empty());
  }

  #[test]
  fn moon_trails_widen_toward_the_viewer() {
    for terrain in SCENES.map(Terrain::new) {
      if terrain.shore() == 1. || terrain == Terrain::Iceland {
        assert_eq!(moon_trail(terrain, 0.5), 0.);
        continue;
      }
      assert!(moon_trail(terrain, 0.) > 0.);
      assert!(moon_trail(terrain, 1.) > moon_trail(terrain, 0.));
    }
    assert!(moon_trail(Terrain::Lagoon, 0.5) > moon_trail(Terrain::Alpine, 0.5));
    assert!(moon_trail(Terrain::Lofoten, 0.9) > moon_trail(Terrain::Fuji, 0.9));
  }

  #[test]
  fn ridge_eclipses_moon_reflection_gradually() {
    let view = View::new(160, 90, Terrain::Alpine);
    let at = |y| disc_clearance(&[[0.4; 5]; 160], &view, (80., y * 90.), 90, None, None);
    assert_eq!(at(0.3), 1.);
    assert!((at(0.4) - 0.5).abs() < 1e-8);
    assert_eq!(at(0.5), 0.);
  }
  #[test]
  fn a_landmark_casts_across_the_light_trail_even_above_the_ridge() {
    let view = View::new(1600, 900, Terrain::AngkorWat);
    let temple = shore::Shore::new(Terrain::AngkorWat, &view, 1600, [1.; 3], 1., 0., 0.);
    let ridges = vec![[0.65; 5]; 1600];
    let at = |x| disc_clearance(&ridges, &view, (x, 516.), 900, temple.as_ref(), None);
    assert!(at(800.) < 0.1);
    assert_eq!(at(120.), 1.);
  }

  #[test]
  fn clearing_the_sky_keeps_the_landscape_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frame.png");
    let frame = |weather: &str| {
      let request: Request = serde_json::from_value(json!({
        "time":1782043200000_i64, "latitude":45, "longitude":0,
        "source":"scene:great-wall", "preview":true, "weather":weather,
      })).unwrap();
      paint(&request, &path, 320, 180).unwrap();
      Pixbuf::from_file(&path).unwrap().read_pixel_bytes()
    };
    let default = frame("");
    let sun = frame("sun");
    assert_eq!(sun, frame("moon"));
    assert_ne!(default[..40 * 960], sun[..40 * 960]);
    assert_eq!(default[140 * 960..], sun[140 * 960..]);
  }
  #[test]
  fn twilight_peaks_below_the_horizon() {
    assert_eq!(twilight(-13.), 0.);
    assert_eq!(twilight(-5.), 1.);
    assert!(twilight(0.) > 0. && twilight(0.) < 1.);
    assert_eq!(twilight(6.), 0.);
  }
  #[test]
  fn scanline_reuses_noise_without_changing_interpolation() {
    for y in [-0.2, 0., 0.98, 1., 44.53] {
      let mut line = texture_line(y);
      for col in -10..1024 {
        let x = col as f64 / 31.;
        assert_eq!(line(x), texture(x, y));
      }
    }
  }

  #[test]
  fn fishing_village_and_reflection_survive_a_portrait_crop() {
    let request: Request = serde_json::from_value(json!({
      "time":1782043200000_i64,"latitude":45,"longitude":0,
      "source":"scene:lofoten","preview":true
    }))
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reine.png");
    for (w, h) in [(640, 360), (360, 640), (1024, 288)] {
      paint(&request, &path, w, h).unwrap();
      let view = View::new(w, h, Terrain::Lofoten);
      let image = Pixbuf::from_file(&path).unwrap();
      let bytes = image.read_pixel_bytes();
      let mut red = [0; 2];
      for row in 0..h {
        let y = view.y(row as f64 / h as f64);
        if (y - 0.69).abs() > 0.075 {
          continue;
        }
        for col in 0..w {
          let i = (image.rowstride() * row + col * image.n_channels()) as usize;
          if bytes[i] > bytes[i + 1].saturating_add(42) {
            red[usize::from(y > 0.69)] += 1;
          }
        }
      }
      assert!(red[0] > 50 && red[1] > 50, "{w}×{h}: {red:?}");
    }
  }

  #[test]
  fn bands_include_the_partial_last_row_group() {
    let stride = 1024 * 3;
    let mut data = vec![0; stride * 371];
    render_rows(&mut data, stride, |start, bytes| {
      for (row, line) in bytes.chunks_exact_mut(stride).enumerate() {
        line.fill((start + row + 1) as u8);
      }
    });
    for (row, line) in data.chunks_exact(stride).enumerate() {
      assert!(line.iter().all(|&v| v == (row + 1) as u8));
    }
  }

  #[test]
  fn distant_pillars_block_direct_light_but_leave_gaps_open() {
    let layer = landscape(
      art("scene:zhangjiajie").unwrap(),
      1600,
      900,
      &View::new(1600, 900, Terrain::Pillars),
    )
    .unwrap();
    let alpha = |x: usize| layer[(380 * 1600 + x) * 4 + 3];
    assert!(alpha(830) < 255);
    assert_eq!(pillar_coverage(alpha(830)), 1.);
    assert_eq!(pillar_coverage(alpha(690)), 0.);
    assert_eq!(pillar_coverage(56), 0.5);
  }
  #[test]
  fn terrain_catalog_and_aurora_visibility() {
    for id in SCENES.into_iter().skip(1) {
      assert!(Terrain::new(id) != Terrain::Alpine, "{id}");
    }
    let lights = |alt, direct| Terrain::Lofoten.aurora(alt, direct, 0., 1718971200000, 320);
    assert!(lights(4., 1.).is_empty());
    assert!(lights(-20., 0.).is_empty());
    assert_eq!(lights(-20., 1.).len(), 320);
    assert!(!Terrain::Fuji.effects().aurora);
  }
  #[test]
  fn collections_respect_filters_and_skip_current() {
    for &(name, members) in COLLECTIONS {
      let mut state = Library {
        mode: "daylight".into(),
        midnight_rotation: true,
        landscape_collection: name.into(),
        ..Default::default()
      };
      assert!(members.iter().all(|id| SCENES.contains(id)));
      assert!(validate_pool(&state).is_ok());
      if members.len() > 2 {
        state
          .landscape_choices
          .insert(members[0].into(), "exclude".into());
      }
      for day in 1..=8 {
        state.landscape_shuffle = day > 4;
        let last = state.rules.get("daylight").cloned().unwrap_or_default();
        advance(&mut state, format!("2026-01-{day:02}"), "");
        let next = state.rules.get("daylight").map_or("", String::as_str);
        assert!(members.contains(&next));
        assert!(!state.landscape_choices.contains_key(next));
        assert_ne!(last, next);
      }
    }
  }

  #[test]
  fn weather_weights_keep_other_choices_and_never_restore_filtered_scenes() {
    for (icon, id) in [
      ("moon", "scene:anse"),
      ("sun", "scene:tuscany"),
      ("cloud-fog", "scene:milford"),
      ("cloud-snow", ""),
      ("cloud-rain", "scene:iguazu"),
      ("cloud-drizzle", "scene:arashiyama"),
      ("cloud-lightning", "scene:geiranger"),
      ("cloud-moon", "scene:lofoten"),
    ] {
      assert!(SCENES.contains(&id));
      let mut choices = vec![id, "scene:algonquin"];
      weight_weather(&mut choices, icon);
      assert_eq!(choices, [id, "scene:algonquin", id, id]);
    }
    for icon in ["", "unknown", "cloud-snow"] {
      let mut choices = vec!["scene:anse", "scene:milford"];
      weight_weather(&mut choices, icon);
      assert_eq!(choices, ["scene:anse", "scene:milford"]);
    }
  }

  #[test]
  fn landscape_filters_and_shuffle_skip_the_current_scene() {
    let mut state = Library {
      mode: "daylight".into(),
      midnight_rotation: true,
      ..Default::default()
    };
    state
      .landscape_choices
      .insert(SCENES[1].into(), "exclude".into());
    state.landscape_weather = true;
    advance(&mut state, "2026-01-01".into(), "cloud-rain");
    assert_eq!(state.rules["daylight"], SCENES[2]);
    state.landscape_favorites_only = true;
    state.landscape_choices.insert("".into(), "favorite".into());
    assert!(validate_pool(&state).is_err());
    state
      .landscape_choices
      .insert(SCENES[3].into(), "favorite".into());
    validate_pool(&state).unwrap();
    state.landscape_shuffle = true;
    for day in 2..25 {
      let before = state.rules.get("daylight").cloned();
      advance(&mut state, format!("2026-01-{day:02}"), "cloud-snow");
      let after = state.rules.get("daylight").cloned();
      assert_ne!(before, after);
      assert!(after.is_none() || after.as_deref() == Some(SCENES[3]));
    }
  }

  #[test]
  fn midnight_rotation_is_once_per_local_date() {
    let mut state = Library {
      mode: "daylight".into(),
      daylight_date: "2026-12-31".into(),
      ..Default::default()
    };
    advance(&mut state, "2027-01-01".into(), "");
    assert!(state.rules.is_empty());
    state.midnight_rotation = true;
    advance(&mut state, "2026-12-31".into(), "");
    assert!(state.rules.is_empty());
    for (i, expected) in SCENES.iter().cycle().skip(1).take(SCENES.len()).enumerate() {
      let day = format!("2027-01-{:02}", i + 3);
      advance(&mut state, day.clone(), "");
      let mut restored: Library = serde_json::from_value(json!(state)).unwrap();
      advance(&mut restored, day, "");
      assert_eq!(
        restored.rules.get("daylight").map_or("", String::as_str),
        *expected
      );
    }
  }
  #[test]
  fn scenes_leave_sky_open() {
    for id in [
      "scene:anse",
      "scene:sossusvlei",
      "scene:iguazu",
      "scene:zhangjiajie",
      "scene:arashiyama",
    ] {
      let p = landscape(
        art(id).unwrap(),
        640,
        360,
        &View::new(640, 360, Terrain::new(id)),
      )
      .unwrap();
      assert_eq!(p[320 * 4 + 3], 0);
      assert_eq!(p[(359 * 640 + 320) * 4 + 3], 255);
    }
  }
  #[test]
  fn ripples_start_at_the_shore_and_stay_below_it() {
    for id in SCENES {
      let shore = Terrain::new(id).shore();
      assert_eq!(water_row(shore, shore), (0., 0., 0.));
      let mut previous = 0.;
      for i in 1..=100 {
        let y = shore + (1. - shore) * i as f64 / 100.;
        let (_, phase, ripple) = water_row(y, shore);
        assert!(phase >= previous && ripple.abs() <= (y - shore) * 0.17);
        previous = phase;
      }
    }
  }

  #[test]
  fn reflections_fade_at_horizon_and_away_from_light() {
    let brightness = |dx, alt| {
      (800..900)
        .map(|y| glint([0.; 3], [1.; 3], dx, y as f64 / 1000., alt, 1.)[0])
        .sum::<f64>()
    };
    assert_eq!(brightness(0., 0.), 0.);
    assert!(brightness(0., 1.) > brightness(0.6, 1.));
  }

  #[test]
  fn april_2024_lunar_phases_and_local_horizon() {
    let at = |date: &str, lon| {
      moon(
        DateTime::parse_from_rfc3339(date)
          .unwrap()
          .timestamp_millis(),
        0.,
        lon,
      )
    };
    assert!(at("2024-04-08T18:21:00Z", 0.).fraction < 0.001);
    assert!((at("2024-04-15T19:13:00Z", 0.).fraction - 0.5).abs() < 0.02);
    let full = at("2024-04-23T23:49:00Z", 0.);
    assert!(full.fraction > 0.997 && full.visible == 1.);
    assert_eq!(at("2024-04-23T23:49:00Z", 180.).visible, 0.);
    assert!(at("2024-04-23T19:00:00Z", 0.).x < full.x);
  }

  #[test]
  fn fog_pools_and_snow_settles_only_on_land() {
    let render = |icon, land, bank| {
      Weather::from_icon(icon).row::<false>(0.95, [160.; 3], [245.; 3])([40.; 3], 0.5, land, bank)[0]
    };
    assert!(render("cloud-fog", false, 1.) > render("cloud-fog", false, 0.));
    assert!(render("cloud-snow", true, 0.) > render("cloud-snow", false, 0.));
  }

  #[test]
  fn ice_pillars_require_fresh_cold_humid_low_sun() {
    let mut r: Request = serde_json::from_value(json!({
      "time":10000000,"scheduled":true,"preview":false,"source":"",
      "weather":"sun","observation":[10000,"Oslo"],"temperatureC":-12,"humidity":95
    }))
    .unwrap();
    assert_eq!(sun_pillar(&r, 5., 1.), 0.36);
    for alt in [-1., 0., 15., 40.] {
      assert_eq!(sun_pillar(&r, alt, 1.), 0.);
    }
    assert_eq!(sun_pillar(&r, 5., 0.), 0.);
    r.humidity = Some(55.);
    assert_eq!(sun_pillar(&r, 5., 1.), 0.);
    r.humidity = Some(95.);
    r.temperature = Some(2.);
    assert_eq!(sun_pillar(&r, 5., 1.), 0.);
    r.temperature = Some(-12.);
    r.time += 1200000;
    assert_eq!(sun_pillar(&r, 5., 1.), 0.);
  }

  #[test]
  fn rain_dries_only_on_scheduled_local_frames() {
    let dir = tempfile::tempdir().unwrap();
    let mut r: Request = serde_json::from_value(json!({
      "time":10000000, "preview":true, "scheduled":true, "source":"",
      "weather":"cloud-rain", "observation":[10000,"Oslo"]
    }))
    .unwrap();
    let sample = |r: &Request| rain_history(r, dir.path()).0;
    assert_eq!(sample(&r), 0.);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    r.preview = false;
    assert_eq!(sample(&r), 0.);
    r.weather = "sun".into();
    r.time += 1200000;
    assert_eq!(rain_history(&r, dir.path()).1, 0.);
    r.observation = Some((11200, "Oslo".into()));
    assert!(rain_history(&r, dir.path()).1 > 0.);
    r.time += 1500000;
    r.observation = Some((12700, "Oslo".into()));
    assert_eq!(rain_history(&r, dir.path()).1, 0.);
    assert_eq!(sample(&r), 0.36);
    r.observation = Some((12700, "Bergen".into()));
    assert_eq!(sample(&r), 0.);
    r.observation = None;
    assert_eq!(sample(&r), 0.);
    r.time += 2700000;
    r.observation = Some((15400, "Oslo".into()));
    assert_eq!(sample(&r), 0.);
  }

  #[test]
  fn weather_fallback_preserves_the_original_and_conditions_are_distinct() {
    let sample = |icon| {
      Weather::from_icon(icon).row::<false>(0.95, [150.; 3], [250.; 3])([60., 80., 100.], 0.5, true, 0.5)
    };
    assert_eq!(sample(""), [60., 80., 100.]);
    assert_eq!(sample("unknown"), sample(""));
    assert!(Weather::from_icon("moon").clear);
    assert!(Weather::from_icon("cloud-moon").cover < Weather::from_icon("cloud").cover);
    assert!(Weather::from_icon("cloud-drizzle").rain < Weather::from_icon("cloud-rain").rain);
    assert!(sample("cloud-snow")[0] > sample("cloud-rain")[0]);
    assert!(sample("cloud-fog")[0] > sample("cloud")[0]);
  }

  #[test]
  fn ambient_offsets_are_bounded_and_still_between_updates() {
    assert_eq!(Ambient::at(123456789, false), Ambient::default());
    let minute = 60_000;
    let start = Ambient::at(0, true);
    assert_eq!(Ambient::at(5 * minute - 1, true), start);
    let five = Ambient::at(5 * minute, true);
    assert_ne!(five.aurora_ms, start.aurora_ms);
    assert_eq!(five.clouds, start.clouds);
    assert_eq!(five.water, start.water);
    let ten = Ambient::at(10 * minute, true);
    assert_ne!(ten.clouds, start.clouds);
    assert_ne!(ten.water, start.water);
    assert_eq!(ten.mist, start.mist);
    assert_ne!(Ambient::at(15 * minute, true).mist, start.mist);
    for slot in -144..144 {
      let a = Ambient::at(slot * 10 * minute, true);
      let b = Ambient::at((slot + 1) * 10 * minute, true);
      assert!((b.clouds - a.clouds).abs() < 0.0032);
      assert!((b.water - a.water).abs() < 0.0006);
    }
  }

  #[test]
  fn desktop_and_accelerated_lock_use_the_same_location() {
    let desktop = request_at_location(
      r#"{"source":"scene:fuji","time":1798675200000,"preview":false}"#,
    )
    .unwrap();
    let lock = super::super::lock_frame::showcase_request(desktop.time, &desktop.source, "");
    assert_eq!(lock["latitude"], desktop.latitude);
    assert_eq!(lock["longitude"], desktop.longitude);
  }

  #[test]
  fn timezone_coordinates() {
    let fortaleza = "BR\t-0343-03830\tAmerica/Fortaleza\tBrazil";
    let (lat, lon) = zone_location(fortaleza, "America/Fortaleza").unwrap();
    assert!((lat + 3.71667).abs() < 0.00001);
    assert_eq!(lon, -38.5);
    let table = "DK\t+5540+01235\tEurope/Copenhagen\nBR\t-2332-04637\tAmerica/Sao_Paulo\tBrazil\nUS\t+404251-0740023\tAmerica/New_York";
    let (lat, lon) = zone_location(table, "America/Sao_Paulo").unwrap();
    assert!((lat + 23.53333).abs() < 0.00001);
    assert!((lon + 46.61667).abs() < 0.00001);
    let (lat, lon) = zone_location(table, "America/New_York").unwrap();
    assert!((lat - 40.71417).abs() < 0.00001);
    assert!((lon + 74.00639).abs() < 0.00001);
    assert_eq!(zone_location(table, "UTC"), None);
  }

  #[test]
  fn adaptive_schedule() {
    let mut r = Request {
      effects: None,
      enhanced_lighting: None,
      time: 1718971200000,
      latitude: 0.,
      longitude: 0.,
      source: String::new(),
      preview: false,
      scheduled: true,
      weather: String::new(),
      observation: None,
      temperature: None,
      humidity: None,
      pack: None,
      mist: 0.,
      cloud_cover: None,
      damp: 0.,
      droplets: 0.,
      season_date: String::new(),
      ambient: false,
      show_place: None,
      displays: vec![],
    };
    for (hour, minutes) in [(0, 15), (6, 1), (7, 3), (12, 10), (18, 1)] {
      r.time = 1718971200000 + (hour - 12) * 3_600_000;
      let alt = solar(&r, r.time).unwrap().0;
      assert_eq!(next_frame(&r, alt).unwrap(), r.time + minutes * 60_000);
    }
    r.time = 1718971200000 - 410 * 60_000;
    let alt = solar(&r, r.time).unwrap().0;
    assert!(alt < -10.);
    let next = next_frame(&r, alt).unwrap();
    assert!(next < r.time + 15 * 60_000);
    assert!(solar(&r, next).unwrap().0 >= -10.);
    r.ambient = true;
    r.time = 1718928000000;
    let night = solar(&r, r.time).unwrap().0;
    assert_eq!(next_frame(&r, night).unwrap(), r.time + 600_000);
    r.source = "scene:lofoten".into();
    assert_eq!(next_frame(&r, night).unwrap(), r.time + 300_000);
    r.source = "file:///photo.png".into();
    assert_eq!(next_frame(&r, night).unwrap(), r.time + 900_000);
  }

  #[test]
  fn june_solstice() {
    let mut r = Request {
      effects: None,
      enhanced_lighting: None,
      time: 1718971200000,
      latitude: 0.,
      longitude: 0.,
      source: String::new(),
      preview: true,
      scheduled: false,
      weather: String::new(),
      observation: None,
      temperature: None,
      humidity: None,
      pack: None,
      mist: 0.,
      cloud_cover: None,
      damp: 0.,
      droplets: 0.,
      season_date: String::new(),
      ambient: false,
      show_place: None,
      displays: vec![],
    };
    assert!((solar(&r, r.time).unwrap().0 - 66.55).abs() < 1.);
    r.longitude = 180.;
    assert!(solar(&r, r.time).unwrap().0 < -65.);
    r.latitude = 90.;
    assert!(solar(&r, r.time).unwrap().0 > 23.);
    r.latitude = 91.;
    assert!(solar(&r, r.time).is_err());
  }
}
