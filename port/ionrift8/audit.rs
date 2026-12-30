//! Analyse des images RGB de l'émulateur, avant compression.
use std::{
    fs::{read_to_string, File},
    io::Read,
};
fn course(path: &str, version: u16) {
    let events = read_to_string(format!("{path}/aes-win-traffic.csv")).unwrap();
    let mut raw = File::open(format!("{path}/live.rgb")).unwrap();
    let mut prev = vec![0; 320 * 224 * 3];
    let mut now = prev.clone();
    let mut frame = 4;
    let mut ticks = 0;
    let mut changed = 0;
    let mut last = 0;
    for event in events.lines().skip(1) {
        let v: Vec<usize> = event.split(';').map(|s| s.parse().unwrap()).collect();
        // La capture t projette l'état du tick précédent. La première image stockée est t=4.
        let n = v[0] + 1;
        if ticks > 0 {
            assert_eq!(v[2], last + 1);
        }
        last = v[2];
        while frame <= n {
            raw.read_exact(&mut now).unwrap();
            frame += 1;
        }
        let diff = if ticks == 0 {
            0
        } else {
            now[..320 * 192 * 3]
                .chunks_exact(3)
                .zip(prev.chunks_exact(3))
                .filter(|(x, y)| x != y)
                .count()
        };
        if diff > 0 {
            changed += 1;
        }
        println!("{version};{};{};{diff}", v[0], v[2]);
        ticks += 1;
        std::mem::swap(&mut now, &mut prev);
    }
    eprintln!("Ion Rift {version} • {ticks} images de course, {changed} transitions différentes sur {}, hors HUD",ticks-1);
    assert_eq!(ticks - 1, changed);
}
fn main() {
    println!("version;tick;presentation;pixels_changes");
    course("../ionrift7", 7);
    course(".", 8);
}
