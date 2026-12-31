use super::relief::Material::*;
use super::shore::*;

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:neuschwanstein",
  base: [16., 32., 42.],
  shore: 1.00,
  snowline: 0.31,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Alpine,
    focus: 0.61,
    sky_spans: true,

    landmark: Some(((730.0, 494.0, 382.0, 585.0), draw)),
    layers: [
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Crag, [53., 68., 102.], [172., 170., 171.]),
      (Forest, [18., 43., 52.], [84., 117., 91.]),
      (Forest, [24., 50., 51.], [116., 144., 68.]),
      (Forest, [16., 32., 42.], [64., 96., 56.]),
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
        (0.0, 0.31),
        (0.08, 0.27),
        (0.21, 0.17),
        (0.27, 0.29),
        (0.34, 0.23),
        (0.48, 0.4),
        (0.74, 0.47),
        (0.86, 0.34),
        (0.91, 0.29),
        (1.0, 0.37),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.32),
        (0.13, 0.37),
        (0.19, 0.33),
        (0.28, 0.44),
        (0.38, 0.41),
        (0.61, 0.58),
        (0.81, 0.44),
        (1.0, 0.35),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.52),
        (0.27, 0.59),
        (0.55, 0.68),
        (0.8, 0.58),
        (1.0, 0.45),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.62),
        (0.26, 0.72),
        (0.41, 0.69),
        (0.52, 0.59),
        (0.66, 0.57),
        (0.78, 0.65),
        (1.0, 0.67),
      ],
    ),
    super::terrain::profile(
      x,
      &[
        (0.0, 0.66),
        (0.22, 0.76),
        (0.45, 0.71),
        (0.54, 0.63),
        (0.66, 0.62),
        (0.8, 0.71),
        (1.0, 0.57),
      ],
    ),
  ];
  std::array::from_fn(|k| heights[k] + super::terrain::detail(x, k, (2. * x - 1.).abs()) * 0.35)
}

// The Palas and gatehouse seen from Marienbrücke.
fn draw(s: &mut Shore) {
  s.tint(WHITE, [248., 234., 205.], 0.);
  s.tint(SLATE, [49., 69., 94.], 0.);
  s.tint(STRAW, [175., 161., 150.], 0.);
  s.poly(
    &[(0., 0.), (99., 84.), (219., 112.), (420., 65.), (493., 0.), (282., 28.), (129., 21.)],
    PINE,
  );
  for (x, y, w, h) in [
    (76., 66., 155., 168.),
    (209., 78., 116., 117.),
    (319., 42., 98., 85.),
  ] {
    s.rect(x, y, w, h, WHITE);
    s.rect(x, y, 0.28 * w, h, STRAW);
    s.poly(
      &[
        (x - 9., y + h),
        (x + 21., y + h + 56.),
        (x + w - 20., y + h + 56.),
        (x + w + 7., y + h),
      ],
      SLATE,
    );
    for i in 0..(h / 29.) as usize {
      for j in 0..(w / 19.) as usize {
        let u = x + 9. + 19. * j as f64;
        let v = y + h - 24. - 29. * i as f64;
        s.rect(
          u,
          v,
          8.,
          15.,
          if (j + i * 3) % 5 == 0 { LIGHT } else { INK },
        );
        s.rect(u - 2., v - 2., 12., 2., WOOD);
      }
    }
  }
  for (x, y, w, h) in [
    (68., 54., 31., 174.),
    (180., 148., 41., 139.),
    (223., 45., 43., 171.),
    (296., 58., 22., 102.),
    (409., 47., 30., 143.),
  ] {
    s.rect(x - w / 2., y, w, h, WHITE);
    s.rect(x - w / 2., y, w * 0.39, h, STRAW);
    s.rect(x - w * 0.62, y + h - 32., 1.24 * w, 33., WHITE);
    for dx in [-0.33, 0., 0.33] {
      s.rect(x + w * dx - 2., y + h - 24., 5., 18., INK);
    }
    s.poly(
      &[
        (x - w * 0.76, y + h),
        (x - w * 0.37, y + h + w * 0.49),
        (x, y + h + w * 2.08),
        (x + w * 0.39, y + h + w * 0.48),
        (x + w * 0.76, y + h),
      ],
      SLATE,
    );
    s.rect(x - 1., y + h + w * 2., 2., 13., INK);
  }
  for i in 0..59 {
    let x = 18. + super::noise(i) * 452.;
    let h = 39. + super::noise(i + 66) * 70.;
    s.pine(x, super::noise(i + 117) * 26., h);
  }
}
