use super::relief::{ROCK, WOODS};
use super::{smooth, texture};

// Two banks descend from opposite saddles into the ravine. Sample their
// irregular upper edges once per column, in the SVG's landscape coordinates.
pub(super) fn banks(x: f64, drift: f64) -> [f64; 2] {
  let u = x + 12. + drift;
  let billows = 0.054 * (texture(u * 21., 3.) - 0.5)
    + 0.018 * (texture(u * 69., 7.) - 0.5);
  [
    0.49 + 0.20 * smooth((x - 0.33) / 0.12) + billows,
    0.54 + 0.19 * smooth((0.68 - x) / 0.17) - billows * 0.8,
  ]
}

pub(super) fn cascade([left, right]: [f64; 2], x: f64, y: f64, red: u8, blue: u8) -> f64 {
  // Keep the warm sandstone and dark foreground pines in front of the fog.
  if blue < 72 || red > blue {
    return 0.;
  }
  let bank = |dy: f64| smooth(1. - dy.abs() / 0.095);
  let west = bank(y - left) * smooth((0.54 - x) * 9.);
  let east = bank(y - right) * smooth((x - 0.38) * 9.);
  west.max(east) * smooth((blue as f64 - 72.) / 26.)
}

#[test]
fn mist_descends_into_the_gap_and_spares_the_foreground() {
  assert!(banks(0.46, 0.)[0] > banks(0.31, 0.)[0] + 0.1);
  assert!(banks(0.49, 0.)[1] > banks(0.69, 0.)[1] + 0.1);
  let edges = banks(0.42, 0.);
  assert!(cascade(edges, 0.42, edges[0], 70, 110) > 0.8);
  assert_eq!(cascade(edges, 0.42, edges[0], 16, 50), 0.);
  assert_eq!(cascade(edges, 0.42, edges[0], 180, 120), 0.);
}

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:zhangjiajie",
  base: [12., 68., 76.],
  shore: 1.,
  snowline: 0.,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Subtropical,
    layers: [ROCK, ROCK, WOODS, WOODS, WOODS],
    artwork: super::Artwork::Pillars,
    ..super::Render::DEFAULT
  },
  artwork: Some(include_bytes!("../../../../../assets/svg/zhangjiajie.svg")),
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  std::array::from_fn(|k| {
    let h = super::ridge(x, k as u32);
    h + 0.04
  })
}
