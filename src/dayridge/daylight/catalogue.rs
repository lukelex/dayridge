use super::*;

#[derive(Serialize)]
pub(super) struct Category {
  pub id: &'static str,
  name: &'static str,
}

const MOUNTAINS: &str = "mountains";
const COASTS: &str = "coasts-islands";
const LAKES: &str = "lakes-waterfalls";
const FORESTS: &str = "forests-countryside";
const DESERTS: &str = "deserts-canyons";

pub(super) const CATEGORIES: &[Category] = &[
  Category { id: MOUNTAINS, name: "Mountains" },
  Category { id: COASTS, name: "Coasts & islands" },
  Category { id: LAKES, name: "Lakes & waterfalls" },
  Category { id: FORESTS, name: "Forests & countryside" },
  Category { id: DESERTS, name: "Deserts & canyons" },
];

#[derive(Serialize)]
pub(super) struct Scene {
  pub id: &'static str,
  name: &'static str,
  location: &'static str,
  pub categories: &'static [&'static str],
  pub featured: bool,
  #[serde(skip)]
  pub terrain: Terrain,
}

// Keep the existing pre-rendered label filenames even when the catalogue
// gives a more specific location. Neither lookup reads the image data.
macro_rules! label {
  ($name:literal, $location:literal, $file:literal) => { $file };
  ($name:literal, $location:literal) => { concat!($name, ", ", $location) };
}

macro_rules! places {
  ($($variant:ident => $name:literal, $location:literal, [$($category:ident),+],
     $featured:literal $(, $file:literal)?;)+) => {
    impl Terrain {
      pub(super) fn scene(self) -> Scene {
        match self {
          $(Self::$variant => Scene {
            id: scene_id(self.landscape().id),
            name: $name,
            location: $location,
            categories: &[$($category),+],
            featured: $featured,
            terrain: self,
          },)+
        }
      }

      pub(super) fn place(self) -> &'static [u8] {
        match self {
          $(Self::$variant => include_bytes!(concat!(
            "../../../assets/places/", label!($name, $location $(, $file)?), ".png"
          )),)+
        }
      }
    }
  }
}

// Name, location, primary category followed by secondary ones, featured,
// and optionally the original label. The registry determines output order.
places! {
  Alpine => "Alpine Lake", "", [LAKES, MOUNTAINS, FORESTS], false, "Alpine Lake";
  Seychelles => "Anse Source d’Argent", "Seychelles", [COASTS], true;
  Dunes => "Sossusvlei", "Namibia", [DESERTS], true;
  Iguazu => "Iguazú Falls", "Argentina and Brazil", [LAKES, FORESTS], true;
  Pillars => "Zhangjiajie", "China", [MOUNTAINS, FORESTS], true;
  Lofoten => "Lofoten", "Norway", [COASTS, MOUNTAINS], true;
  Fuji => "Mount Fuji", "Japan", [MOUNTAINS, LAKES], true;
  Iceland => "Reynisfjara", "Iceland", [COASTS], false;
  Lagoon => "Bora Bora", "French Polynesia", [COASTS, MOUNTAINS], true;
  Dolomites => "Dolomites", "Italy", [MOUNTAINS, FORESTS], false;
  Milford => "Milford Sound", "New Zealand", [MOUNTAINS, COASTS, LAKES], false;
  Highlands => "Scottish Highlands", "Scotland", [FORESTS, LAKES, MOUNTAINS], false, "Scottish Highlands";
  Tuscany => "Tuscany", "Italy", [FORESTS], true;
  Patagonia => "Fitz Roy", "Patagonia", [MOUNTAINS, LAKES], false;
  Algonquin => "Algonquin", "Canada", [FORESTS, LAKES], false;
  Fjord => "Geirangerfjord", "Norway", [COASTS, LAKES, MOUNTAINS], false;
  Glacier => "Jökulsárlón", "Iceland", [LAKES, MOUNTAINS], true;
  Bamboo => "Arashiyama", "Japan", [FORESTS], true;
  Canyon => "Grand Canyon", "USA", [DESERTS], true;
  Kirkjufell => "Kirkjufell", "Iceland", [MOUNTAINS, COASTS, LAKES], false;
  MountBromo => "Mount Bromo", "Indonesia", [MOUNTAINS], false;
  LakeTekapo => "Lake Tekapo", "New Zealand", [LAKES, MOUNTAINS, FORESTS], false;
  Provence => "Valensole", "Provence, France", [FORESTS], true, "Valensole, France";
  WhiteSands => "White Sands", "USA", [DESERTS], false;
  Kilauea => "Kīlauea", "Hawaiʻi, USA", [MOUNTAINS], false, "Kīlauea, Hawaii";
  MonumentValley => "Monument Valley", "USA", [DESERTS], false;
  Serengeti => "Serengeti", "Tanzania", [FORESTS], false;
  Cappadocia => "Göreme", "Cappadocia, Turkey", [DESERTS], false, "Göreme, Turkey";
  SalarDeUyuni => "Salar de Uyuni", "Bolivia", [DESERTS], true;
  MontSaintMichel => "Mont-Saint-Michel", "France", [COASTS], false;
  Bagan => "Bagan", "Myanmar", [FORESTS], false;
  Santorini => "Oia", "Santorini, Greece", [COASTS], false;
  HaLongBay => "Hạ Long Bay", "Vietnam", [COASTS, MOUNTAINS], false;
  MoraineLake => "Moraine Lake", "Canada", [LAKES, MOUNTAINS, FORESTS], false;
  Meteora => "Meteora", "Greece", [MOUNTAINS, FORESTS], false;
  Kyoto => "Higashiyama", "Kyoto, Japan", [FORESTS], false;
  Neuschwanstein => "Neuschwanstein", "Germany", [MOUNTAINS, FORESTS], true;
  Banaue => "Banaue", "Philippines", [FORESTS, MOUNTAINS], false;
  Gasadalur => "Gásadalur", "Faroe Islands", [COASTS, LAKES, MOUNTAINS], false;
  Kinderdijk => "Kinderdijk", "Netherlands", [FORESTS], false;
  Venice => "San Giorgio Maggiore", "Venice, Italy", [COASTS], false;
  Giza => "Giza", "Egypt", [DESERTS], false;
  Glenfinnan => "Glenfinnan Viaduct", "Scotland", [FORESTS, MOUNTAINS], false;
  HongKong => "Victoria Harbour", "Hong Kong", [COASTS], false;
  Chongqing => "Hongyadong", "Chongqing, China", [LAKES], false;
  AngkorWat => "Angkor Wat", "Cambodia", [LAKES], true;
  GreatWall => "Great Wall", "Jinshanling, China", [MOUNTAINS, FORESTS], false, "Jinshanling, China";
  Petra => "Al-Khazneh", "Petra, Jordan", [DESERTS], false;
  GoldenGate => "Golden Gate Bridge", "San Francisco, USA", [COASTS], false;
  ShirakawaGo => "Shirakawa-gō", "Japan", [FORESTS, MOUNTAINS], false, "Shirakawa-go, Japan";
  RioDeJaneiro => "Sugarloaf Mountain", "Rio de Janeiro, Brazil", [COASTS, MOUNTAINS], false;
  TigersNest => "Paro Taktsang", "Bhutan", [MOUNTAINS, FORESTS], false;
}

pub(super) fn entries() -> impl Iterator<Item = Scene> {
  TERRAINS.iter().copied().map(Terrain::scene)
}

/// Built-in scenes in the same stable order as `scenes()`.
pub fn catalogue() -> Value {
  json!({"version": 1, "categories": CATEGORIES, "scenes": entries().collect::<Vec<_>>()})
}
