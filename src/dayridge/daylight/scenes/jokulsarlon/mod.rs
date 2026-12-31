pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:jokulsarlon",
  base: [30., 72., 99.],
  shore: 0.64,
  snowline: 0.39,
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
