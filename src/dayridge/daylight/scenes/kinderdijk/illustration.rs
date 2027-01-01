use super::Brush;

pub(super) fn land(b: &mut Brush) {
  b.wash(
    0x75a69a,
    0xebcf77,
    0.,
    "M-3200 553H-222L379 525 1164 547 1624 523H4800V940H-3200Z",
  );
  b.wash(
    0xc8d334,
    0x578135,
    -0.42,
    "M-3200 579H-376Q382 563 977 583T1838 565H4800V940H-3200Z",
  );
  b.grove(-89., 560., 30., 0., 0.51, 10);
  b.grove(1084., 575., 36., -1., 0.55, 20);
  b.fill(0xfce26c, -0.85, "M129 614L671 592 343 609Z M888 614L1443 601 1609 612Z");
}

pub(super) fn near(b: &mut Brush) {
  b.fill(
    0x506920,
    -0.42,
    "M-3200 715H-42L357 837 689 918H-3200Z M1053 914L1661 738H4800V941Z",
  );
  for i in 0..70 {
    let s = super::noise(i) * 1.43 + 0.59;
    b.at(
      if i % 2 == 0 {
        i as f64 * 5.
      } else {
        1600. - i as f64 * 4.
      },
      936.,
      s,
      s,
    );
    b.canvas.turn(37. * super::noise(i + 21) - 18.);
    b.fill(0x4f731a, 0.4, "M0 0L-27 -82 -3 -52 -2 -143 1 -141 5 -40 23 -69 11 0Z");
    b.fill(0xc98722, -0.8, "M-4 -118L-5 -146 1 -153 4 -119Z");
  }
  b.reset();
}
