//! Painted land in the same 1600 × 900 coordinates as the sky. Near
//! plants and boats are painted after the lake has sampled the shore.
use super::{cel::Light, ink::Canvas, mix, noise, Terrain};

pub(super) struct Brush<'a> {
  canvas: &'a mut Canvas,
  light: &'a Light,
}

impl<'a> Brush<'a> {
  pub(super) fn new(canvas: &'a mut Canvas, light: &'a Light) -> Self {
    Self { canvas, light }
  }

  fn fill(&mut self, rgb: u32, side: f64, d: &str) {
    let face = self.light.face(rgb, side);
    let shade = if self.light.occlusion && side > 0. {
      1. - 0.15 * side * (1. - self.light.cover)
    } else {
      1.
    };
    self.canvas.path(face.map(|c| c * shade), d);
  }

  fn wash(&mut self, top: u32, base: u32, side: f64, d: &str) {
    self
      .canvas
      .ramp(self.light.face(top, side), self.light.face(base, side), d);
  }

  fn snow(&mut self, d: &str) {
    self.canvas.path(self.light.ice(-0.65), d);
  }

  fn at(&mut self, x: f64, y: f64, w: f64, h: f64) {
    self.canvas.at(x, y, w, h);
  }

  fn reset(&mut self) {
    self.canvas.reset();
  }

  fn grove(&mut self, x: f64, y: f64, dx: f64, dy: f64, size: f64, n: u32) {
    let end = (n - 1) as f64;
    let (u, v) = (x + dx * end, y + dy * end);
    let r = size * 26.;
    self.fill(
      0x164038,
      0.5,
      &format!(
        "M{x} {y}L{u} {v}l{} {}Q{} {} {} {}Z",
        r,
        r,
        (x + u) * 0.5,
        (y + v) * 0.5 + 2. * r,
        x - r,
        y + r * 0.5
      ),
    );
    for i in 0..n {
      let t = i as f64;
      let u = x + t * dx;
      let v = y + t * dy + size * 27. * (noise(i + 97) - 0.55);
      let seed = (u.abs() * 11. + v.abs()) as u32;
      let s = size * (0.65 + noise(seed) * 0.74);
      let side = noise(seed + 1) * 1.6 - 0.96;
      self.at(u, v, s, size * (0.62 + noise(seed + 2)));
      self.canvas.turn(34. * side);
      self.fill(
        0x10413e,
        0.4,
        "M-56 3Q-60 -19 -38 -22Q-30 -42 -9 -34Q12 -58 31 -26Q53 -28 50 -11L63 4 35 8 18 19 -14 9 -32 15Z",
      );
      self.fill(0x458d39,side,"M-56 3Q-60 -19 -38 -22Q-30 -42 -9 -34Q12 -58 31 -26L13 -29 2 -18 -13 -20 -9 -14 -24 -17 -35 -6 -44 -9Z M4 1Q23 -20 30 -13Q42 -28 50 -11L29 -8 23 -2 17 -7Z");
      let rim = mix(
        self.light.face(0xa3d636, side - 0.2),
        self.light.ice(side),
        self.light.settled,
      );
      self.canvas.path(
        rim,
        "M-44 -18Q-30 -42 -9 -34Q0 -46 16 -39L5 -35 8 -31 -5 -32 -17 -25 -24 -28Z",
      );
    }
    self.reset();
  }

  fn firs(&mut self, x: f64, y: f64, dx: f64, dy: f64, h: f64, n: u32) {
    let end = (n - 1) as f64;
    let (u, v) = (x + dx * end, y + dy * end);
    self.fill(
      0x133f40,
      0.45,
      &format!(
        "M{x} {y}l0 {}L{u} {}V{v}Q{} {} {x} {y}Z",
        -h * 0.23,
        v - h * 0.21,
        (x + u) * 0.5,
        (y + v) * 0.5 + h * 0.15
      ),
    );
    for i in 0..n {
      let t = i as f64;
      let seed = (x.abs() + h) as u32 + i;
      let s = h * (0.48 + 0.67 * noise(seed)) / 100.;
      self.at(
        x + t * dx + dx * (noise(seed + 43) - 0.5),
        y + t * dy - h * noise(seed + 11) * 0.14,
        s * (0.65 + noise(seed + 71) * 0.57),
        s,
      );
      self.fill(0x112d3a,0.45,"M-2 0V-14L-26 -9 -15 -24 -22 -23 -12 -39 -18 -37 -7 -56 -12 -54 -4 -75 -7 -72 0 -104 9 -68 5 -69 16 -47 10 -48 21 -31 13 -33 28 -15 17 -16 21 -10 2 -14 2 0Z");
      self.fill(0x248065,-0.75,"M0 -103L-1 -75 2 -65 -3 -69 -8 -56 -13 -55 -4 -75 -7 -72Z M-16 -38L-4 -59 -5 -47 1 -42 -6 -43 -12 -35Z M-23 -14L-7 -38 -10 -27 -2 -23 -14 -22Z");
      if self.light.settled > 0. {
        self.canvas.opacity = self.light.settled;
        self.snow("M-12 -54L0 -101 5 -71 0 -76Z M-20 -26L-4 -52 -8 -37Z M5 -47L18 -33 11 -35Z");
        self.canvas.opacity = 1.;
      }
    }
    self.reset();
  }

