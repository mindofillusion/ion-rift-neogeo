#![cfg_attr(target_arch = "m68k", no_std)]
#[cfg(not(target_arch = "m68k"))]
mod sim;
#[inline(always)]
unsafe fn mem(a: usize) -> *mut u8 {
    #[cfg(target_arch = "m68k")]
    {
        a as *mut u8
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        sim::at(a)
    }
}
#[cfg(target_arch = "m68k")]
mod display;
mod front;
mod gates;
mod station;
include!("../../tmp/ionrift8/attrs.rs");
mod pulse;
mod settings;
include!("../../tmp/ionrift8/guide.rs");
#[inline(never)]
fn traffic(d: u32) -> u32 {
    ir68_tube::traffic(d)
}
include!("../../tmp/ionrift8/motion.rs");
use ir68_tube::{roll, scale, View};
// ION RIFT · moteur de course, 1 tick par interruption verticale.
use core::ptr::{read_volatile as rd, write_volatile as wr};
use ir68_3d::projection_batch::project_many;
#[repr(C)]
struct Race {
    mode: u16,
    tick: u16,
    speed: i16,
    x: i16,
    distance: u32,
    time: u16,
    phase: u16,
    level: u16,
    score: u16,
    boost: u16,
    laser: i16,
    pulse: u16,
    charges: u16,
    hit: u16,
    previous: u16,
    dead: u16,
    destroyed: u16,
    collected: u16,
    steer: i16,
    end: u16,
    combo: u16,
    passed: u16,
    moved: u16,
    smooth: u16,
    kills: u16,
    boosts: u16,
    hp: u16,
}
#[inline(always)]
fn reg(a: usize, n: u16) {
    unsafe {
        #[cfg(not(target_arch = "m68k"))]
        if a >= 0x101000 {
            return;
        }
        wr(mem(a) as *mut u16, n)
    }
}
#[inline(always)]
fn cell(x: u16, y: u16, t: u16) {
    reg(0x3c0000, 0x7002 + (x << 5) + y);
    reg(0x3c0002, t);
}
#[inline(always)]
fn text(x: u16, y: u16, p: u16, data: &[u8]) {
    let mut i = 0;
    while i < data.len() {
        cell(x + i as u16, y, p << 12 | data[i] as u16);
        i += 1;
    }
}
#[inline(always)]
fn num(x: u16, y: u16, p: u16, mut n: u16, places: u16) {
    let mut j = 0;
    while j < places {
        let q = ((n as u32 * 52429) >> 19) as u16;
        cell(x + places - 1 - j, y, (p << 12) + 48 + n - q * 10);
        n = q;
        j += 1;
    }
}
#[inline(always)]
fn sound(code: u8) {
    #[cfg(target_arch = "m68k")]
    unsafe {
        wr(0x320000 as *mut u8, code)
    }
}
#[inline(always)]
fn sprite(slot: u16, tile: u16, x: i16, y: i16, bank: u16) {
    // Entrées contiguës du pilote de transfert. Les acteurs occupent 4 bandes,
    // le véhicule 9. Le premier plan est le dernier dans l'ordre des sprites.
    let a = 0x100600 + (slot as usize) * 8;
    reg(a, tile);
    reg(a + 2, (x as u16) << 7);
    reg(
        a + 4,
        if tile == 0 {
            0
        } else {
            ((496 - y) as u16) << 7 | if slot == 7 { 9 } else { 3 }
        },
    );
    reg(a + 6, bank << 8);
}
#[inline(never)]
unsafe fn rival_lane(id: u16, player: i16, z: u16) -> i16 {
    let path = settings::TRACK_LANES[(id & 31) as usize] as i16 * 4;
    let r = &mut *(mem(0x100d00 + ((id & 7) as usize) * 8) as *mut ir68_race::Rival);
    let driver = &settings::DRIVERS[((id ^ (id >> 3)) & 3) as usize];
    let u = driver.step(r, id + 1, path, player, z);
    if u < 0 {
        -((-u + 2) >> 2)
    } else {
        (u + 2) >> 2
    }
}
#[inline(always)]
fn kind(i: u16) -> u16 {
    const OBSTACLE: [u8; 16] = [1, 2, 0, 1, 0, 1, 0, 0, 0, 1, 0, 2, 0, 1, 1, 0];
    if i < 9 {
        1
    } else {
        OBSTACLE[(i & 15) as usize] as u16
    }
}
#[no_mangle]
pub extern "C" fn ir68_init() {
    #[cfg(target_arch = "m68k")]
    unsafe {
        display::init();
    }
    reg(0x100220, 0xffff);
    reg(0x100300, 0);
    front::init();
    #[cfg(target_arch = "m68k")]
    ir68_frame();
}
#[no_mangle]
pub extern "C" fn ir68_frame() {
    unsafe {
        #[cfg(target_arch = "m68k")]
        if rd(0x100230 as *const u16) != 0 {
            display::begin();
        } else {
            reg(0x100230, 1);
        }
        let s = &mut *(mem(0x100300) as *mut Race);
        #[cfg(not(target_arch = "m68k"))]
        let joy = sim::JOY;
        #[cfg(target_arch = "m68k")]
        let joy =
            (!rd(0x100232 as *const u8)) as u16 | (((!rd(0x100233 as *const u8)) as u16 & 1) << 8);
        let edge = joy & !s.previous;
        s.previous = joy;
        if s.mode == 1 && station::pause() {
            return;
        }
        if edge & 64 != 0 {
            s.smooth ^= 1;
        }
        reg(0x10022c, s.smooth ^ 1);
        s.tick += 1;
        if s.mode != 1 && front::input(s, edge) {
            front::play();
            s.mode = 1;
            s.tick = 0;
            s.kills = 0;
            s.boosts = 0;
            s.hp = 6;
            s.distance = 0;
            s.x = 0;
            s.steer = 0;
            s.score = 0;
            s.speed = 0;
            s.time = 20;
            s.phase = 0;
            s.level = 1;
            s.laser = 0;
            s.pulse = 0;
            s.boost = 0;
            s.charges = 2;
            s.dead = 0;
            s.destroyed = 0;
            s.hit = 0;
            s.collected = 0;
            s.combo = 0;
            s.passed = 0;
            if edge & 128 != 0 {
                s.level = 4;
                s.distance = 3 * 262144 + 144 * 1024;
                s.passed = 36;
                s.x = -12;
                s.speed = 664;
                s.dead = 1;
                s.phase = 2600;
            }
            station::reset(s, edge & 256 != 0);
            sound(34);
        }
        if s.end > 0 {
            s.end -= 1;
        }
        if s.mode == 0 {
            s.speed = 0;
            s.distance = 0;
            s.level = 1;
            s.time = 25;
            s.x = 0;
            s.charges = 2;
        }
        if s.mode == 1 {
            let idx = (s.level - 1) as usize * 832 + ir68_motion::phase::<832>(s.distance) as usize;
            let corner = CAMERA.get_unchecked(idx)[0];
            let edge_drag = corner.abs() >= 45 && s.x * corner >= 0;
            let target = if s.hit > 0 {
                245
            } else if s.boost > 0 {
                900
            } else if edge_drag {
                510
            } else if s.x.abs() > 32 {
                649
            } else {
                664
            };
            // Courbe de lancement en deux régimes. Les changements de vitesse
            // restent physiques à 59,1856 Hz, même en présentation divisée par 3.
            const ACC: [i16; 8] = [6, 5, 6, 6, 5, 6, 5, 6];
            const LIMIT: [i16; 8] = [3, 3, 3, 3, 3, 3, 3, 4];
            let index = s.tick as usize & 7;
            let delta = if s.boost > 0 {
                25
            } else if s.speed < 590 {
                ACC[index]
            } else {
                LIMIT[index]
            };
            if s.speed < target {
                s.speed += delta;
                if s.speed > target {
                    s.speed = target;
                }
            }
            if s.speed > target {
                s.speed -= 12;
                if s.speed < target {
                    s.speed = target;
                }
            }
            if s.boost > 0 {
                s.boost -= 1;
            }
            if s.hit > 0 {
                s.hit -= 1;
            }
            const TURN: [i8; 4] = [0, -1, 1, 0];
            let turn = TURN[((joy >> 2) & 3) as usize] as i16;
            s.steer = turn;
            s.x += turn;
            if s.x > 64 {
                s.x = 64;
            }
            if s.x < -64 {
                s.x = -64;
            }
            if s.laser > 0 {
                s.laser -= 1;
            }
            if joy & 16 != 0 && s.laser == 0 {
                s.laser = 10;
                sound(20);
            }
            if s.pulse > 0 {
                s.pulse -= 1;
            }
            if edge & 32 != 0 && s.charges > 0 {
                s.charges -= 1;
                s.pulse = 26;
                sound(24);
            }
            s.phase += 100;
            if s.phase >= 5919 {
                s.phase -= 5919;
                if s.time > 0 {
                    s.time -= 1;
                }
            }
        }
        if s.mode < 2 {
            // distance en 1/64 de mètre, 59,1856 Hz. 0,44704 * 64 / 59,1856.
            s.moved = ((s.speed as u32 * 31681 + 32768) >> 16) as u16;
            let old = traffic(s.distance);
            s.distance += s.moved as u32;
            if old >> 12 != traffic(s.distance) >> 12 {
                s.dead >>= 1;
                s.destroyed >>= 1;
            }
            if (s.distance - s.moved as u32) >> 12 != s.distance >> 12 {
                s.passed += 1;
            }
            if s.mode == 1 && s.passed >= 64 {
                s.passed = 0;
                if s.level == 4 {
                    s.score += 75;
                    s.mode = 2;
                } else {
                    s.level += 1;
                }
            }
            if s.mode == 1 {
                station::advance(s);
            }
            if s.mode == 1 && (s.time == 0 || s.hp == 0) {
                s.mode = 3;
            }
            if s.mode >= 2 {
                s.end = 55;
                station::clear();
                front::finish(s);
                if s.mode == 2 {
                    text(12, 9, 7, b"  RIFT CLEARED  ");
                    sound(0x45);
                } else {
                    if s.hp == 0 {
                        text(12, 9, 9, b"   HULL LOST    ");
                    } else {
                        text(12, 9, 9, b"   TIME OUT     ");
                    }
                    sound(24);
                }
                text(10, 21, 11, b"  FINAL SCORE       ");
                num(24, 21, 7, s.score, 5);
                num(4, 27, 9, s.score, 4);
            }
        }
        let frame = if s.mode == 2 {
            831
        } else {
            ir68_motion::phase::<832>(s.distance)
        };
        let [yaw, pitch, flat, k] =
            *CAMERA.get_unchecked((s.level - 1) as usize * 832 + frame as usize);
        let p = k as u16;
        let v = View {
            yaw,
            pitch,
            flat,
            section: p,
        };
        let flags = *ATTRS.get_unchecked((s.level - 1) as usize * 832 + frame as usize);
        reg(0x100222, (s.level << 10) | frame);
        reg(0x100224, flags);
        reg(0x100226, frame);
        let points = &mut *(mem(0x100900) as *mut [[i32; 3]; 18]);
        let xy = &mut *(mem(0x100a00) as *mut [u32; 18]);
        let travel = traffic(s.distance);
        let camera = (s.distance >> 5) as u16;
        let mut j = 0usize;
        while j < 6 {
            let id = (travel >> 12) as u16 + j as u16;
            let mut z = 200i16 + ((j as i16) << 7) - ((travel as i16 & 4095) >> 5);
            if id & 63 == 37 {
                z -= 56;
            }
            if id & 63 == 38 {
                z -= 168;
            }
            let z = z.max(72) as u16;
            let rival = kind(id) == 0 || id & 63 == 37 || id & 63 == 38;
            let a = if rival {
                rival_lane(id, s.x, z)
            } else {
                settings::TRACK_LANES[(id & 31) as usize] as i16
            };
            reg(0x100d40 + 2 * j, a as u16);
            if rival {
                let key = surface(camera, z) * 33 + (a + 16) as usize;
                let [dx, dy, tilt, _] = *TARGETS.get_unchecked(key);
                guided(v, z, dx, dy, points.get_unchecked_mut(j));
                reg(0x100490 + 2 * j, tilt as u16);
            } else {
                *points.get_unchecked_mut(j) = v.point(a, z, 42);
                reg(0x100490 + 2 * j, roll(a, v.flat) as u16);
            }
            reg(
                0x100508 + 2 * (5 - j),
                if settings::TARGET_ORDER.foreground(z, settings::PLAYER_Z) {
                    55
                } else {
                    0
                },
            );
            j += 1;
        }

        let z = settings::PLAYER_Z + (10 - s.laser as u16) * 50;

        let [opening, light] = *LIGHT.get_unchecked(frame as usize);
        let (pilot, orientation) = blend_pose(s.x, opening);
        points[7] = pilot;
        convoy(s, v, points);
        let age = 10 - s.laser as u16;
        if s.laser > 0 {
            let [u, w] = *TIPS.get_unchecked(orientation as usize);
            trajectory(
                points,
                v,
                pilot[0] + u as i32,
                pilot[1] + w as i32 - 5120,
                age,
            );
            project_many::<160, 100>(points, xy);
        } else {
            points[6] = pilot;
            project_many::<160, 100>(&points[..12], &mut xy[..12]);
        }
        place_convoy(points, xy);
        j = 6;
        while j != 0 {
            j -= 1;
            let id = (travel >> 12) as u16 + j as u16;
            let mut ty = kind(id);
            if id & 63 == 37 || id & 63 == 38 {
                ty = 0;
            }
            if id & 63 == 39 {
                ty = 1;
            }
            let bit = 1u16 << j;
            let coord = *xy.get_unchecked(j);
            let y = coord as i16;
            let depth = (points.get_unchecked(j)[2] >> 9) as i16;
            let x = (coord >> 16) as i16;
            let aim = ((rd(mem(0x100d40 + 2 * j) as *const u16) as i16) * 4 - s.x).abs();
            if depth > 72 && s.mode == 1 && s.dead & bit == 0 {
                if ty == 0
                    && ((s.laser > 0 && aim <= 9 && (depth - z as i16).abs() < 53) || s.pulse > 16)
                {
                    s.dead |= bit;
                    s.destroyed |= bit;
                    s.score += 25;
                    s.kills += 1;
                    if s.kills & 3 == 0 {
                        s.time += 1;
                    }
                    sound(24);
                } else if depth < 106 {
                    if ty == 0 && aim < 13 && s.hit == 0 {
                        s.hit = 23;
                        if s.hp > 0 {
                            s.hp -= 1;
                        }
                        s.speed = 230;
                        s.boost = 0;
                        s.dead |= bit;
                        s.combo = 0;
                        sound(24);
                    }
                    if ty == 1 && aim < 12 {
                        s.score += 10;
                        s.collected += 1;
                        s.dead |= bit;
                        s.combo += 1;
                        if s.combo == 6 {
                            s.combo = 0;
                            s.charges += 1;
                        }
                        sound(31);
                    }
                    if ty == 2 && aim < 13 {
                        s.boost = 94;
                        s.boosts += 1;
                        s.dead |= bit;
                        sound(34);
                    }
                }
            }
            if s.destroyed & bit != 0 {
                ty = 3;
            }
            let turn = rd(mem(0x100490 + 2 * j) as *const u16) as i16;
            let tile = if depth <= 72 || (s.dead & bit != 0 && ty != 3) {
                0
            } else {
                object(ty, turn, depth as u16)
            };
            sprite(5 - j as u16, tile, x - 32, y - 24, 0);
        }
        draw_beam(xy, age);
        let hull = if s.hit != 0 || s.boost != 0 || s.pulse != 0 {
            129
        } else {
            0
        };
        sprite(
            7,
            1 + (hull + orientation) * 81,
            (xy[7] >> 16) as i16 - 72,
            xy[7] as i16 - 72,
            24 + light as u16,
        );
        instrumentation();
        if s.mode == 1 {
            station::notify();
        }
        reg(0x100228, s.tick);
    }
}
#[inline(never)]
fn object(k: u16, a: i16, z: u16) -> u16 {
    20899 + k * 2448 + (((a + 16) as u16) >> 1) * 144 + (scale(z) - 1) * 12
}

