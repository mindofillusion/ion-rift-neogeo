//! Panoramas continus dans un plan de sprites indépendant de la voie.
use super::{Sheet, P};
pub const SKY:[&str;4]=[
"000000 28467f 416699 6283af 94aac0 f7c485 fff8be ffe6ac be8582 934e4e 643646 c15d35 ec9246 ffbb64 723333 422c39",
"000000 22569b 3072b6 478ece 71b1d6 a9d5e8 fff8d8 f5fcff bcd8ea 7ba0c0 48689a 34486a 537292 e8f7ff 294663 182c41",
"000000 221348 40256b 74387d b34e8c f36f79 ffe7a0 ff9d76 853569 4f2e65 302052 241a45 705397 fda058 58e9fc 120e2c",
"000000 235399 2c6db4 3c84c4 609dd6 96c7dd ffe49b fff8e9 849fb2 587790 385564 496233 ac9243 e5c46e 224a31 132d2b"
];
pub const LAND:[&str;4]=[
"000000 39263a 563039 803e30 a05435 d47f46 f5c36d fcf2c1 664039 443139 545060 9b9ba0 e9ddcb 00b8b2 b5997e 155666",
"000000 152c49 233b57 4a6478 688e9d 9fb8c8 c5dce1 fdfbfa 3b5565 1d2b3c 486080 89acc8 f0fcff 21b9dc b5997e 146591",
"000000 140d31 281544 392661 47367b 77589d c965b5 ffb055 271b43 1c1028 44367a a082b9 88f5fc 08ada9 b5997e 144579",
"000000 0d3025 285233 47672b 6e8139 97a147 d3bf69 ffeec5 395044 283331 4d6460 87998b d0cab3 00a6a1 b5997e 105959"
];
fn rnd(k: i32) -> i32 {
    let mut x = (k as u32).wrapping_mul(2654435761);
    x ^= x >> 13;
    x = x.wrapping_mul(2246822519);
    ((x ^ (x >> 16)) & 255) as i32
}
fn block(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for v in y.max(0)..(y + h).min(s.h) {
        for u in x.max(0)..(x + w).min(s.w) {
            s.put(u, v, c);
        }
    }
}
fn peak(s: &mut Sheet, x: i32, y: i32, w: i32, b: i32, light: u8, shade: u8, snow: bool) {
    let apex = (x, y);
    let heel = (x - w / 4, b);
    s.poly(&[(x - w, b), apex, heel], light);
    s.poly(&[heel, apex, (x + w, b)], shade);
    s.poly(
        &[
            apex,
            (x + w / 4, y + (b - y) / 2),
            (x + w * 3 / 4, b),
            (x + w / 4, b),
        ],
        if snow { 10 } else { shade },
    );
    if snow {
        let d = (b - y) / 3;
        s.poly(
            &[
                (x - w / 3, y + d),
                apex,
                (x + w / 3, y + d),
                (x + w / 8, y + d * 2 / 3),
                (x + w / 10, y + d),
                (x - 2, y + d / 2),
                (x - 5, y + d),
            ],
            13,
        );
        s.poly(&[apex, (x + w / 3, y + d), (x + w / 8, y + d * 2 / 3)], 8);
    }
}
fn mesa(s: &mut Sheet, x: i32, y: i32, w: i32) {
    let b = 96;
    let top = y + 5;
    let h = b - y;
    s.poly(
        &[
            (x - w, b),
            (x - w / 2, y + h / 2),
            (x - w / 3, top),
            (x + w / 3, top),
            (x + w / 2, y + h / 2),
            (x + w, b),
        ],
        11,
    );
    s.poly(
        &[
            (x - w, b),
            (x - w / 2, y + h / 2),
            (x - w / 3, top),
            (x, top),
            (x - 3, y + h / 2),
            (x - 13, b),
        ],
        12,
    );
    s.poly(
        &[
            (x - w / 3, top),
            (x - w / 4, y),
            (x + w / 5, y),
            (x + w / 3, top),
        ],
        13,
    );
    for j in -2..=2 {
        let a = x + j * w / 8;
        let f = (a + j * 3, top + h / 3);
        s.poly(&[(a, top), f, (a - 3, b)], if j <= 0 { 11 } else { 14 });
    }
    s.poly(
        &[
            (x - w, b),
            (x - w / 2, y + h / 2),
            (x - 4, y + h * 3 / 4),
            (x + w / 2, y + h / 2),
            (x + w, b),
        ],
        14,
    );
}
/// Les cinq plans sont complets avant découpage en tuiles.
fn layers(k: usize) -> [Sheet; 5] {
    let mut s = Sheet::new(448, 96, 1);
    for (y, c) in [(16, 2), (34, 3), (49, 4), (62, 5)] {
        block(&mut s, 0, y, 448, 96 - y, c);
    }
    let sun: [P; 4] = [(270, 39), (130, 32), (267, 47), (148, 39)];
    let (a, b) = sun[k];
    let radius = if k == 2 { 22 } else { 13 };
    for v in -radius..=radius {
        for u in -radius..=radius {
            if u * u + v * v <= radius * radius && (k != 2 || v < 4 || v % 5 != 0) {
                s.put(a + u, b + v, 6);
            }
        }
    }
    if k == 2 {
        for i in 0..94 {
            s.put(rnd(i + 3) * 2 - 20, rnd(i + 11) / 8, 7);
        }
    }
    let sky = s;
    let mut clouds = Vec::new();
    for band in 0..2 {
        let mut s = Sheet::new(448, 96, 0);
        for i in 0..9 {
            let x = i * 57 - 20 + 26 * band;
            let y = 9 + rnd(i * 77 + band * 11) / 15 + band * 25;
            let w = 14 + rnd(i + 76 + band) / 9;
            if k == 2 {
                block(&mut s, x, y, w, 1, if band == 0 { 3 } else { 5 });
                block(
                    &mut s,
                    x + 7,
                    y - 2,
                    w / 2,
                    1,
                    if band == 0 { 3 } else { 5 },
                );
                continue;
            }
            for j in 0..5 {
                let u = x + j * w / 7;
                let h = 1 + rnd(i * 7 + j) / 43;
                s.poly(
                    &[
                        (u - w / 3, y),
                        (u, y - h),
                        (u + w / 3, y - h),
                        (u + w / 2, y),
                    ],
                    if j < 3 { 8 } else { 7 },
                );
            }
            block(&mut s, x - 16, y + 1, w, 1, 7);
        }
        clouds.push(s);
    }
    let mut s = Sheet::new(448, 96, 0);
    for pass in 0..2 {
        for i in 0..18 {
            let x = i * 31 - 40;
            let y = 55 + pass * 12 + rnd(i + pass * 7) / 18;
            peak(&mut s, x, y, 60, 96, 8 + pass as u8, 9 + pass as u8, false);
        }
    }
    let ridges = s;
    let mut s = Sheet::new(448, 96, 0);
    match k {
        0 => {
            for (x, y, w) in [
                (45, 43, 56),
                (109, 54, 49),
                (177, 73, 36),
                (310, 64, 47),
                (361, 37, 48),
                (424, 47, 51),
            ] {
                mesa(&mut s, x, y, w);
            }
        }
        1 | 3 => {
            for i in 0..10 {
                let x = i * 54 - 12;
                let y = if k == 1 {
                    32 + rnd(i + 76) / 7
                } else {
                    55 + rnd(i + 123) / 10
                };
                peak(
                    &mut s,
                    x,
                    y,
                    62,
                    96,
                    12,
                    if k == 1 { 11 } else { 14 },
                    k == 1,
                );
                if k == 3 {
                    peak(&mut s, x - 17, y + 14, 35, 96, 13, 11, false);
                }
            }
        }
        _ => {
            for p in 0..3 {
                let mut x = 0;
                let mut j = 8 * p;
                while x < 448 {
                    let w = 8 + rnd(j + 1) / 22;
                    let y = 43 + rnd(j + 24) / 8 + p * 9;
                    let c = [9, 10, 11][p as usize];
                    block(&mut s, x, y, w, 96 - y, c);
                    block(&mut s, x, y, 3, 96 - y, 12);
                    block(&mut s, x + 2, y - 3, w - 6, 3, c);
                    if j % 3 == 0 {
                        block(&mut s, x + 4, y - 15, 1, 13, c);
                        s.put(x + 4, y - 15, 13);
                    }
                    for v in (y + 2..94).step_by(4) {
                        for u in (x + 4..x + w - 1).step_by(3) {
                            if rnd(u * 11 + v) > 140 {
                                block(&mut s, u, v, 2, 1, if j % 3 == 1 { 14 } else { 13 });
                            }
                        }
                    }
                    x += w + 2;
                    j += 1;
                }
            }
        }
    }
    for u in 0..448 {
        let h = if k == 3 || k == 1 {
            2 + rnd(u * 31) / 32
        } else {
            2 + rnd(u) / 90
        };
        block(&mut s, u, 96 - h, 1, h, 15);
    }
    let low = clouds.pop().unwrap();
    [sky, clouds.pop().unwrap(), low, ridges, s]
}

