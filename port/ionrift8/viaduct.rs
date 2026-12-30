//! Construction des volumes extérieurs dans le même espace que les seuils.
use super::{project_many, Sheet, View, P};
use ir68_traffic::{clip, CrossSection};

const GATES: [(u16, u16); 2] = [(6368, 54), (7148, 82)];
const POSTS: [u16; 7] = [5980, 6200, 6550, 6760, 6970, 7360, 7550];

fn point(v: View, z: u16, x: i16, h: i16) -> P {
    let section = CrossSection {
        axis: v.axis(z),
        floor: 29,
        z,
    };
    let mut xy = [0];
    assert!(project_many::<160, 100>(&[section.point(x, h)], &mut xy));
    ((xy[0] >> 16) as i16 as i32, xy[0] as i16 as i32)
}

fn gate(s: &mut Sheet, v: View, p: u16, at: u16, len: u16, wide: bool) {
    let Some((a, b)) = clip(p, at, len, 24, 4096) else {
        return;
    };
    let arch = if wide { 47 } else { 54 };
    let roof = arch + if wide { 20 } else { 13 };
    let mut draw = |c, pts: &[(i16, i16, u16)]| {
        s.poly(
            &pts.iter()
                .map(|&(x, h, z)| point(v, z, x, h))
                .collect::<Vec<_>>(),
            c,
        );
    };
    // Épaisseur dans la direction du déplacement, éclairage sous le tablier.
    draw(
        1,
        &[(-46, arch, a), (46, arch, a), (46, arch, b), (-46, arch, b)],
    );
    for side in [-1, 1] {
        let x = side * 45;
        draw(7, &[(x, 0, a), (x, 0, b), (x, arch, b), (x, arch, a)]);
        draw(
            9,
            &[(x, 6, a), (x, 6, b), (x, arch - 11, b), (x, arch - 11, a)],
        );
        for strip in [6, 29] {
            let u = side * strip;
            let w = side * (strip + 3);
            draw(
                11,
                &[(u, arch, a), (w, arch, a), (w, arch, b), (u, arch, b)],
            );
        }
        let mut start = 0;
        while start + 9 < len {
            if let Some((u, w)) = clip(p, at + start, 7, 24, 4096) {
                draw(2, &[(x, 1, u), (x, 1, w), (x, arch, w), (x, arch, u)]);
                draw(
                    13,
                    &[(x, 9, u), (x, 9, w), (x, arch - 13, w), (x, arch - 13, u)],
                );
                draw(
                    8,
                    &[(-45, arch, u), (45, arch, u), (45, arch, w), (-45, arch, w)],
                );
                draw(
                    15,
                    &[
                        (side * 15, arch, u),
                        (side * 29, arch, u),
                        (side * 29, arch, w),
                        (side * 15, arch, w),
                    ],
                );
            }
            start += 20;
        }
    }
    if wide {
        // Appuis extérieurs du tablier. La face sous le pont rejoint
        // le nu intérieur du pilier, même après coupe par le plan proche.
        for side in [-1, 1] {
            let post = side * 116;
            draw(
                7,
                &[(post, 0, a), (post, 0, b), (post, arch, b), (post, arch, a)],
            );
            draw(
                9,
                &[
                    (post, 5, a),
                    (post, 5, b),
                    (post, arch - 10, b),
                    (post, arch - 10, a),
                ],
            );
            draw(
                1,
                &[
                    (post, arch, a),
                    (post, arch, b),
                    (side * 54, arch, b),
                    (side * 54, arch, a),
                ],
            );
        }
    }
    if at < p + 24 {
        return;
    }
    let mut face = |color, poly: &[(i16, i16)]| {
        s.poly(
            &poly
                .iter()
                .map(|&(x, h)| point(v, a, x, h))
                .collect::<Vec<_>>(),
            color,
        );
    };
    let width = if wide { 135 } else { 59 };
    face(
        1,
        &[(-width, arch), (width, arch), (width, roof), (-width, roof)],
    );
    face(
        10,
        &[
            (-width, arch + 2),
            (width, arch + 2),
            (width, roof - 1),
            (-width, roof - 1),
        ],
    );
    face(
        12,
        &[
            (-width, roof - 3),
            (width, roof - 3),
            (width, roof),
            (-width, roof),
        ],
    );
    face(
        1,
        &[
            (-45, arch + 3),
            (45, arch + 3),
            (45, roof - 3),
            (-45, roof - 3),
        ],
    );
    for side in [-1, 1] {
        let mut flank = |color, poly: &[(i16, i16)]| {
            face(
                color,
                &poly.iter().map(|&(x, h)| (side * x, h)).collect::<Vec<_>>(),
            );
        };
        flank(
            1,
            &[
                (44, 0),
                (63, 0),
                (58, roof),
                (44, roof),
                (34, arch),
                (44, arch - 10),
            ],
        );
        flank(9, &[(46, 1), (60, 1), (56, roof - 2), (46, roof - 2)]);
        flank(11, &[(54, 1), (60, 1), (56, roof - 2), (52, roof - 2)]);
        flank(13, &[(46, 7), (49, 7), (49, arch - 8), (46, arch - 8)]);
        flank(
            15,
            &[
                (46, arch - 6),
                (50, arch - 6),
                (50, arch - 2),
                (46, arch - 2),
            ],
        );
        flank(2, &[(44, arch - 9), (36, arch), (44, arch)]);
        flank(1, &[(45, roof), (55, roof), (55, roof + 6), (45, roof + 6)]);
        flank(
            13,
            &[
                (46, roof + 2),
                (54, roof + 2),
                (54, roof + 5),
                (46, roof + 5),
            ],
        );
        let mid = (arch + roof) / 2;
        for i in [8, 20, 32] {
            flank(
                if wide { 13 } else { 15 },
                &[
                    (i, mid),
                    (i + 5, roof - 4),
                    (i + 9, roof - 4),
                    (i + 4, mid),
                    (i + 9, arch + 4),
                    (i + 5, arch + 4),
                ],
            );
        }
        if wide {
            flank(
                1,
                &[
                    (112, 0),
                    (134, 0),
                    (129, arch),
                    (116, arch),
                    (101, arch),
                    (116, arch - 14),
                ],
            );
            flank(10, &[(116, 3), (130, 3), (126, arch - 2), (118, arch - 2)]);
            flank(12, &[(116, 4), (118, arch - 2), (121, arch - 2), (120, 4)]);
            flank(7, &[(121, 3), (130, 3), (126, arch - 2), (124, arch - 2)]);
            flank(13, &[(118, 8), (128, 8), (128, 12), (118, 12)]);
            for j in 0..5 {
                let x = 63 + j * 15;
                flank(
                    7,
                    &[
                        (x, arch + 4),
                        (x + 8, arch + 4),
                        (x + 14, roof - 4),
                        (x + 6, roof - 4),
                    ],
                );
            }
        }
    }
}