  fn flowers(&mut self, x: f64, y: f64, size: f64, n: u32, petal: u32) {
    for i in 0..n {
      let s = size * (0.65 + 0.7 * noise(i + 17));
      self.at(x + size * 34. * i as f64, y, s, s);
      self.canvas.turn(51. * noise(i + 44) - 26.);
      self.fill(
        0x175035,
        0.3,
        "M-14 12Q-41 -21 -42 -46Q-14 -37 -5 -12Q-25 -69 -15 -84L5 -22Q13 -52 42 -58L14 -12 48 -19 21 10Z",
      );
      self.fill(
        0x87c82e,
        -0.7,
        "M-42 -46Q-14 -37 -5 -12L-27 -32 -6 -3Z M-15 -84L5 -22 1 -12Z M5 -22Q13 -52 42 -58L18 -39Z",
      );
      if i % 3 != 1 && self.light.season.winter < 0.5 {
        self.fill(
          petal,
          -0.55,
          "M0 -39Q-21 -41 -10 -49Q-15 -63 -2 -56Q8 -67 10 -53Q26 -47 13 -42Q8 -32 0 -39Z",
        );
        self.canvas.oval(self.light.face(0xffb620, -0.7), 2., -47., 4., 4.);
      }
    }
    self.reset();
  }

  fn stone(&mut self, x: f64, y: f64, w: f64, h: f64) {
    self.at(x, y, w, h);
    self.fill(
      0x26293e,
      0.6,
      "M-91 4L-68 -31 -43 -38 -17 -66 29 -72 69 -52 87 -13 101 4Z",
    );
    self.fill(
      0x845e60,
      -0.45,
      "M-91 4L-68 -31 -43 -38 -17 -66 29 -72 13 -48 22 -41 -8 -31 -24 -9 -57 -19Z",
    );
    self.fill(
      0xe3af76,
      -0.9,
      "M-68 -31L-43 -38 -17 -66 29 -72 69 -52 22 -58 -23 -49 -32 -32Z",
    );
    self.reset();
  }

  fn sail(&mut self, x: f64, y: f64, s: f64) {
    self.at(x, y, s, s);
    self.fill(0x213249, 0.4, "M-65 -15H65L48 0H-39Z M-2 -12V-119H1V-12Z");
    self.fill(0xfff5cb, -0.7, "M-6 -108Q-9 -56 -55 -23L-6 -29Z M6 -98L48 -32 9 -41Z");
    self.fill(
      0xf14920,
      -0.6,
      "M-6 -73L-6 -55 -25 -49 -17 -63Z M4 -103Q46 -79 54 -23L6 -31 6 -44 43 -34Z",
    );
    self.fill(0x87eeed, -0.5, "M-113 1H72L18 4Z M-61 8H25L-22 11Z M-19 16H55L6 18Z");
    self.reset();
  }
}
#[test]
fn illustrated_shores_cover_the_panorama_and_keep_their_profile_after_dark() {
  use super::{season::Season, View, TERRAINS};
  for &terrain in TERRAINS {
    let Some((land, near)) = scene(terrain) else {
      assert!(
        terrain.landscape().artwork.is_some()
          || matches!(terrain, Terrain::Fuji | Terrain::Meteora | Terrain::Lagoon)
      );
      continue;
    };
    let view = View::new(640, 180, terrain);
    let bank = (0..180).find(|&row| view.y(row as f64 / 180.) > terrain.shore()).unwrap_or(180);
    let render = |day| {
      let mut canvas = Canvas::new(&view, 640, 180);
      let light = Light {
        day,
        gold: 0.,
        moon: 0.5,
        side: day * 2. - 1.,
        cover: 0.,
        season: Season::new(terrain, "").unwrap(),
        occlusion: true,
        enhanced_lighting: true,
        silver: 0.,
        settled: 0.,
      };
      canvas.record = true;
      land(&mut Brush::new(&mut canvas, &light));
      canvas.draw(bank);
      let sky_end = ((565. - canvas.top) * canvas.scale).ceil() as usize;
      assert!(canvas.skyline.iter().all(|&y| y <= sky_end), "{}", terrain.landscape().id);
      assert!(canvas.skyline.iter().all(|&y| y < bank), "{}", terrain.landscape().id);
      canvas.record = false;
      near(&mut Brush::new(&mut canvas, &light));
      canvas.draw(canvas.height);
      canvas
    };
    let noon = render(1.);
    let night = render(0.);
    assert_eq!(noon.skyline, night.skyline, "{}", terrain.landscape().id);
    assert_ne!(noon.data, night.data);
  }
}