/// Le point médian de chaque plan reste cadré comme dans le panorama monobloc.
pub fn bake(rom: &mut Vec<u8>) {
    let mut map = Vec::new();
    let mut dict = std::collections::HashMap::<[u8; 256], u16>::new();
    let travels = if std::env::var("IR68_FLAT_SKY").as_deref() == Ok("1") {
        [127; 5]
    } else {
        [6, 25, 48, 80, 127]
    };
    for k in 0..4 {
        let layers = layers(k);
        for phase in 0..128 {
            let offsets = travels.map(|travel| {
                ir68_portal::parallax(phase, 127, 128, travel, k == 0 || k == 3).unwrap() as usize
            });
            let mut out = Sheet::new(320, 96, 0);
            for (layer, offset) in layers.iter().zip(offsets) {
                for (line, dst) in layer
                    .data
                    .chunks_exact(448)
                    .zip(out.data.chunks_exact_mut(320))
                {
                    for (to, &from) in dst.iter_mut().zip(&line[offset..offset + 320]) {
                        if from != 0 {
                            *to = from;
                        }
                    }
                }
            }
            assert!(!out.data.contains(&0));
            out.tiles(|tile| {
                let id = *dict.entry(tile).or_insert_with(|| {
                    let i = u16::try_from(rom.len() / 128 - 65536).expect("banc ciel");
                    rom.extend(ir68_3d::tiles::sprite(&tile).unwrap());
                    i
                });
                map.extend(id.to_be_bytes());
            });
        }
        println!("Parallaxe {} : {} tuiles cumulées", k + 1, dict.len());
    }
    assert_eq!(map.len(), 122880);
    std::fs::write("clouds.bin", map).unwrap();
}
