use super::shore::*;

// Church of the Good Shepherd on the southern shore.
fn draw(s: &mut Shore) {
  s.poly(&[(0., 0.), (34., 15.), (130., 18.), (192., 0.)], INK);
  s.rect(43., 11., 102., 42., WOOD);
  s.poly(&[(35., 51.), (64., 79.), (125., 79.), (151., 51.)], SLATE);
  s.poly(&[(39., 11.), (39., 51.), (65., 79.), (88., 51.), (88., 11.)], STRAW);
  s.rect(56., 11., 16., 29., INK);
  for x in [96., 113., 130.] {
    s.rect(x, 26., 7., 17., LIGHT);
  }
  s.rect(58., 72., 14., 20., WOOD);
  s.rect(62., 76., 6., 10., INK);
  s.poly(&[(54., 91.), (65., 107.), (76., 91.)], INK);
  s.rect(64., 104., 2., 12., INK);
  s.rect(60., 111., 10., 2., INK);
  s.tint(RED, [171., 119., 210.], 0.);
  s.tint(RUST, [95., 69., 151.], 0.);
  for i in 0..64 {
    let x = 163. + 132. * super::noise(i);
    let h = 6. + 32. * super::noise(i + 103);
    s.rect(x, 0., 1.5, h, PINE);
    s.poly(&[(x - 2., h * 0.42), (x, h), (x + 3., h * 0.46)], if i % 3 == 0 { RED } else { RUST });
  }
}
use super::relief::Material::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:lake-tekapo",
  base: [22., 44., 58.],
  shore: 0.68,
  snowline: 0.39,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Alpine,
    focus: 0.28,
    south: true,
    pigment: [32., 157., 183.],
    moon_trail: (0.54, 1.2),
    landmark: Some(((196.0, 300.0, 124.0, 612.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Grass, [53., 71., 68.], [153., 158., 88.]),
      (Forest, [22., 44., 58.], [85., 99., 65.]),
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
        (0.0, 0.38),
        (0.14, 0.46),
        (0.42, 0.36),
        (0.48, 0.41),
        (0.58, 0.31),
        (0.64, 0.38),
        (0.76, 0.29),
        (0.9, 0.38),
        (1.0, 0.28),
      ],
    ),
    super::terrain::profile(
      x,
      &[(0.0, 0.44), (0.25, 0.52), (0.42, 0.43), (0.54, 0.48), (0.8, 0.34), (1.0, 0.41)],
    ),
    super::terrain::profile(x, &[(0.0, 0.47), (0.45, 0.57), (0.76, 0.51), (1.0, 0.45)]),
    super::terrain::profile(x, &[(0.0, 0.57), (0.56, 0.63), (0.84, 0.58), (1.0, 0.49)]),
    super::terrain::profile(x, &[(0.0, 0.56), (0.33, 0.65), (0.64, 0.68), (1.0, 0.61)]),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.25)
}
