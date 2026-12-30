//! Configuration de la ROM. Positions absolues indépendantes des changements de secteur.
use ir68_checkpoint::Gate;
#[cfg(not(target_arch = "m68k"))]
pub const FINISH: u16 = 16384;
pub const BASE: Gate = Gate {
    metres: 4096,
    warning_m: 420,
    seconds: 11,
    points: 75,
    repair: 2,
    charges: 1,
    hold_ticks: 144,
    flash_ticks: 94,
    voice: 2,
};
#[cfg(not(alternate_gates))]
pub static GATES: [Gate; 3] = [
    BASE,
    Gate {
        metres: 8192,
        voice: 3,
        ..BASE
    },
    Gate {
        metres: 12288,
        voice: 4,
        ..BASE
    },
];
// Ce profil d'essai met deux postes dans le premier secteur et un en plein air.
#[cfg(alternate_gates)]
pub static GATES: [Gate; 4] = [
    Gate {
        metres: 1930,
        points: 40,
        seconds: 6,
        charges: 0,
        repair: 1,
        voice: 6,
        ..BASE
    },
    Gate {
        metres: 3570,
        points: 35,
        seconds: 5,
        repair: 1,
        voice: 1,
        ..BASE
    },
    Gate {
        metres: 8050,
        warning_m: 320,
        seconds: 13,
        points: 85,
        voice: 1,
        ..BASE
    },
    Gate {
        metres: 12420,
        warning_m: 300,
        seconds: 9,
        points: 65,
        voice: 0,
        ..BASE
    },
];
