//! Les tables ne contiennent ni projection écran ni trajectoire enregistrée.
use super::{junction, settings::*};
use ir68_guide::Priority;
pub fn build() -> String {
    assert!(MIN_Z >= 32 && MIN_Z < PLAYER_Z && MAX_Z > PLAYER_Z && MAX_Z < 1024);
    assert!(TRACK_LANES.iter().all(|n| (-16..=16).contains(n)));
    assert!(DRIVERS.iter().all(|d| d.valid()));
    let tracks = LANES;
    let sign = [1i16, -1];
    let choice: [[u16; 129]; 2] = std::array::from_fn(|i| {
        std::array::from_fn(|k| tracks[i].steering.lane((k as i16 - 64) * sign[i]) as u16)
    });
    let bands: [u16; 256] = std::array::from_fn(|i| {
        let p = i as u16 * 32;
        // La surface est déterminée à la position du mobile, et non à celle du joueur.
        let open =
            ir68_portal::smooth(p as i32, junction::EXIT as i32 - 320, junction::EXIT as i32).min(
                256 - ir68_portal::smooth(
                    p as i32,
                    junction::ENTRY as i32,
                    junction::ENTRY as i32 + 320,
                ),
            );
        ((open + 8) >> 4) as u16
    });
    let mut guides = Vec::<[i16; 4]>::new();
    for (i, s) in tracks.iter().enumerate() {
        for open in 0..=16 {
            for lane in 0..=64 {
                let pose = TUBE.sample(lane * sign[i], open * 16, s.height, s.bank_q8);
                let tilt = (pose.lean.abs() * 7 + 32) >> 6;
                let tie = match s.priority {
                    Priority::Behind => 0,
                    Priority::ByDepth => PLAYER_Z,
                    Priority::Ahead => 1024,
                };
                guides.push([pose.x, pose.y, tilt, tie as i16]);
            }
        }
    }
    let targets: Vec<[i16; 4]> = (0..=16)
        .flat_map(|open| {
            (-16..=16).map(move |a| {
                let p = TUBE.sample(a * 4, open * 16, TARGET_HEIGHT, TARGET_BANK);
                let turn = p.lean.signum() * ((p.lean.abs() + 4) >> 3) * 2;
                [p.x, p.y, turn, 0]
            })
        })
        .collect();
    println!(
        "Guidage : {} poses, {} cibles, 4 profils",
        guides.len(),
        targets.len()
    );
    format!("static CHOICE:[[u16;129];2]={choice:?};\nstatic BANDS:[u16;256]={bands:?};\nstatic GUIDES:[[i16;4];2210]={guides:?};\nstatic TARGETS:[[i16;4];561]={targets:?};\n")
}
