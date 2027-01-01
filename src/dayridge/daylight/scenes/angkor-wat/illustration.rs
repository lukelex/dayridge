use super::Brush;

pub(super) fn land(b: &mut Brush) {
  b.wash(
    0x759ab6,
    0xf3ca8a,
    0.,
    "M-3200 416H-108L147 378 451 428 1011 367 1390 412 1731 328H4800V945H-3200Z",
  );
  b.wash(
    0x478833,
    0x174647,
    0.,
    "M-3200 488H-317L175 462 624 512 1344 447 1871 474H4800V940H-3200Z",
  );
  b.grove(-67., 472., 45., 3., 0.9, 13);
  b.grove(1132., 483., 43., -3., 0.94, 16);
  b.fill(0xdbac58, -0.85, "M-310 559H1711L1333 574H0Z");
}

pub(super) fn near(b: &mut Brush) {
  for i in 0..36 {
    let x = if i % 2 == 0 {
      i as f64 * 22.
    } else {
      1690. - i as f64 * 17.
    };
    let y = 769. + super::noise(i) * 146.;
    let s = (y - 682.) / 160.;
    b.at(x, y, s, s);
    b.fill(0x135049, 0.2, "M-57 0Q-42 -19 31 -14Q99 3 17 13Q-42 14 -57 0Z");
    b.fill(0x84bb27, -0.65, "M-57 0Q-42 -19 31 -14L1 -1 53 -6Q31 16 -57 0Z");
    if i % 3 == 0 {
      b.fill(
        0xff6896,
        -0.7,
        "M0 1Q-28 -4 -31 -30L-12 -19 0 -43 11 -19 32 -30Q28 -6 0 1Z",
      );
      b.fill(0xffda88, -0.8, "M0 1L-11 -12 1 -10 10 -14Z");
    }
  }
  b.reset();
}
