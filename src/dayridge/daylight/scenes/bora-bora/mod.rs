use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:bora-bora",
  base: [9., 94., 77.],
  shore: 0.61,
  snowline: 0.,
  ridges,
  render: super::Render {
    landmark: Some(((877., 610., 91., 549.), super::shore::Shore::bungalows)),
    south: true,
    climate: super::season::Climate::Tropical,
    layers: [
      (Crag, [25., 59., 74.], [135., 158., 95.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
      (Forest, [9., 64., 64.], [99., 158., 85.]),
    ],
    folds: (0.42, 0.72),
    haze_by_layer: [0.13, 0.14, 0.09, 0.04, 0.01],
    moon_trail: (0.60, 1.12),
    pigment: [47., 204., 180.],
    water: super::Water::Reef(0.71),
    ..super::Render::DEFAULT
  },
  artwork: None,
};

pub(super) fn bloom(y: f64, altitude: f64, lunar: f64) -> f64 {
  super::smooth((-altitude - 6.) / 10.) * (1. - lunar) * super::smooth((y - 0.67) * 12.)
}

pub(super) fn plankton(lake: super::Color, x: f64, y: f64, wave: f64, bloom: f64) -> super::Color {
  // Broken ribbons follow two shallow reef arcs. Only the disturbed
  // water at a wave crest lights up; the troughs stay dark.
  let outer = y - 0.79 - 0.32 * (x - 0.27).powi(2);
  let inner = y - 0.885 - 0.46 * (x - 0.88).powi(2);
  let distance = outer.abs().min(inner.abs());
  if distance >= 0.055 {
    return lake;
  }
  let bank = super::smooth(1. - distance * 18.2);
  let crest = super::smooth((wave + 0.22 * bank - 0.72) * 4.);
  let light = bloom * bank * (0.07 + crest * (0.25 + 0.68 * crest));
  [lake[0], lake[1] + 150. * light, lake[2] + 195. * light]
}

#[test]
fn dark_reef_crests_light_up() {
  let lake = [4., 20., 32.];
  let glow = bloom(0.79, -18., 0.);
  assert_eq!(bloom(0.79, 0., 0.), 0.);
  assert_eq!(bloom(0.79, -18., 1.), 0.);
  assert_eq!(bloom(0.61, -18., 0.), 0.);
  assert_eq!(plankton(lake, 0.27, 0.68, 1., glow), lake);
  assert!(plankton(lake, 0.27, 0.79, 0.9, glow)[2]
    > plankton(lake, 0.27, 0.79, 0.2, glow)[2] + 100.);
}

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Coast);
  }
  let edge = (2. * x - 1.).abs();
  std::array::from_fn(|k| {
    let detail = super::terrain::detail(x, k, edge);
    let d = k as f64;
    match k {
      0 => {
        super::terrain::profile(
          x,
          &[
            (0., 0.66),
            (0.22, 0.52),
            (0.38, 0.32),
            (0.41, 0.19),
            (0.46, 0.21),
            (0.51, 0.37),
            (0.58, 0.30),
            (0.64, 0.46),
            (0.8, 0.63),
            (1., 0.66),
          ],
        ) + detail * 0.48
      }
      _ => {
        0.65 + d * 0.041
          - (0.345 - d * 0.032) * super::smooth(1. - (x - 0.43 - d * 0.033).abs() / 0.49)
          + detail * (0.78 - d * 0.14)
      }
    }
  })
}
