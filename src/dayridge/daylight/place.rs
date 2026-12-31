use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Position {
  Off,
  TopLeft,
  TopRight,
  BottomLeft,
  BottomRight,
}

impl Terrain {
  fn place(self) -> &'static [u8] {
    macro_rules! label {
      ($name:literal) => {
        include_bytes!(concat!("../../../assets/places/", $name, ".png"))
      };
    }
    match self {
      Self::Alpine => label!("Alpine Lake"),
      Self::Seychelles => label!("Anse Source d’Argent, Seychelles"),
      Self::Dunes => label!("Sossusvlei, Namibia"),
      Self::Iguazu => label!("Iguazú Falls, Argentina and Brazil"),
      Self::Pillars => label!("Zhangjiajie, China"),
      Self::Lofoten => label!("Lofoten, Norway"),
      Self::Fuji => label!("Mount Fuji, Japan"),
      Self::Iceland => label!("Reynisfjara, Iceland"),
      Self::Lagoon => label!("Bora Bora, French Polynesia"),
      Self::Dolomites => label!("Dolomites, Italy"),
      Self::Milford => label!("Milford Sound, New Zealand"),
      Self::Highlands => label!("Scottish Highlands"),
      Self::Tuscany => label!("Tuscany, Italy"),
      Self::Patagonia => label!("Fitz Roy, Patagonia"),
      Self::Algonquin => label!("Algonquin, Canada"),
      Self::Fjord => label!("Geirangerfjord, Norway"),
      Self::Glacier => label!("Jökulsárlón, Iceland"),
      Self::Bamboo => label!("Arashiyama, Japan"),
      Self::Canyon => label!("Grand Canyon, USA"),
      Self::Kirkjufell => label!("Kirkjufell, Iceland"),
      Self::MountBromo => label!("Mount Bromo, Indonesia"),
      Self::LakeTekapo => label!("Lake Tekapo, New Zealand"),
      Self::Provence => label!("Valensole, France"),
      Self::WhiteSands => label!("White Sands, USA"),
      Self::Kilauea => label!("Kīlauea, Hawaii"),
      Self::MonumentValley => label!("Monument Valley, USA"),
      Self::Serengeti => label!("Serengeti, Tanzania"),
      Self::Cappadocia => label!("Göreme, Turkey"),
      Self::SalarDeUyuni => label!("Salar de Uyuni, Bolivia"),
      Self::MontSaintMichel => label!("Mont-Saint-Michel, France"),
      Self::Bagan => label!("Bagan, Myanmar"),
      Self::Santorini => label!("Oia, Santorini, Greece"),
      Self::HaLongBay => label!("Hạ Long Bay, Vietnam"),
      Self::MoraineLake => label!("Moraine Lake, Canada"),
      Self::Meteora => label!("Meteora, Greece"),
      Self::Kyoto => label!("Higashiyama, Kyoto, Japan"),
      Self::Neuschwanstein => label!("Neuschwanstein, Germany"),
      Self::Banaue => label!("Banaue, Philippines"),
      Self::Gasadalur => label!("Gásadalur, Faroe Islands"),
      Self::Kinderdijk => label!("Kinderdijk, Netherlands"),
      Self::Venice => label!("San Giorgio Maggiore, Venice, Italy"),
      Self::Giza => label!("Giza, Egypt"),
      Self::Glenfinnan => label!("Glenfinnan Viaduct, Scotland"),
      Self::HongKong => label!("Victoria Harbour, Hong Kong"),
      Self::Chongqing => label!("Hongyadong, Chongqing, China"),
      Self::AngkorWat => label!("Angkor Wat, Cambodia"),
      Self::GreatWall => label!("Jinshanling, China"),
      Self::Petra => label!("Al-Khazneh, Petra, Jordan"),
      Self::GoldenGate => label!("Golden Gate Bridge, San Francisco, USA"),
      Self::ShirakawaGo => label!("Shirakawa-go, Japan"),
      Self::RioDeJaneiro => label!("Sugarloaf Mountain, Rio de Janeiro, Brazil"),
      Self::TigersNest => label!("Paro Taktsang, Bhutan"),
    }
  }
}

impl Position {
  pub(super) fn draw(self, terrain: Terrain, data: &mut [u8], w: i32, h: i32) -> io::Result<()> {
    if matches!(self, Self::Off) {
      return Ok(());
    }
    let right = matches!(self, Self::TopRight | Self::BottomRight);
    let bottom = matches!(self, Self::BottomLeft | Self::BottomRight);
    // Load only the selected strip. Starting a font renderer for each frame
    // would cost more memory than the entire set of labels.
    let mut reader = png::Decoder::new(terrain.place()).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels)?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
      return Err(invalid("Invalid place label"));
    }
    let original = Pixbuf::from_mut_slice(
      pixels, gdk_pixbuf::Colorspace::Rgb, true, 8,
      info.width as i32, info.height as i32, info.line_size as i32,
    );
    let margin = w.min(h) / 40;
    let scale = (w.min(h) as f64 / 3240.)
      .max(1. / 6.)
      .min((w - 2 * margin) as f64 / original.width() as f64)
      .min((h - 2 * margin) as f64 / original.height() as f64);
    let width = ((original.width() as f64 * scale).round() as i32).max(1);
    let height = ((original.height() as f64 * scale).round() as i32).max(1);
    let strip = original.scale_simple(width, height, gdk_pixbuf::InterpType::Bilinear)
      .ok_or_else(|| invalid("Cannot resize place label"))?;
    let left = if right { w - margin - width } else { margin };
    let top = if bottom { h - margin - height } else { margin };
    let pixels = strip.read_pixel_bytes();
    for (row, line) in pixels.chunks(strip.rowstride() as usize).enumerate() {
      let start = ((top as usize + row) * w as usize + left as usize) * 3;
      for (src, dst) in line.chunks_exact(4).zip(data[start..].chunks_exact_mut(3)) {
        let alpha = src[3] as u16;
        for i in 0..3 {
          dst[i] = ((src[i] as u16 * alpha + dst[i] as u16 * (255 - alpha) + 127) / 255) as u8;
        }
      }
    }
    Ok(())
  }
}

#[test]
fn all_place_labels_fit_small_and_portrait_frames() {
  for source in SCENES {
    for (w, h) in [(64, 64), (360, 640)] {
      let mut data = vec![0; (w * h * 3) as usize];
      Position::BottomRight.draw(Terrain::new(source), &mut data, w, h).unwrap();
      assert!(data.iter().any(|&v| v > 0), "{source}");
    }
  }
}