// Register the reflected and foreground layers together.
pub(super) type Layer = fn(&mut Brush);
macro_rules! paintings {
  ($($variant:ident => $module:ident: $path:literal,)+) => {
    $(#[path = $path] mod $module;)+
    pub(super) fn scene(t: Terrain) -> Option<(Layer, Layer)> {
      match t {
        $(Terrain::$variant => Some(($module::land, $module::near)),)+
        _ => None,
      }
    }
  };
}

paintings! {
  Alpine => alpine_lake: "scenes/alpine-lake/illustration.rs",
  Lofoten => lofoten: "scenes/lofoten/illustration.rs",
  Iceland => reynisfjara: "scenes/reynisfjara/illustration.rs",
  Dolomites => dolomites: "scenes/dolomites/illustration.rs",
  Milford => milford: "scenes/milford/illustration.rs",
  Highlands => highlands: "scenes/highlands/illustration.rs",
  Tuscany => tuscany: "scenes/tuscany/illustration.rs",
  Patagonia => patagonia: "scenes/patagonia/illustration.rs",
  Algonquin => algonquin: "scenes/algonquin/illustration.rs",
  Fjord => geiranger: "scenes/geiranger/illustration.rs",
  Glacier => jokulsarlon: "scenes/jokulsarlon/illustration.rs",
  Canyon => canyon: "scenes/grand-canyon/illustration.rs",
  Kirkjufell => kirkjufell: "scenes/kirkjufell/illustration.rs",
  MountBromo => mount_bromo: "scenes/mount-bromo/illustration.rs",
  LakeTekapo => lake_tekapo: "scenes/lake-tekapo/illustration.rs",
  Provence => provence: "scenes/provence/illustration.rs",
  WhiteSands => white_sands: "scenes/white-sands/illustration.rs",
  Kilauea => kilauea: "scenes/kilauea/illustration.rs",
  MonumentValley => monument_valley: "scenes/monument-valley/illustration.rs",
  Serengeti => serengeti: "scenes/serengeti/illustration.rs",
  Cappadocia => cappadocia: "scenes/cappadocia/illustration.rs",
  SalarDeUyuni => salar_de_uyuni: "scenes/salar-de-uyuni/illustration.rs",
  MontSaintMichel => mont_saint_michel: "scenes/mont-saint-michel/illustration.rs",
  Bagan => bagan: "scenes/bagan/illustration.rs",
  Santorini => santorini: "scenes/santorini/illustration.rs",
  HaLongBay => ha_long_bay: "scenes/ha-long-bay/illustration.rs",
  MoraineLake => moraine_lake: "scenes/moraine-lake/illustration.rs",
  Kyoto => kyoto: "scenes/kyoto/illustration.rs",
  Neuschwanstein => neuschwanstein: "scenes/neuschwanstein/illustration.rs",
  Banaue => banaue: "scenes/banaue/illustration.rs",
  Gasadalur => gasadalur: "scenes/gasadalur/illustration.rs",
  Kinderdijk => kinderdijk: "scenes/kinderdijk/illustration.rs",
  Venice => venice: "scenes/venice/illustration.rs",
  Giza => giza: "scenes/giza/illustration.rs",
  Glenfinnan => glenfinnan: "scenes/glenfinnan/illustration.rs",
  HongKong => hong_kong: "scenes/hong-kong/illustration.rs",
  Chongqing => chongqing: "scenes/chongqing/illustration.rs",
  AngkorWat => angkor_wat: "scenes/angkor-wat/illustration.rs",
  GreatWall => great_wall: "scenes/great-wall/illustration.rs",
  Petra => petra: "scenes/petra/illustration.rs",
  GoldenGate => golden_gate: "scenes/golden-gate/illustration.rs",
  ShirakawaGo => shirakawa_go: "scenes/shirakawa-go/illustration.rs",
  RioDeJaneiro => rio_de_janeiro: "scenes/rio-de-janeiro/illustration.rs",
  TigersNest => tigers_nest: "scenes/tigers-nest/illustration.rs",
}