#[inline(never)]
fn panel(s: &Race) {
    let whole = if s.time > 0 { s.time - 1 } else { 0 };
    num(5, 25, 7, whole, 2);
    cell(7, 25, 0x702e);
    num(8, 25, 7, (((5919 - s.phase) as u32 * 110) >> 16) as u16, 1);
    text(1, 26, 6, b"HP/B");
    num(5, 26, 8, s.hp, 1);
    cell(6, 26, 0x802f);
    num(7, 26, 8, s.charges, 2);
    num(5, 27, 9, s.score, 4);
    num(11, 26, 10, s.level, 1);
    num(20, 24, 10, s.speed as u16, 3);
    num(28, 25, 7, s.boosts, 2);
    num(28, 26, 8, s.kills, 2);
    num(28, 27, 9, s.collected, 2);
    let mut h = 0;
    while h < 11 {
        let n = if h * 80 < s.speed as u16 {
            (h * h >> 3) + 2
        } else {
            0
        };
        cell(15 + h, 27, 0x9000 + 420 + n);
        cell(15 + h, 26, 0x9000 + 420 + n.saturating_sub(8));
        h += 1;
    }
}

// Ouverture de la bouche exprimée en Q8 pour éviter les paliers dans le roulis.
#[inline(always)]
fn blend_pose(x: i16, opening: i16) -> ([i32; 3], u16) {
    let [u, y, dy, roll] = PILOT[(x.clamp(-64, 64) + 64) as usize];
    let theta = (roll * (256 - opening) + 128) >> 8;
    (
        [
            u as i32,
            y as i32 + ((dy as i32 * opening as i32) >> 8),
            (settings::PLAYER_Z as i32) << 9,
        ],
        (theta + 64) as u16,
    )
}
// Les six bandes du tir sont distinctes des navettes et des cibles.
// La queue occupe l'ancien point 6. Les six autres suivent le dernier mobile.
#[inline(never)]
fn trajectory(points: &mut [[i32; 3]; 18], v: View, ox: i32, oy: i32, age: u16) {
    let (mut z, step) = pulse::depths(age);
    points[6] = pulse::point(v, ox, oy, z);
    let mut i = 12;
    while i < 18 {
        z += step;
        unsafe {
            *points.get_unchecked_mut(i) = pulse::point(v, ox, oy, z);
        }
        i += 1;
    }
}
#[inline(never)]
fn draw_beam(xy: &[u32; 18], age: u16) {
    let mut i = 0;
    const SOFT: [u16; 6] = [0, 0, 0, 0, 0, 3];
    const BRIGHT: [u16; 6] = [0, 1, 1, 1, 1, 2];
    const STYLES: [[u16; 6]; 11] = [
        BRIGHT,
        BRIGHT,
        BRIGHT,
        [0, 0, 1, 1, 1, 2],
        SOFT,
        SOFT,
        SOFT,
        SOFT,
        SOFT,
        SOFT,
        SOFT,
    ];
    let mut prev = xy[6];
    while i < 6 {
        let addr = 0x100640 + i * 8;
        if age == 10 {
            reg(addr, 0);
            reg(addr + 2, 0);
            reg(addr + 4, 0);
            reg(addr + 6, 0);
        } else {
            let next = unsafe { *xy.get_unchecked(12 + i) };
            let x = (prev >> 16) as i16;
            let y = prev as i16;
            let dx = (next >> 16) as i16 - x;
            let dy = next as i16 - y;
            // Le générateur vérifie toutes les amplitudes avant assemblage.
            let style = unsafe { *STYLES.get_unchecked(age as usize).get_unchecked(i) };
            let tile = pulse::FIRST + ir68_beam::index(dx, dy, style);
            let u = x - ir68_beam::anchor(dx);
            let w = y - ir68_beam::anchor(dy);
            reg(addr, tile);
            reg(addr + 2, (u as u16) << 7);
            reg(addr + 4, ((496 - w) as u16) << 7 | 1);
            reg(addr + 6, 0);
            prev = next;
        }
        i += 1;
    }
}

