//! Toutes les coordonnées sont en unités du tube, les projections en pixels.
use super::{project_many, ring, road, tube, Sheet, View, P};
use ir68_portal::{smooth, Span};
pub const EXIT: u16 = 5760;
pub const ENTRY: u16 = 7808;
pub const VISIBLE: u16 = 1152;
pub fn easing(p: u16) -> i32 {
    smooth(p as i32, 4870, 5570).min(256 - smooth(p as i32, 7620, 8096))
}
pub fn lip(p: u16, z: u16) -> i32 {
    let w = i32::from(p) + i32::from(z);
    let distance = (w - EXIT as i32).abs().min((w - ENTRY as i32).abs());
    256 - smooth(distance, 0, 290)
}
/// Plancher commun à la dernière facette du tube, à son seuil et à la voie.
pub fn floor(p: u16, z: u16) -> i32 {
    let mix = easing(p).max(lip(p, z));
    29 * 512 + (((z as i32 - 96).clamp(0, 128) * 28 * (256 - mix)) >> 8)
}
/// Coordonnées des deux bords. Même plan de coupe pour les deux parties de la route.
pub fn lane(v: View, p: u16, z: u16) -> [P; 2] {
    let [cx, cy] = v.axis(z);
    let turn = v.yaw as i32;
    let t = (384 - z as i32).max(0);
    let taper = (244 - z as i32).clamp(38, 180);
    let mix = easing(p).max(lip(p, z));
    let half = (34 * 512 - (turn.abs() * t / 4)) * taper / 180;
    let half = (half * (256 - mix) + 34 * 512 * mix) >> 8;
    let x = cx + turn * t * t / 560 * (256 - lip(p, z)) / 256;
    let y = cy - floor(p, z);
    let mut out = [0; 2];
    let d = (z as i32) << 9;
    assert!(project_many::<160, 100>(
        &[[x - half, y, d], [x + half, y, d]],
        &mut out
    ));
    out.map(|v| ((v >> 16) as i16 as i32, v as i16 as i32))
}
fn marker(v: View, p: u16, z: u16, side: usize, offset: i32, height: i32) -> P {
    let (x, y) = lane(v, p, z)[side];
    let dir = if side == 0 { -1 } else { 1 };
    (
        x + dir * 256 * offset / z as i32,
        y - 256 * height / z as i32,
    )
}
fn pavement(im: &mut Sheet, v: View, p: u16, span: Span) {
    let mut z = span.far;
    while z > span.near {
        let end = z;
        let world = p as i32 + end as i32 - 1;
        let pitch = if end < 224 { 8 } else { 24 };
        let next = span.next(z, pitch).unwrap();
        z = next.max(end.saturating_sub((world % 64) as u16 + 1));
        let [a, b] = lane(v, p, z);
        let [c, d] = lane(v, p, end);
        let pad =
            (world - EXIT as i32) > 110 && (ENTRY as i32 - world) > 100 && world / 128 % 4 == 0;
        im.poly(&[a, b, d, c], if pad { 13 } else { 14 });
        for side in [0, 1] {
            let u = |z, offset, height| marker(v, p, z, side, offset, height);
            let mut strip = |bottom: (i32, i32), top: (i32, i32), colour| {
                im.poly(
                    &[
                        u(z, bottom.0, bottom.1),
                        u(z, top.0, top.1),
                        u(end, top.0, top.1),
                        u(end, bottom.0, bottom.1),
                    ],
                    colour,
                );
            };
            strip((0, 0), (6, 0), 10);
            strip((-2, 0), (0, 0), if world / 64 % 2 == 0 { 12 } else { 9 });
            strip((3, 0), (3, 3), if world / 64 % 2 == 0 { 9 } else { 8 });
            strip((3, 3), (4, 3), 12);
            if world / 64 % 2 == 0 {
                strip((3, 1), (3, 2), 7);
            }
            if pad {
                strip((-7, 0), (-5, 0), 12);
            }
        }
    }
}
pub fn outside(v: View, p: u16) -> Sheet {
    let mut im = Sheet::new(320, 192, 1);
    for y in 96..192 {
        for x in 0..320 {
            let depth = 4864 / (y - 99).max(1);
            let pattern = ((x - 160) * depth / 256 + p as i32 + depth) / 26;
            let c = if y < 100 {
                1
            } else if y < 105 {
                2
            } else if pattern & 3 == 0 {
                3
            } else {
                4
            };
            im.put(x, y, c);
        }
    }
    let span = Span::new(24, 1920).unwrap();
    let from = span.split(p as u32, EXIT as u32).after;
    if let Some(outer) = from.and_then(|s| s.split(p as u32, ENTRY as u32).before) {
        pavement(&mut im, v, p, outer);
        // Balises enracinées à des positions fixes, avec deux longueurs de glissières.
        for j in (0..15).rev() {
            let pos = EXIT + 100 + j * 128;
            if pos < p + 28 || pos > p + 1100 {
                continue;
            }
            let z = pos - p;
            for side in [0, 1] {
                let dir = if side == 0 { -1 } else { 1 };
                let (x, y) = marker(v, p, z, side, 5, 0);
                let r = (256 / z as i32).max(1);
                let h = (256 * 10 / z as i32).max(2);
                let s = x + dir * r;
                im.poly(&[(x, y), (s, y), (s, y - h), (x, y - h)], 9);
                im.poly(
                    &[
                        (x - r, y - h),
                        (x + 2 * r, y - h),
                        (x + 2 * r, y - h + 2 * r),
                        (x - r, y - h + 2 * r),
                    ],
                    if j % 3 == 0 { 13 } else { 7 },
                );
            }
        }
    }
    super::viaduct::shade(&mut im, v, p);
    let mut low = Sheet::new(320, 96, 0);
    low.data.copy_from_slice(&im.data[96 * 320..]);
    low
}
/// L'anneau est coplanaire à la bouche. Il ne recouvre pas le sol.
fn collar(im: &mut Sheet, v: View, p: u16, z: u16, enter: bool) {
    let rim = ring(v, p, z);
    let edges = lane(v, p, z);
    assert_eq!(edges[0].1, rim[0].1);
    assert_eq!(edges[1].1, rim[0].1);
    let [x, y] = v.axis(z);
    let center = (160 + x / (2 * z as i32), 100 - y / (2 * z as i32));
    let inset = |i: usize, t: i32| {
        let (u, w) = rim[i];
        (
            center.0 + (u - center.0) * t / 64,
            if i == 5 || i == 27 {
                rim[0].1
            } else {
                center.1 + (w - center.1) * t / 64
            },
        )
    };
    for j in 5..27 {
        let k = j + 1;
        let mut band =
            |lo, hi, c| im.poly(&[inset(j, lo), inset(k, lo), inset(k, hi), inset(j, hi)], c);
        if enter {
            band(64, 74, 1);
            band(65, 73, if j & 2 == 0 { 13 } else { 2 });
            band(73, 74, 11);
        } else {
            band(54, 65, 1);
            band(55, 63, if j & 2 == 0 { 13 } else { 2 });
            band(54, 55, 15);
        }
    }
}
/// Massif à facettes et murs de soutènement. L'origine est le seuil projeté.
/// Les contreforts prolongent la base du col, y compris au-delà du plan lointain.
fn approach(im: &mut Sheet, v: View, p: u16) {
    let z = ENTRY - p;
    let [x, _] = v.axis(z);
    let base = lane(v, p, z)[0].1;
    let loc = |u: i32, h: i32| {
        (
            160 + (x + 512 * u) / (2 * z as i32),
            base - h * 256 / z as i32,
        )
    };
    let mut rock = |poly: &[(i32, i32)], color| {
        im.poly(
            &poly.iter().map(|&(u, h)| loc(u, h)).collect::<Vec<_>>(),
            color,
        );
    };
    // La ligne de crête est volontairement irrégulière. Les facettes
    // partagent les mêmes sommets, sans bord de ciel entre deux triangles.
    let ridge = [
        (-232, 0),
        (-196, 23),
        (-168, 34),
        (-145, 66),
        (-121, 71),
        (-86, 108),
        (-53, 115),
        (-37, 134),
        (-9, 130),
        (23, 109),
        (55, 112),
        (80, 88),
        (104, 81),
        (132, 49),
        (168, 40),
        (193, 16),
        (220, 0),
    ];
    let light = [10, 9, 11, 8, 10, 9, 12, 10, 8, 9, 7, 9, 8, 7, 9, 8];
    for (i, pair) in ridge.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        let foot = (a.0 * 3 / 4, 0);
        rock(&[a, b, foot], light[i]);
        rock(
            &[foot, b, (b.0 * 3 / 4, 0)],
            light[i].saturating_sub(1).max(7),
        );
    }
    for s in [-1, 1] {
        rock(&[(50 * s, 0), (66 * s, 64), (84 * s, 46), (110 * s, 0)], 7);
        rock(
            &[(64 * s, 0), (73 * s, 48), (94 * s, 0)],
            if s < 0 { 10 } else { 8 },
        );
        rock(&[(70 * s, 0), (78 * s, 29), (87 * s, 0)], 9);
        rock(&[(79 * s, 0), (87 * s, 9), (130 * s, 0)], 8);
    }
    // Bandeau externe en retrait du parement et repères des deux côtés.
    rock(
        &[(-87, 0), (-69, 64), (-40, 95), (35, 98), (69, 68), (85, 0)],
        1,
    );
    rock(
        &[(-84, 0), (-67, 63), (-40, 92), (34, 95), (67, 67), (82, 0)],
        8,
    );
    for s in [-1, 1] {
        rock(&[(60 * s, 0), (71 * s, 44), (79 * s, 0)], 7);
        rock(&[(70 * s, 8), (72 * s, 23), (74 * s, 8)], 15);
    }
    im.poly(&ring(v, p, z), 1);
    if z < 1920 {
        tube(im, v, p, z, 1920);
    }
    collar(im, v, p, z, true);
    if z < 1920 {
        road(im, v, p, z, 1920);
    }
}
pub fn shell(v: View, p: u16) -> Sheet {
    let mut top = Sheet::new(320, 192, 0);
    let all = Span::new(24, 1920).unwrap();
    if p + VISIBLE >= EXIT && p + 24 < ENTRY {
        approach(&mut top, v, p);
        super::viaduct::fixtures(&mut top, v, p);
    }
    if p < EXIT {
        if let Some(inside) = all.split(p as u32, EXIT as u32).before {
            if inside.far > VISIBLE {
                top.data.fill(1);
            }
            tube(&mut top, v, p, inside.near, inside.far);
            if inside.far <= VISIBLE {
                collar(&mut top, v, p, inside.far, false);
            }
            road(&mut top, v, p, inside.near, inside.far);
        }
    } else if p + 24 >= ENTRY {
        let inside = all.split(p as u32, ENTRY as u32).after.unwrap();
        top.poly(&ring(v, p, inside.near), 1);
        tube(&mut top, v, p, inside.near, inside.far);
        road(&mut top, v, p, inside.near, inside.far);
    }
    top
}
