//! Dessin des pages FIX. Chaque point est calculé dans le générateur Rust.
use super::{fix, Sheet};
pub const INK: [u32; 16] = [
    0, 0x080c23, 0x161b42, 0x272869, 0x63358b, 0xff5572, 0xff803c, 0xffdf78, 0x27e2ed, 0x2a88c8,
    0xfff8de, 0xe92137, 0x8a1939, 0x9fecf7, 0x48448b, 0x100e25,
];
fn rect(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for j in y..y + h {
        for i in x..x + w {
            s.put(i, j, c)
        }
    }
}
fn caption(s: &mut Sheet, x: i32, y: i32, txt: &str, c: u8, step: i32) {
    let font = include_bytes!("font.bin");
    for (n, ch) in txt.bytes().enumerate() {
        for u in 0..8 {
            for v in 0..8 {
                let byte = font[ch as usize * 32 + [16, 24, 0, 8][u / 2] + v];
                if (byte >> (4 * (u & 1))) & 15 == 1 {
                    s.put(x + n as i32 * step + u as i32, y + v as i32, c);
                }
            }
        }
    }
}
fn center(s: &mut Sheet, y: i32, txt: &str, c: u8, step: i32) {
    caption(s, 161 - txt.len() as i32 * step / 2, y, txt, c, step);
}
// Logotype incliné, biseau supérieur clair et tranche indigo.
fn logo(s: &mut Sheet) {
    let mut m = Sheet::new(320, 80, 0);
    for &(x, w, l) in &[
        (36, 15, 'I'),
        (56, 38, 'O'),
        (99, 38, 'N'),
        (157, 38, 'R'),
        (200, 14, 'I'),
        (219, 33, 'F'),
        (256, 36, 'T'),
    ] {
        for y in 0..38 {
            for a in 0..w {
                let k: i32 = a.min(w - 1 - a);
                let on = match l {
                    'I' => true,
                    'O' => k + y.min(37 - y) >= 6 && (k < 11 || y < 8 || y >= 30),
                    'N' => k < 10 || (a * 38 - y * 26 - 220).abs() < 226,
                    'R' => {
                        a < 11
                            || (y < 24
                                && a < w - ((5 - y).max(0) + (y - 18).max(0))
                                && (y < 8 || y >= 16 || a > w - 12))
                            || (y >= 20 && (a - y + 6).abs() < 7)
                    }
                    'F' => a < 11 || y < 8 || (y >= 15 && y < 23 && a < w - 6),
                    _ => y < 8 || (a >= 12 && a < 24),
                };
                if on {
                    m.put(x + a + (18 - y) / 4, 19 + y, 1);
                }
            }
        }
    }
    for y in 16..60 {
        for x in 20..310 {
            if m.data[(y * 320 + x) as usize] > 0 {
                for i in 0..6 {
                    rect(s, x - i / 2 - 2, y + i - 1, 5, 4, 1);
                }
            }
        }
    }
    for y in 16..60 {
        for x in 20..310 {
            if m.data[(y * 320 + x) as usize] > 0 {
                let warm = x > 145;
                for k in 1..5 {
                    s.put(x - k / 2, y + k, if warm { 12 } else { 3 });
                }
                let hi = m.data[((y - 1) * 320 + x) as usize] == 0;
                let col = if hi {
                    10
                } else if warm {
                    match y {
                        0..=26 => 7,
                        27..=34 => 6,
                        35..=38 => 5,
                        39..=42 => 11,
                        43..=49 => 5,
                        _ => 6,
                    }
                } else {
                    match y {
                        0..=29 => 10,
                        30..=36 => 13,
                        37..=40 => 9,
                        41..=47 => 8,
                        _ => 13,
                    }
                };
                s.put(x, y, col);
            }
        }
    }
    for k in 0..3 {
        rect(s, 7, 30 + k * 7, 24 - 2 * k, 3, if k == 0 { 10 } else { 8 });
        rect(
            s,
            289,
            30 + k * 7,
            25 - 3 * k,
            3,
            if k == 0 { 7 } else { 5 },
        );
    }
    for (x, y) in [(77, 19), (191, 27), (233, 34)] {
        rect(s, x - 7, y, 15, 1, 10);
        rect(s, x, y - 5, 1, 11, 10);
        rect(s, x - 1, y - 1, 3, 3, 10);
    }
}
fn hero(s: &mut Sheet) {
    // Silhouette arrière, nacelles, prises d'air et tuyères.
    for sign in [-1, 1] {
        let mut wing = |c, p: &[(i32, i32)]| {
            s.poly(
                &p.iter()
                    .map(|&(x, y)| (160 + x * sign, y))
                    .collect::<Vec<_>>(),
                c,
            )
        };
        wing(
            1,
            &[
                (0, 100),
                (17, 104),
                (43, 122),
                (81, 125),
                (104, 113),
                (95, 146),
                (49, 147),
                (39, 157),
                (0, 164),
                (-1, 164),
            ],
        );
        wing(
            12,
            &[
                (0, 114),
                (30, 115),
                (43, 127),
                (89, 129),
                (89, 140),
                (22, 151),
                (0, 156),
                (-1, 154),
            ],
        );
        wing(
            11,
            &[
                (16, 114),
                (42, 123),
                (83, 126),
                (101, 116),
                (94, 133),
                (45, 140),
                (20, 131),
            ],
        );
        wing(
            5,
            &[
                (27, 117),
                (42, 122),
                (84, 126),
                (100, 116),
                (86, 130),
                (44, 126),
            ],
        );
        wing(10, &[(47, 123), (82, 126), (94, 121), (83, 128)]);
        wing(3, &[(75, 133), (92, 136), (86, 146), (67, 144)]);
        wing(
            1,
            &[
                (81, 131),
                (94, 108),
                (102, 100),
                (106, 127),
                (98, 153),
                (96, 131),
            ],
        );
        wing(
            11,
            &[
                (81, 129),
                (94, 108),
                (101, 102),
                (105, 123),
                (99, 146),
                (97, 125),
            ],
        );
        wing(5, &[(84, 126), (95, 107), (101, 102), (99, 111)]);
        wing(2, &[(87, 126), (96, 115), (96, 126)]);
        wing(
            1,
            &[
                (0, 99),
                (13, 100),
                (38, 120),
                (51, 146),
                (29, 154),
                (0, 155),
                (-1, 155),
            ],
        );
        wing(
            11,
            &[
                (-1, 103),
                (13, 103),
                (34, 117),
                (47, 142),
                (19, 151),
                (-1, 151),
            ],
        );
        wing(
            5,
            &[
                (-1, 103),
                (13, 103),
                (35, 118),
                (44, 134),
                (31, 128),
                (0, 109),
            ],
        );
        wing(6, &[(12, 103), (32, 116), (46, 140), (31, 120)]);
        wing(1, &[(-1, 106), (12, 106), (27, 122), (-1, 122)]);
        wing(9, &[(-1, 107), (11, 107), (19, 115), (-1, 111)]);
        wing(8, &[(-1, 106), (12, 106), (14, 109), (-1, 108)]);
        wing(12, &[(-1, 142), (42, 138), (29, 151), (-1, 158)]);
        wing(1, &[(7, 131), (37, 128), (42, 141), (6, 145)]);
        wing(9, &[(10, 133), (35, 131), (37, 139), (9, 142)]);
        wing(8, &[(13, 134), (34, 132), (35, 139), (51, 169), (25, 169)]);
        wing(13, &[(15, 134), (32, 133), (32, 137), (42, 166), (28, 166)]);
        wing(10, &[(15, 134), (32, 133), (33, 137), (19, 139)]);
        wing(10, &[(19, 137), (30, 137), (35, 156)]);
        wing(7, &[(0, 124), (9, 128), (0, 130), (-1, 127)]);
    }
}
fn splash(scores: bool, with_logo: bool) -> Sheet {
    let mut s = Sheet::new(320, 224, 1);
    for y in 0..168 {
        for x in 0..320 {
            let c = match y {
                0..=27 => 1,
                28..=49 => 2,
                50..=67 => 3,
                68..=78 => 4,
                79..=87 => 12,
                88..=106 => 5,
                _ => 2,
            };
            s.put(x, y, c);
            if y < 86 && (x * 147 + y * 719 + x * y * 459) % 241 == 19 {
                s.put(x, y, 13);
            }
            if (x - 160) * (x - 160) + (y - 95) * (y - 95) < 28 * 28 && (y < 88 || y % 4 != 0) {
                s.put(x, y, if y < 80 { 10 } else { 7 });
            }
        }
    }
    for side in [-1, 1] {
        for j in 0..27 {
            let x = 160 + side * (42 + 5 * j);
            let h = 8 + ((j * 71 + j * j * 13 + side * 2) % 17) + j / 2;
            rect(&mut s, x, 111 - h, 6, h, 3);
            rect(&mut s, x + 1, 108 - h, 2, h, 3);
            rect(&mut s, x, 111 - h, 6, 1, 5);
            for k in 0..h / 4 {
                rect(
                    &mut s,
                    x + 2,
                    114 - h + k * 4,
                    2,
                    1,
                    if j % 3 == 0 { 8 } else { 7 },
                );
            }
        }
        let mut poly = |c, p: &[(i32, i32)]| {
            s.poly(
                &p.iter()
                    .map(|&(x, y)| (160 + x * side, y))
                    .collect::<Vec<_>>(),
                c,
            )
        };
        poly(
            1,
            &[
                (0, 103),
                (43, 101),
                (75, 96),
                (115, 90),
                (161, 72),
                (161, 170),
                (0, 170),
            ],
        );
        poly(4, &[(34, 102), (103, 93), (161, 76), (161, 85)]);
        poly(8, &[(34, 102), (161, 87), (161, 90)]);
        poly(3, &[(15, 103), (161, 97), (161, 156), (101, 149)]);
        poly(9, &[(34, 103), (161, 100), (161, 106)]);
        poly(4, &[(37, 104), (161, 116), (161, 123)]);
        poly(14, &[(12, 105), (161, 149), (161, 170), (132, 170)]);
        poly(5, &[(38, 114), (161, 164), (161, 170)]);
        poly(3, &[(0, 102), (15, 105), (115, 170), (0, 170)]);
        poly(13, &[(15, 105), (124, 170), (114, 170)]);
        poly(9, &[(2, 105), (85, 170), (74, 170)]);
    }
    if !scores {
        if with_logo {
            logo(&mut s);
        }
        hero(&mut s);
        rect(&mut s, 58, 4, 202, 10, 1);
        center(&mut s, 5, "I R 6 8     /     N E O   G E O", 13, 6);
        rect(&mut s, 0, 169, 320, 55, 1);
        rect(&mut s, 0, 168, 320, 1, 8);
        for k in 0..3 {
            rect(&mut s, 27 + k * 7, 184 - k * 2, 4, 5 + 4 * k, 8);
            rect(&mut s, 289 - k * 7, 184 - k * 2, 4, 5 + 4 * k, 8);
        }
        center(&mut s, 183, "START  STATIONS    A  NONSTOP", 7, 7);
        center(&mut s, 202, "B  RECORDS     D  PRACTICE", 13, 8);
        rect(&mut s, 24, 217, 272, 1, 3);
    } else {
        rect(&mut s, 24, 19, 272, 190, 1);
        rect(&mut s, 24, 19, 272, 2, 8);
        rect(&mut s, 24, 207, 272, 2, 5);
        center(&mut s, 32, "I O N   R I F T", 8, 8);
        center(&mut s, 45, "RACE RECORDS", 10, 10);
        rect(&mut s, 34, 59, 252, 14, 3);
        caption(&mut s, 44, 62, "NO", 13, 6);
        caption(&mut s, 86, 62, "PILOT", 13, 6);
        caption(&mut s, 156, 62, "POINTS", 13, 6);
        caption(&mut s, 221, 62, "SECTOR", 13, 6);
        for i in 0..5 {
            let y = 80 + i * 16;
            caption(
                &mut s,
                44,
                y,
                &format!("0{}", i + 1),
                if i == 0 { 7 } else { 13 },
                7,
            );
            rect(&mut s, 36, y + 11, 248, 1, 2);
        }
        rect(&mut s, 36, 164, 248, 1, 8);
    }
    assert!(s.data.iter().all(|&v| v > 0 && v < 16));
    s
}
fn station() -> Sheet {
    let mut s = splash(false, false);
    rect(&mut s, 0, 0, 320, 93, 1);
    rect(&mut s, 0, 92, 320, 1, 8);
    rect(&mut s, 0, 169, 320, 55, 1);
    rect(&mut s, 24, 10, 272, 2, 8);
    rect(&mut s, 24, 78, 272, 1, 3);
    center(&mut s, 180, "RESUMING", 13, 9);
    for k in 0..3 {
        rect(&mut s, 45 + k * 6, 181 - k, 3, 4 + 2 * k, 8);
        rect(&mut s, 272 - k * 6, 181 - k, 3, 4 + 2 * k, 8);
    }
    s
}
pub fn emit(f: &mut [u8]) {
    for (k, page) in [splash(false, true), splash(true, false), station()]
        .iter()
        .enumerate()
    {
        for col in 0..40 {
            for row in 0..28 {
                let a = (512 + k * 1120 + col * 28 + row) * 32;
                let im =
                    std::array::from_fn(|i| page.data[(row * 8 + i / 8) * 320 + col * 8 + i % 8]);
                f[a..a + 32].copy_from_slice(&fix(&im).unwrap());
            }
        }
    }
}
