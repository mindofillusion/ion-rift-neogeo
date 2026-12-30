//! Extension du pilote son 07. Une boîte prioritaire F801 pour les voix,
//! F800 et le PSG restent disponibles pour le tir et les impacts.
use audio68::score::{adpcm, Codec};
use std::fs;
fn patch(m: &mut [u8], at: usize, old: [u8; 3], op: u8, target: usize) {
    assert_eq!(&m[at..at + 3], &old);
    m[at..at + 3].copy_from_slice(&[op, target as u8, (target >> 8) as u8]);
}
fn main() {
    let mut m = include_bytes!("sfx.bin").to_vec();
    let mut v = Vec::new();
    let mut pc = m.len();
    patch(&mut m, 0x73, [0x32, 0, 0xf8], 0xc3, pc);
    m.extend([
        0xfe, 0x40, 0x38, 6, 0x32, 1, 0xf8, 0xc3, 0x76, 0, 0x32, 0, 0xf8, 0xc3, 0x76, 0,
    ]);
    pc = m.len();
    patch(&mut m, 0x9e, [0x32, 0, 0xf8], 0xcd, pc);
    m.extend([0x32, 0, 0xf8, 0x32, 1, 0xf8, 0xc9]);
    let ym = m.len();
    m.extend([
        0xdb, 4, 7, 0x38, 0xfb, 0x78, 0xd3, 6, 0, 0, 0, 0, 0, 0, 0x79, 0xd3, 7, 0xc9,
    ]);
    pc = m.len();
    patch(&mut m, 0xb4, [0x3a, 0, 0xf8], 0xcd, pc);
    m.extend([
        0x3a, 1, 0xf8, 0xb7, 0x20, 4, 0x3a, 0, 0xf8, 0xc9, 0x5f, 0xaf, 0x32, 1, 0xf8, 0x7b,
    ]);
    let table = m.len();
    for i in 1..=6 {
        m.extend([0xfe, 0x40 + i, 0, 0, 0]);
    }
    m.extend([0xaf, 0xc9]);
    for i in 0..6 {
        let raw = fs::read(format!("../../port/ionrift8/cue{}.pcm", i + 1)).unwrap();
        let data: Vec<_> = raw
            .chunks_exact(2)
            .map(|p| i16::from_le_bytes([p[0], p[1]]) as i32)
            .collect();
        let peak = data.iter().map(|x| x.abs()).max().unwrap();
        let mut pcm: Vec<i16> = (0..1560)
            .map(|n| {
                let f = n as f64;
                (11000.
                    * (f * 0.31 + f * f * 0.00006).sin()
                    * (std::f64::consts::PI * f / 1560.).sin()) as i16
            })
            .collect();
        pcm.resize(2450, 0);
        pcm.extend(data.iter().map(|x| (x * 26700 / peak) as i16));
        let a = v.len() / 256;
        v.extend(adpcm(&pcm, Codec::A));
        let b = v.len() / 256 - 1;
        assert!(b < 4096 && v.len() % 256 == 0);
        pc = m.len();
        patch(&mut m, table + i * 5 + 2, [0; 3], 0xca, pc);
        for (reg, n) in [
            (0, 0x81),
            (1, 63),
            (8, 0xdf),
            (16, a),
            (24, a >> 8),
            (32, b),
            (40, b >> 8),
            (0, 1),
        ] {
            m.extend([1, n as u8, reg, 0xcd, ym as u8, (ym >> 8) as u8]);
        }
        m.extend([0xaf, 0xc9]);
    }
    fs::write("m1.bin", m).unwrap();
    fs::write("v1.bin", v).unwrap();
}
