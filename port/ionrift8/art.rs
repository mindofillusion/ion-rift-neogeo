use super::*;
// Coordonnées locales du véhicule au repos. Le canon pointe vers le haut.
fn ship(a: i16, wire: bool) -> Sheet {
    let mut im = Sheet::new(144, 144, 0);
    let rot = |x: i32, y: i32| {
        let x = x * 98 / 100;
        let y = y * 93 / 100;
        let angle = a as f64 * std::f64::consts::PI / 128.;
        let c = (angle.cos() * 256.).round() as i32;
        let s = (angle.sin() * 256.).round() as i32;
        (
            72 + ((x * c + y * s + 128) >> 8),
            72 + ((y * c - x * s + 128) >> 8),
        )
    };
    for y in 29i32..39 {
        for x in -57i32..58 {
            if (x + y) & 1 == 0 && x.abs() + 2 * (y - 33).abs() < 58 {
                let (x, y) = rot(x, y);
                im.put(x, y, 1);
            }
        }
    }
    for side in [-1, 1] {
        let mut draw = |c, p: &[P]| {
            im.poly(
                &p.iter().map(|&(x, y)| rot(x * side, y)).collect::<Vec<_>>(),
                c,
            )
        };
        draw(4, &[(0, 24), (12, 23), (25, 16), (30, 14), (0, 17)]);
        draw(3, &[(0, 29), (12, 28), (22, 21), (0, 24)]);
        draw(2, &[(43, 8), (52, -8), (61, 4), (53, 18), (48, 11)]);
        draw(4, &[(42, 8), (51, -7), (58, 2), (53, 10)]);
        draw(
            7,
            &[
                (17, 3),
                (51, 3),
                (57, 0),
                (59, 6),
                (52, 10),
                (25, 13),
                (16, 13),
            ],
        );
        draw(8, &[(18, 3), (50, 3), (57, 0), (55, 6), (24, 8)]);
        draw(
            6,
            &[(50, -11), (60, -1), (62, 8), (54, 25), (56, 12), (57, 3)],
        );
        draw(8, &[(47, -13), (58, -5), (62, 3), (60, 9), (56, 1)]);
        draw(5, &[(0, 25), (14, 24), (31, 14), (23, 6), (0, 6)]);
        draw(7, &[(0, 21), (17, 20), (31, 13), (18, -7), (0, -18)]);
        draw(8, &[(0, 17), (25, 15), (31, 12), (17, -9), (0, -18)]);
        draw(5, &[(14, 0), (23, 9), (19, -4), (7, -17)]);
        draw(2, &[(21, 3), (9, -14), (5, -24), (13, -11)]);
        draw(1, &[(0, 2), (16, 2), (12, -4), (0, -5)]);
        draw(7, &[(0, -5), (13, -4), (5, -22), (0, -24)]);
        draw(9, &[(0, -6), (4, -6), (0, -11)]);
        draw(3, &[(2, -10), (10, -14), (7, -26), (2, -30)]);
        draw(11, &[(3, -15), (9, -17), (6, -29), (4, -31)]);
        draw(
            10,
            &[(0, -19), (6, -18), (10, -25), (7, -31), (3, -34), (0, -34)],
        );
        draw(11, &[(0, -18), (6, -19), (9, -26), (4, -29), (0, -30)]);
        draw(4, &[(0, -15), (6, -17), (6, -23), (3, -26), (0, -27)]);
        draw(3, &[(0, -16), (5, -18), (5, -22), (2, -25), (0, -25)]);
        draw(2, &[(0, -17), (4, -18), (4, -21), (0, -23)]);
    }
    if wire {
        let src = im.data.clone();
        for i in 145..src.len() - 145 {
            if src[i] > 1 {
                im.data[i] = if src[i] == src[i + 1] && src[i] == src[i + 144] {
                    0
                } else if src[i] < 5 {
                    2
                } else {
                    7
                };
            }
        }
    }
    im
}
fn object(kind: u16, a: i16, size: i32) -> Sheet {
    let mut im = Sheet::new(64, 48, 0);
    let mut draw = |c, p: &[P]| {
        let t: Vec<_> = p
            .iter()
            .map(|&(x, y)| {
                let (s, k) = (sin(a) as i32, sin(a + 16) as i32);
                (
                    32 + ((x * k + y * s) * size + 1536).div_euclid(3072),
                    24 + ((y * k - x * s) * size + 1536).div_euclid(3072),
                )
            })
            .collect();
        im.poly(&t, c)
    };
    match kind {
        0 => {
            draw(
                2,
                &[(-23, 2), (-16, -3), (12, -5), (23, 2), (14, 6), (-16, 7)],
            );
            draw(
                3,
                &[(-18, 1), (-11, -9), (10, -9), (17, 1), (14, 6), (-14, 6)],
            );
            draw(
                4,
                &[(-15, -1), (-9, -7), (10, -7), (15, 0), (9, 2), (-10, 2)],
            );
            draw(1, &[(-9, -3), (-5, -8), (6, -8), (9, -3)]);
            for x in [-12, 12] {
                draw(8, &[(x - 3, 0), (x + 3, 0), (x + 2, 4), (x - 2, 4)]);
            }
        }
        1 => {
            let star: Vec<_> = (0..10)
                .map(|i| {
                    let a = i * 64 / 10;
                    let r = if i & 1 == 0 { 16 } else { 8 };
                    (sin(a) as i32 * r / 256, -(sin(a + 16) as i32 * r / 256))
                })
                .collect();
            draw(12, &star);
        }
        2 => {
            draw(
                13,
                &[(-24, 6), (0, -9), (24, 6), (19, 12), (0, 2), (-19, 12)],
            );
            draw(9, &[(-11, 9), (0, 3), (11, 9), (0, 14)]);
        }
        3 => {
            for i in 0..8 {
                let x = sin(i * 8) as i32 / 14;
                let y = sin(i * 8 + 16) as i32 / 14;
                draw(13, &[(x - 5, y), (x, y - 6), (x + 5, y)]);
            }
            draw(9, &[(-9, 0), (0, -12), (10, 0), (0, 11)]);
        }
        _ => unreachable!(),
    }
    im
}
fn colour(c: u32) -> u16 {
    let f = |i: u32| ((((c >> i) & 255) * 31 + 127) / 255) as u16;
    let (r, g, b) = (f(16), f(8), f(0));
    ((r & 1) << 14)
        | ((g & 1) << 13)
        | ((b & 1) << 12)
        | ((r >> 1) << 8)
        | ((g >> 1) << 4)
        | (b >> 1)
}
pub fn build(c: &mut Vec<u8>) {
    for wire in [false, true] {
        for a in -64..=64 {
            ship(a, wire).emit(c);
        }
    }
    assert_eq!(c.len() / 128, 20899);
    for kind in 0..4 {
        for a in (-16..=16).step_by(2) {
            for size in 1..=12 {
                object(kind, a, size).emit(c);
            }
        }
    }
    assert_eq!(c.len() / 128, super::pulse::FIRST as usize);
    assert!(ir68_beam::TILES <= 2448);
    for id in 0..ir68_beam::TILES {
        let mask = ir68_beam::tile(id, [13, 9, 9, 14]);
        c.extend(sprite(&mask).unwrap());
    }
    // Conserver les indices de toutes les navettes et des décors de la 05.
    c.resize(33139 * 128, 0);
    let mut pal = vec![0u16; 576];
    for (i,s) in [
 "000000 010101 333333 636363 a0a0a0 650000 890000 a80000 cc0000 fffa00 61bec4 b0e5e5 68ff70 ff7800 ffffff 985200",
 "000000 253814 2b421a 335020 406127 497333 528139 3a4026 484e31 545b38 666e46 717a4e 7f8b58 ff5300 b59a7d ffffff",
 "000000 2a0a0a 481112 631a14 812117 9b281e b83a26 4d2c1a 693c21 834e2e 985f38 ab7346 b78552 ff5300 b59a7d ffffff",
 "000000 161631 1c1e49 232562 2d2e7a 343887 3d4495 162a3d 1e374e 244459 2b5269 30607c 3c718e ff5300 b59a7d ffffff",
 "000000 241e19 38241d 563025 743d30 874934 995e44 192326 233435 2b4146 335154 406064 507275 ff5300 b59a7d ffffff",
 "000000 100e22 292046 69647e 12799e 21ebd8 4279ba 85e6ff f72c39 c45712 ffc535 af321c ffba53 00a3a1 b5997e fffce9"
 ].iter().enumerate(){for (j,v) in s.split_whitespace().enumerate(){pal[i*16+j]=colour(u32::from_str_radix(v,16).unwrap());}}
    for (i, s) in super::panorama::SKY
        .iter()
        .chain(super::panorama::LAND.iter())
        .enumerate()
    {
        assert_eq!(s.split_whitespace().count(), 16);
        for (j, v) in s.split_whitespace().enumerate() {
            pal[(16 + i) * 16 + j] = colour(u32::from_str_radix(v, 16).unwrap());
        }
    }
    for (i, fg) in [
        0x050505, 0xffff12, 0x04ca11, 0xf50000, 0x1950ff, 0xffffff, 0x87e9fc, 0x101010, 0xffffff,
        0xffd030,
    ]
    .into_iter()
    .enumerate()
    {
        let p = &mut pal[(i + 6) * 16..(i + 7) * 16];
        p[1] = colour(fg);
        p[2] = colour(if i == 0 || i == 7 { 0xaaaaaa } else { 0x000000 });
        p[3] = colour(0x555555);
        p[4] = colour(0xdddddd);
        p[5] = colour(0xff1712);
        p[6] = colour(0x710100);
        p[7] = colour(0x808080);
        p[8] = colour(0xa6a6a6);
    }
    // Sept intervalles de lumière, de la voûte au plein jour.
    for j in 0..8 {
        for (i, c) in [
            0x000000u32,
            0x010101,
            0x333333,
            0x636363,
            0xa0a0a0,
            0x650000,
            0x890000,
            0xa80000,
            0xcc0000,
            0xfffa00,
            0x61bec4,
            0xb0e5e5,
            0x68ff70,
            0xff7800,
            0xffffff,
            0x985200,
        ]
        .into_iter()
        .enumerate()
        {
            let mut rgb = 0;
            for k in [0, 8, 16] {
                let base = (c >> k) & 255;
                let lit = if i < 2 {
                    base
                } else {
                    (base * (210 + j as u32 * 15) / 256 + (j as u32 * 2)).min(255)
                };
                rgb |= lit << k;
            }
            pal[(24 + j) * 16 + i] = colour(rgb);
        }
    }
    for (i, c) in super::marquee::INK.into_iter().enumerate() {
        pal[14 * 16 + i] = colour(c);
    }
    for (i, base) in [2, 3, 4, 1].into_iter().enumerate() {
        let offset = (32 + i) * 16;
        pal.copy_within(base * 16..base * 16 + 16, offset);
        for (c, rgb) in [0x495169, 0xacbbcf, 0x24f6fc, 0xf42138]
            .into_iter()
            .enumerate()
        {
            pal[offset + 10 + c] = colour(rgb);
        }
    }
    fs::write(
        "pal.bin",
        pal.into_iter()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut f = include_bytes!("font.bin").to_vec();
    for code in 32..=90 {
        for i in code * 32..code * 32 + 32 {
            let b = f[i];
            f[i] = if b & 15 == 1 { 1 } else { 2 } | if b & 240 == 16 { 16 } else { 32 };
        }
    }
    for code in 91..=106 {
        let pixels = std::array::from_fn(|i| {
            let (x, y) = (i % 8, i / 8);
            if code == 91 {
                if y == 0 || x == 0 {
                    4
                } else if y == 7 || x == 7 {
                    3
                } else {
                    2
                }
            } else if code == 92 {
                if y == 0 {
                    4
                } else if y == 7 {
                    3
                } else {
                    2
                }
            } else if code == 93 {
                0
            } else if x % 3 != 0 && y >= 106 - code {
                if x % 3 == 1 {
                    5
                } else {
                    6
                }
            } else {
                2
            }
        });
        f[code * 32..code * 32 + 32].copy_from_slice(&fix(&pixels).unwrap());
    }
    for (i, p) in include_bytes!("hud.idx").chunks_exact(64).enumerate() {
        let n = 256 + i;
        f[n * 32..n * 32 + 32].copy_from_slice(&fix(p.try_into().unwrap()).unwrap());
    }
    for j in 0..=16 {
        let pixels = std::array::from_fn(|i| {
            if i % 4 != 0 && i / 8 + j >= 8 {
                if i % 4 == 1 {
                    5
                } else {
                    6
                }
            } else {
                2
            }
        });
        f[(420 + j) * 32..(421 + j) * 32].copy_from_slice(&fix(&pixels).unwrap());
    }
    super::marquee::emit(&mut f);
    fs::write("s1.bin", f).unwrap();
}
