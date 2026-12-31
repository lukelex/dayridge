use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:moraine-lake",
  base: [11., 33., 39.],
  shore: 0.69,
  snowline: 0.32,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Alpine,
    focus: 0.5,
    sky_spans: true,
    // Broad snowfields and distant woods; keep the near pines at native resolution.
    relief_samples: 440.,
    pigment: [14., 151., 163.],
    moon_trail: (0.51, 1.26),
    folds: (0.54, 1.28),
    landmark: Some(((1063.0, 530.0, 212.0, 621.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [41., 53., 84.], [146., 150., 172.]),
      (Crag, [33., 47., 70.], [112., 126., 137.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Forest, [11., 33., 39.], [49., 86., 66.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return super::terrain::extend(x, ridges, super::terrain::Edge::Hills);
  }
  let heights = [
    super::terrain::profile(
      x,
      &[
        (0.0, 0.28),
        (0.12, 0.13),
        (0.17, 0.24),
        (0.23, 0.2),
        (0.28, 0.35),
        (0.35, 0.23),
        (0.38, 0.29),
        (0.41, 0.26),
        (0.46, 0.34),
        (0.53, 0.18),
        (0.56, 0.16),
        (0.61, 0.24),
        (0.66, 0.3),
        (0.71, 0.21),
        (0.79, 0.29),
        (0.86, 0.18),
        (1.0, 0.34),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.31),
        (0.12, 0.21),
        (0.2, 0.36),
        (0.25, 0.31),
        (0.34, 0.46),
        (0.39, 0.38),
        (0.49, 0.44),
        (0.58, 0.29),
        (0.65, 0.35),
        (0.72, 0.26),
        (0.76, 0.32),
        (0.87, 0.25),
        (0.93, 0.31),
        (1.0, 0.22),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.21),
        (0.09, 0.32),
        (0.2, 0.45),
        (0.31, 0.53),
        (0.43, 0.58),
        (0.56, 0.5),
        (0.71, 0.46),
        (0.84, 0.36),
        (1.0, 0.32),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.49),
        (0.15, 0.54),
        (0.34, 0.63),
        (0.49, 0.61),
        (0.63, 0.55),
        (0.78, 0.51),
        (1.0, 0.39),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.57),
        (0.14, 0.64),
        (0.31, 0.68),
        (0.43, 0.67),
        (0.65, 0.63),
        (0.88, 0.57),
        (1.0, 0.51),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.53)
}

// The forested headland below the Rockpile viewpoint.
fn draw(s: &mut Shore) {
  s.poly(
    &[(0., 0.), (95., 12.), (340., 28.), (530., 36.), (530., 0.)],
    PINE,
  );
  for i in 0..128 {
    let t = super::noise(i + 183);
    let h = 9. + t * (53. + super::noise(i) * 111.);
    s.pine(11. + 503. * t, 4. + t * 24., h);
  }
  for (x, w) in [(13., 37.), (98., 19.), (226., 56.), (413., 46.)] {
    s.rect(x, 1., w, 3., WOOD);
  }
}