fn post(im: &mut Sheet, v: View, p: u16, at: u16, index: usize) {
    let Some((a, b)) = clip(p, at, 14, 24, 4096) else {
        return;
    };
    for side in [-1, 1] {
        let tall = (index & 1 == 0) == (side < 0);
        let h = if tall { 38 } else { 19 };
        let u = if tall { 57 } else { 48 };
        let q = |x, h, z| point(v, z, side * x, h);
        let mut plate = |c, poly: &[(i16, i16, u16)]| {
            im.poly(
                &poly.iter().map(|&(x, h, z)| q(x, h, z)).collect::<Vec<_>>(),
                c,
            );
        };
        plate(7, &[(u, 0, a), (u, 0, b), (u + 3, h, b), (u + 3, h, a)]);
        plate(10, &[(u, 4, a), (u, 4, b), (u + 1, 9, b), (u + 1, 9, a)]);
        plate(
            13,
            &[
                (u + 2, h - 7, a),
                (u + 2, h - 7, b),
                (u + 3, h, b),
                (u + 3, h, a),
            ],
        );
        if at < p + 24 {
            continue;
        }
        plate(
            1,
            &[(u - 3, 0, a), (u + 12, 0, a), (u + 10, h, a), (u + 3, h, a)],
        );
        plate(
            9,
            &[
                (u, 1, a),
                (u + 10, 1, a),
                (u + 9, h - 1, a),
                (u + 4, h - 1, a),
            ],
        );
        plate(12, &[(u + 7, 1, a), (u + 10, 1, a), (u + 9, h - 2, a)]);
        plate(
            13,
            &[
                (u + 2, h - 8, a),
                (u + 9, h - 8, a),
                (u + 9, h - 2, a),
                (u + 3, h - 2, a),
            ],
        );
        plate(
            15,
            &[
                (u + 3, h - 5, a),
                (u + 8, h - 5, a),
                (u + 8, h - 3, a),
                (u + 3, h - 3, a),
            ],
        );
        if tall {
            plate(1, &[(u, 18, a), (u + 7, 18, a), (u + 6, 29, a), (u, 29, a)]);
            plate(
                15,
                &[
                    (u + 1, 23, a),
                    (u + 5, 28, a),
                    (u + 5, 25, a),
                    (u + 3, 23, a),
                    (u + 5, 21, a),
                    (u + 5, 19, a),
                ],
            );
        }
    }
}
pub fn fixtures(s: &mut Sheet, v: View, p: u16) {
    for i in (0..POSTS.len()).rev() {
        post(s, v, p, POSTS[i], i);
        if i == 5 {
            gate(s, v, p, GATES[1].0, GATES[1].1, true);
        }
        if i == 2 {
            gate(s, v, p, GATES[0].0, GATES[0].1, false);
        }
    }
}
pub fn shade(s: &mut Sheet, v: View, p: u16) {
    for (at, len) in GATES {
        if let Some((a, b)) = clip(p, at, len, 24, 4096) {
            let q = |x, z| point(v, z, x, 0);
            let span = if len > 54 { 126 } else { 45 };
            s.poly(&[q(-span, a), q(span, a), q(span, b), q(-span, b)], 8);
            for side in [-1, 1] {
                s.poly(
                    &[
                        q(34 * side, a),
                        q(35 * side, a),
                        q(35 * side, b),
                        q(34 * side, b),
                    ],
                    11,
                );
            }
        }
    }
}

/// Position du pilote à 96 unités de la caméra. Pénombre de chaque côté.
pub fn daylight(p: i32) -> i32 {
    let x = p + 96;
    let mut amount = 256;
    for (at, length) in GATES {
        let a = i32::from(at);
        let b = a + i32::from(length);
        let shade = ir68_portal::smooth(x, a - 24, a + 12)
            .min(256 - ir68_portal::smooth(x, b - 12, b + 24));
        amount = amount.min(256 - shade);
    }
    amount
}
