use super::relief::Material::*;
use super::shore::*;
use super::terrain::{extend, profile, Edge};

pub(super) const LANDSCAPE: super::Landscape = super::Landscape {
  id: "scene:shirakawa-go",
  base: [53., 55., 34.],
  shore: 1.0,
  snowline: 0.42,
  ridges,
  render: super::Render {
    climate: super::season::Climate::Alpine,
    focus: 0.48,
    landmark: Some(((238., 1145., 306., 798.), draw)),
    layers: [
      (Crag, [57., 70., 101.], [161., 166., 181.]),
      (Forest, [41., 60., 80.], [105., 131., 117.]),
      (Forest, [34., 52., 50.], [72., 100., 68.]),
      (Grass, [86., 75., 43.], [197., 166., 83.]),
      (Grass, [53., 55., 34.], [158., 154., 76.]),
    ],
    ..super::Render::DEFAULT
  },
  artwork: None,
};

fn ridges(x: f64) -> [f64; 5] {
  if !(0. ..=1.).contains(&x) {
    return extend(x, ridges, Edge::Hills);
  }
  let heights = [
    profile(
      x,
      &[
        (0.0, 0.239),
        (0.17, 0.176),
        (0.34, 0.336),
        (0.53, 0.268),
        (0.71, 0.318),
        (0.86, 0.202),
        (1.0, 0.246),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.331),
        (0.12, 0.352),
        (0.35, 0.491),
        (0.56, 0.399),
        (0.69, 0.439),
        (0.94, 0.266),
        (1.0, 0.267),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.429),
        (0.28, 0.567),
        (0.48, 0.625),
        (0.68, 0.527),
        (0.78, 0.555),
        (1.0, 0.382),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.661),
        (0.38, 0.639),
        (0.53, 0.716),
        (0.79, 0.608),
        (1.0, 0.638),
      ],
    ),
    profile(
      x,
      &[
        (0.0, 0.705),
        (0.27, 0.741),
        (0.63, 0.818),
        (0.83, 0.753),
        (1.0, 0.741),
      ],
    ),
  ];
  std::array::from_fn(|k| {
    let grain = super::texture((x + 12.) * 138., k as f64) - 0.5;
    heights[k] + grain * [0.021, 0.029, 0.032, 0.021, 0.035][k]
  })
}

#[test]
fn winter_changes_the_thatch_without_moving_the_roof() {
  let terrain = super::Terrain::ShirakawaGo;
  let view = super::View::new(1600, 900, terrain);
  let roof = |winter| {
    let village = Shore::new(terrain, &view, 1600, [1.; 3], 1., 0., winter).unwrap();
    village.sample(238 + 219 + 126, (798. - 9. - 128.) / 900.).unwrap()
  };
  assert!(roof(1.)[2] > roof(0.)[2] + 100.);
}

// Looking down on Ogimachi from the castle overlook.
fn draw(s: &mut Shore) {
  let snow = s.winter;
  s.tint(
    STRAW,
    super::mix([140., 100., 66.], [224., 234., 245.], snow),
    0.,
  );
  s.tint(
    SLATE,
    super::mix([65., 51., 48.], [133., 160., 194.], snow),
    0.,
  );
  for i in 0..47 {
    let x = 37. + super::noise(i) * 1050.;
    let y = 131. + super::noise(i + 70) * 60.;
    s.pine(x, y, 33. + super::noise(i + 170) * 75.);
  }
  for (x, y, r) in [
    (157., 171., 0.49),
    (439., 168., 0.62),
    (752., 164., 0.5),
    (897., 169., 0.58),
    (311., 127., 0.76),
    (602., 125., 0.68),
    (990., 109., 0.85),
    (31., 73., 0.91),
    (452., 66., 1.07),
    (722., 42., 1.14),
    (219., 9., 1.29),
  ] {
    house(s, x, y, r);
    s.pine(x - 8. * r, y - 3., 91. * r);
  }
}

fn house(s: &mut Shore, x: f64, y: f64, r: f64) {
  let p = |a: f64, b: f64| (x + a * r, y + b * r);
  s.poly(
    &[p(0., 0.), p(0., 43.), p(47., 150.), p(94., 43.), p(94., 0.)],
    WOOD,
  );
  s.poly(&[p(94., 0.), p(94., 43.), p(169., 64.), p(169., 22.)], INK);
  for h in [6., 32., 42., 53., 81., 109.] {
    let inset = ((h - 43.) * 0.44_f64).max(0.);
    s.line(p(inset, h), p(94. - inset, h), 2.4 * r, INK);
  }
  for i in 0..6 {
    let u = 3. + 17. * i as f64;
    s.line(p(u, 0.), p(u, 46.), 2. * r, INK);
  }
  for i in 0..5 {
    s.rect(
      x + (6. + i as f64 * 17.) * r,
      y + 11. * r,
      11. * r,
      18. * r,
      LIGHT,
    );
    s.rect(
      x + (99. + i as f64 * 14.) * r,
      y + (10. + 4. * i as f64) * r,
      8. * r,
      16. * r,
      LIGHT,
    );
  }
  for a in [28., 48.] {
    s.rect(x + a * r, y + 58. * r, 14. * r, 17. * r, INK);
  }
  s.rect(x + 41. * r, y + 90. * r, 12. * r, 14. * r, LIGHT);
  s.poly(
    &[p(47., 151.), p(130., 169.), p(183., 59.), p(99., 38.)],
    STRAW,
  );
  s.line(p(-5., 39.), p(47., 151.), 11. * r, SLATE);
  s.line(p(47., 151.), p(99., 38.), 10. * r, SLATE);
  for i in 0..6 {
    let u = i as f64 / 6.;
    s.line(
      p(50. + 83. * u, 148. + 18. * u),
      p(99. + 83. * u, 39. + 21. * u),
      1.7 * r,
      SLATE,
    );
  }
  s.line(p(45., 152.), p(133., 171.), 7. * r, STRAW);
}
