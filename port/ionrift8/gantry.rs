//! Même caméra et même plancher que la piste. La ligne appartient au monde.
use super::{gates::*, junction, Sheet, View};
pub fn validate() {
    ir68_checkpoint::validate(&GATES, FINISH).expect("position ou préavis invalide");
    assert!(GATES.len() <= 99);
    // Un seul portique dans le champ de préparation de 230 m par vue.
    let mut previous = 0;
    for g in &GATES {
        assert!(previous == 0 || g.metres - previous >= 231, "portiques trop proches");
        previous = g.metres;
        assert!(
            g.hold_ticks <= 65000
                && g.seconds <= 99
                && g.points <= 999
                && g.voice <= 6
                && g.charges <= 9
                && g.repair <= 6
        );
    }
    assert!(FINISH - previous >= 231, "station trop proche de l'arrivée");
    assert!(GATES.iter().map(|g| g.points as u32).sum::<u32>() <= 5000);
    assert!(GATES.iter().map(|g| g.charges as u32).sum::<u32>() <= 64);
    assert!(GATES.iter().map(|g| g.seconds as u32).sum::<u32>() <= 64);
}
pub fn draw(im: &mut Sheet, v: View, path: u16, stage: usize) -> bool {
    let world = stage as i32 * 8192 + path as i32;
    let Some((m, z)) = GATES
        .iter()
        .map(|g| g.metres)
        .chain([FINISH])
        .map(|m| (m, m as i32 * 2 - world + 96))
        .find(|&(_, z)| (50..=510).contains(&z))
    else {
        return false;
    };
    for c in &mut im.data {
        if (10..=12).contains(c) {
            *c = 9;
        }
    }
    let lane = |d: i32| junction::lane(v, path, d as u16);
    let [a, b] = lane(z);
    let x = (a.0 + b.0) / 2;
    let y = a.1;
    // Le linteau remonte dans la voûte avant que le pilote passe sous la station.
    let lift = if m == FINISH {
        0
    } else {
        (148 - z).clamp(0, 40)
    };
    let p = |u: i32, h: i32| (x + u * 256 / z, y - h * 256 / z);
    for (n, f, col) in [(-6, 17, 12), (-4, 15, 1)] {
        let [a, b] = lane(z + n);
        let [c, d] = lane(z + f);
        im.poly(&[a, b, d, c], col);
    }
    for j in 0..2 {
        let row = |i: i32, j: i32| {
            let [a, b] = lane(z - 3 + 8 * j);
            (a.0 + (b.0 - a.0) * i / 12, a.1)
        };
        for i in 0..12 {
            im.poly(
                &[row(i, j), row(i + 1, j), row(i + 1, j + 1), row(i, j + 1)],
                if (i + j) % 2 == 0 { 15 } else { 13 },
            );
        }
    }
    let mut bar = |a, b, c, d, col| im.poly(&[p(a, b), p(c, b), p(c, d), p(a, d)], col);
    for u in [-37, 37] {
        bar(u - 4, 0, u + 4, 48 + lift, 1);
        bar(u - 3, 1, u + 3, 47 + lift, 10);
        bar(u - 2, 1, u, 46 + lift, 11);
        for h in [4, 15, 26, 37] {
            bar(u - 6, h, u + 6, h + 6, 1);
            bar(u - 5, h + 2, u + 5, h + 5, if h % 2 == 0 { 13 } else { 12 });
            bar(u - 4, h + 4, u, h + 5, 15);
        }
    }
    bar(-42, 45 + lift, 42, 61 + lift, 1);
    bar(-42, 46 + lift, 42, 47 + lift, 12);
    bar(-40, 59 + lift, 40, 61 + lift, 11);
    for u in [-36, 36] {
        bar(u - 4, 49 + lift, u + 4, 57 + lift, 13);
        bar(u - 2, 51 + lift, u + 2, 55 + lift, 15);
    }
    let name = if m == FINISH { "FINISH" } else { "STATION" };
    let font = include_bytes!("font.bin");
    for (i, c) in name.bytes().enumerate() {
        for u in 0..8 {
            for j in 0..8 {
                let b = font[c as usize * 32 + [16, 24, 0, 8][u / 2] + j];
                if (b >> (4 * (u & 1))) & 15 != 1 {
                    continue;
                }
                let (x, y) = p(
                    8 * i as i32 - 4 * name.len() as i32 + u as i32,
                    56 + lift - j as i32,
                );
                for dx in 0..(256 + z - 1) / z {
                    for dy in 0..(256 + z - 1) / z {
                        im.put(x + dx, y + dy, 15);
                    }
                }
            }
        }
    }
    true
}