// Deux convois périodiques de part et d'autre du pilote. Un tick avance
// les navettes même si l'affichage est réglé à un rafraîchissement sur trois.
#[inline(never)]
fn convoy(s: &Race, v: View, points: &mut [[i32; 3]; 18]) {
    let camera = (s.distance >> 5) as u16;
    let mut i = 0;
    while i < 4 {
        let series = i >> 1;
        let flow = unsafe { settings::LANES.get_unchecked(series) };
        let z =
            ir68_traffic::gap(camera, s.tick, flow.origin, flow.speed) ^ (((i & 1) as u16) << 9);
        let z = z.max(settings::MIN_Z - 1);
        let lane = unsafe {
            // Conserver la même lecture ROM même si toutes les voies sont identiques.
            rd(CHOICE
                .get_unchecked(series)
                .get_unchecked((64 + s.x) as usize))
        };
        let key = series * 1105 + surface(camera, z) * 65 + lane as usize;
        let [dx, dy, tilt, threshold] = unsafe { *GUIDES.get_unchecked(key) };
        unsafe {
            guided(v, z, dx, dy, points.get_unchecked_mut(8 + i));
        }
        reg(0x1004a0 + i * 2, tilt as u16);
        reg(
            0x100500 + i * 2,
            if z < (threshold as u16) { 55 } else { 0 },
        );
        i += 1;
    }
}
#[inline(always)]
fn surface(camera: u16, z: u16) -> usize {
    BANDS[((camera.wrapping_add(z).wrapping_add(16) >> 5) & 255) as usize] as usize
}
#[inline(never)]
fn guided(v: View, z: u16, dx: i16, dy: i16, out: &mut [i32; 3]) {
    let [x, y] = v.axis(z);
    *out = [x + i32::from(dx), y + i32::from(dy), (z as i32) << 9];
}
#[inline(never)]
fn place_convoy(points: &[[i32; 3]; 18], xy: &[u32; 18]) {
    let mut i = 0usize;
    while i < 4 {
        let z = unsafe { (points.get_unchecked(8 + i)[2] >> 9) as u16 };
        let coord = unsafe { *xy.get_unchecked(8 + i) };
        let x = (coord >> 16) as i16;
        let y = coord as i16;
        let slope = unsafe { rd(mem(0x1004a0 + i * 2) as *const u16) };
        let visible = z.wrapping_sub(settings::MIN_Z) <= settings::MAX_Z - settings::MIN_Z;
        let base = if i < 2 { 33139u16 } else { 34675u16 };
        let tile = if visible {
            base + slope * 192 + ir68_traffic::detail(z) * 12
        } else {
            0
        };
        let addr = 0x1005e0 + i * 8;
        reg(addr, tile);
        reg(addr + 2, (x.wrapping_sub(32) as u16) << 7);
        reg(
            addr + 4,
            if visible {
                ((520 - y) as u16) << 7 | 3
            } else {
                0
            },
        );
        reg(addr + 6, 5 << 8);
        i += 1;
    }
}

#[inline(never)]
unsafe fn instrumentation() {
    let race = &*(mem(0x100300) as *const Race);
    if race.mode == 1 && race.tick > 1 && (race.tick > 2 || rd(mem(0x100d96) as *const u16) == 0) {
        front::sector(race);
        panel(race);
    }
}
