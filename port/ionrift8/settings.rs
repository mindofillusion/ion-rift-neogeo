#![allow(dead_code)]
//! Les préférences du jeu se limitent à ce fichier. Unités spatiales de 0,5 m.
use ir68_guide::{Priority, Steering, Stream, Surface};
pub const TUBE: Surface = Surface {
    rx: 46,
    ry: 43,
    floor: 29,
    half: 31,
};
pub const PLAYER_Z: u16 = 96;
pub const TARGET_HEIGHT: u8 = 5;
pub const TARGET_BANK: u16 = 256;
pub const TARGET_ORDER: Priority = Priority::ByDepth;
pub const MIN_Z: u16 = 37;
pub const MAX_Z: u16 = 885;
pub const LANES: [Stream; 2] = [
    Stream {
        steering: Steering::Yield {
            cruise: 53,
            refuge: 16,
            start: 20,
            end: 55,
        },
        origin: 113,
        speed: 4,
        height: 6,
        bank_q8: 256,
        priority: Priority::ByDepth,
    },
    Stream {
        steering: Steering::Yield {
            cruise: 53,
            refuge: 16,
            start: 20,
            end: 55,
        },
        origin: 367,
        speed: -5,
        height: 6,
        bank_q8: 256,
        priority: Priority::ByDepth,
    },
];

// Les adversaires gris partagent le même choix latéral avec la détection des coups.
// Les objets à collecter gardent leurs propres voies.
use ir68_race::Driver;
// Profils exprimés en unités de piste et en ticks. Les patrouilles se renouvellent par identifiant.
pub const DRIVERS: [Driver; 4] = [
    Driver {
        notice: 360,
        commit: 148,
        clearance: 18,
        dodge: 24,
        stride: 2,
        interval: 2,
    },
    Driver {
        notice: 430,
        commit: 175,
        clearance: 22,
        dodge: 32,
        stride: 2,
        interval: 3,
    },
    Driver {
        notice: 280,
        commit: 132,
        clearance: 14,
        dodge: 12,
        stride: 1,
        interval: 2,
    },
    Driver {
        notice: 385,
        commit: 160,
        clearance: 22,
        dodge: 20,
        stride: 2,
        interval: 2,
    },
];
pub const TRACK_LANES: [i8; 32] = [
    0, 0, -4, -10, 0, -10, 10, 0, 0, 6, 12, 14, 9, 3, -4, -10, -14, -12, -8, 0, 6, 11, 14, 8, 2,
    -6, -12, -8, 0, 6, 12, 6,
];
