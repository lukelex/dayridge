use super::relief::{Material::*, ROCK};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:jokulsarlon",
  base: [30., 72., 99.],
  shore: 0.64,
  snowline: 0.39,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Glacial,
    layers: [
      ROCK,
      ROCK,
      (Scree, [44., 67., 84.], [118., 141., 143.]),
      (Ice, [13., 90., 137.], [221., 253., 255.]),
      (Ice, [13., 90., 137.], [221., 253., 255.]),
    ],
    aurora: true,
    moon_trail: (0.36, 0.68),
    pigment: [54., 165., 190.],
    water: super::Water::Ice,
    ..super::Render::DEFAULT
  },
  artwork: None,
};

pub(super) fn transmit(
  color: super::Color,
  (sun, strength): (f64, f64),
  x: f64,
  depth: f64,
  lip: f64,
  seam: f64,
) -> super::Color {
  // Thin ice below the opaque snow cap transmits the most blue light.
  if strength <= 0. || depth >= 0.12 || (x - sun).abs() >= 0.24 {
    return color;
  }
  let beam = strength * super::smooth(1. - (x - sun).abs() / 0.24);
  let glow = beam * (1. - lip) * super::smooth(1. - depth * 8.5) * (0.35 + 0.65 * seam);
  [color[0] * (1. - 0.46 * glow), color[1] + 84. * glow, color[2] + 98. * glow]
}

#[test]
fn transmission_stays_below_the_sunlit_cap() {
  let ice = [80., 137., 165.];
  let sample = |strength, x, depth, lip| transmit(ice, (0.7, strength), x, depth, lip, 0.8);
  let lit = sample(1., 0.7, 0.04, 0.);
  assert!(lit[2] > lit[1] && lit[1] > ice[1] && lit[0] < ice[0]);
  assert_eq!(sample(0., 0.7, 0.04, 0.), ice);
  assert_eq!(sample(1., 0.3, 0.04, 0.), ice);
  assert_eq!(sample(1., 0.7, 0.13, 0.), ice);
  assert_eq!(sample(1., 0.7, 0.01, 1.), ice);
}

fn ridges(x: f64) -> [f64; 5] {
  std::array::from_fn(|k| {
    let d = k as f64;
    let u = x + 12.;
    let grain = super::texture(u * 53., d) - 0.5;
    let hill = (x * (7. + d) + d * 2.4).sin();
    match k {
      0..=2 => {
        0.28 + 0.145 * d + 0.065 * hill + 0.044 * grain + 0.12 * (super::texture(u * 14., d) - 0.5)
      }
      _ => {
        // Broken tabular ice beyond a wind-sculpted foreground shelf.
        let block = u * if k == 3 { 9. } else { 3.1 } + 0.18 * super::texture(u * 5., d);
        let height = super::noise(block as u32 + 43 * k as u32);
        let face = block.fract();
        let shelf = super::smooth(face * 11.) * super::smooth((0.78 - face) * 4.);
        let crest = if k == 3 {
          0.064 + 0.045 * height
        } else {
          0.056 + height * (0.145 - 0.11 * face) + 0.053 * super::smooth((face - 0.36) * 21.)
        };
        0.688 - crest * shelf + 0.039 * grain + 0.016 * (super::texture(u * 219., d) - 0.5)
      }
    }
  })
}
