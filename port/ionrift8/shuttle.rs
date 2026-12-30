//! Deux véhicules de service. 4 colonnes × 3 tuiles, ancrage central.
use super::{Sheet, P};
pub fn emit(rom: &mut Vec<u8>) {
    for oncoming in [false, true] {
        for tilt in 0..8 {
            for size in 1..=16 {
                let mut s = Sheet::new(64, 48, 0);
                let angle = tilt as f64 * std::f64::consts::FRAC_PI_2 / 7.
                    * if oncoming { 1. } else { -1. };
                let (sin, cos) = angle.sin_cos();
                let point = |x: i32, y: i32| {
                    let k = size as f64 / 16. * (1. - 0.13 * sin.abs().powi(4));
                    (
                        32 + ((x as f64 * cos - y as f64 * sin) * k).round() as i32,
                        24 + ((y as f64 * cos + x as f64 * sin) * k).round() as i32,
                    )
                };
                for y in 10..15 {
                    for x in -18..=18 {
                        if (x + y) & 1 == 0 && x * x + 28 * (y - 12) * (y - 12) < 321 {
                            let (u, w) = point(x, y);
                            s.put(u, w, 1);
                        }
                    }
                }
                let mut shape = |c, pts: &[P]| {
                    s.poly(
                        &pts.iter().map(|&(x, y)| point(x, y)).collect::<Vec<_>>(),
                        c,
                    );
                };
                shape(
                    1,
                    &[
                        (-17, -3),
                        (-7, -10),
                        (7, -10),
                        (17, -3),
                        (12, 6),
                        (0, 9),
                        (-12, 6),
                    ],
                );
                shape(2, &[(-14, 2), (14, 2), (7, 7), (-7, 7)]);
                shape(3, &[(-12, -2), (-6, -11), (6, -11), (12, -2)]);
                shape(1, &[(-9, -4), (-5, -10), (5, -10), (9, -4)]);
                shape(6, &[(-7, -5), (-4, -9), (4, -9), (7, -5)]);
                shape(7, &[(-5, -7), (-4, -9), (1, -9), (-1, -7)]);
                for side in [-1, 1] {
                    let mut wing = |c, pts: &[P]| {
                        shape(
                            c,
                            &pts.iter().map(|&(x, y)| (x * side, y)).collect::<Vec<_>>(),
                        )
                    };
                    if oncoming {
                        wing(1, &[(4, -3), (19, -4), (24, -11), (24, 2), (15, 6), (1, 3)]);
                        wing(9, &[(1, -4), (20, -3), (23, -8), (22, 1), (3, 3)]);
                        wing(10, &[(0, -4), (19, -3), (17, 0), (0, 1)]);
                        wing(7, &[(9, -2), (18, -2), (16, 1), (10, 1)]);
                        wing(15, &[(12, -2), (17, -2), (16, 0), (11, 0)]);
                        wing(11, &[(3, 2), (17, 2), (12, 5), (2, 4)]);
                    } else {
                        wing(
                            1,
                            &[
                                (7, -4),
                                (17, -12),
                                (19, -12),
                                (19, -4),
                                (26, -1),
                                (21, 4),
                                (5, 5),
                            ],
                        );
                        wing(
                            4,
                            &[(8, -4), (17, -10), (17, -3), (24, -1), (21, 2), (9, 2)],
                        );
                        wing(5, &[(11, -3), (16, -8), (16, -3), (22, -1), (12, 0)]);
                        wing(1, &[(6, -1), (18, -1), (15, 5), (6, 5)]);
                        wing(8, &[(7, 0), (16, 0), (14, 4), (7, 4)]);
                        wing(15, &[(8, 1), (15, 1), (13, 3), (8, 3)]);
                    }
                }
                if oncoming {
                    shape(10, &[(-10, -4), (10, -4), (0, 5)]);
                    shape(15, &[(-4, -3), (4, -3), (0, 0)]);
                } else {
                    shape(5, &[(-11, -4), (11, -4), (4, 1), (-4, 1)]);
                    shape(4, &[(-6, 0), (6, 0), (3, 5), (-3, 5)]);
                    shape(12, &[(-3, 1), (3, 1), (2, 3), (-2, 3)]);
                }
                if size <= 2 {
                    s.put(32, 24, if oncoming { 10 } else { 5 });
                }
                s.emit(rom);
            }
        }
    }
}
