//! Pilote vidéo 68000. Les transferts et les instantanés sont écrits en Rust.
use super::{rd, reg};
const ADDR: usize = 0x3c0000;
const DATA: usize = 0x3c0002;
#[repr(align(2))]
struct Words<const N: usize>([u8; N]);
static SKY: Words<122880> = Words(*include_bytes!("../../tmp/ionrift8/clouds.bin"));
static ROAD: Words<167040> = Words(*include_bytes!("../../tmp/ionrift8/road.bin"));
static PAL: Words<1152> = Words(*include_bytes!("../../tmp/ionrift8/pal.bin"));
static MESH: Words<599040> = Words(*include_bytes!("../../tmp/ionrift8/mesh.bin"));
#[inline(always)]
unsafe fn get(a: usize) -> u16 {
    rd(a as *const u16)
}
#[inline(never)]
pub unsafe fn init() {
    let mut i = 0;
    while i < 576 {
        reg(0x400000 + i * 2, rd(PAL.0.as_ptr().cast::<u16>().add(i)));
        i += 1;
    }
    reg(0x401ffe, 0);
    reg(ADDR, 0x8000);
    i = 0;
    while i < 164 {
        reg(DATA, 0xfff);
        i += 1;
    }
    reg(ADDR, 0x8200 + 124);
    i = 0;
    while i < 40 {
        reg(DATA, 0);
        i += 1;
    }
    reg(ADDR, 0x8201);
    i = 0;
    while i < 20 {
        reg(DATA, 0xf806);
        i += 1;
    }
    while i < 28 {
        reg(DATA, 0);
        i += 1;
    }
    i = 0;
    while i < 20 {
        reg(DATA, 0xc806);
        i += 1;
    }
    i = 0;
    while i < 20 {
        reg(DATA, 0xf80c);
        i += 1;
    }
    reg(ADDR, 0x841d);
    i = 0;
    while i < 20 {
        reg(DATA, (i as u16) << 11);
        i += 1;
    }
    i = 0;
    while i < 20 {
        reg(DATA, (i as u16) << 11);
        i += 1;
    }
    reg(ADDR, 0x8401);
    i = 0;
    while i < 20 {
        reg(DATA, (i as u16) << 11);
        i += 1;
    }
    reg(0x100234, 0xffff);
    reg(0x100232, 0xffff);
}
#[inline(always)]
unsafe fn snap(from: usize, to: usize, count: usize) {
    let mut i = 0;
    while i < count {
        reg(to + i * 2, get(from + i * 2));
        i += 1;
    }
}
#[inline(never)]
unsafe fn transfer() {
    let phase = get(0x100222);
    let old = get(0x100220);
    if phase != old {
        reg(0x100220, phase);
        let view = ((phase >> 10) - 1) as usize * 832 + get(0x100226) as usize;
        let mut p = if view < 1248 {
            MESH.0.as_ptr().cast::<u16>().add(view * 240)
        } else {
            (0x200000 as *const u16).add((view - 1248) * 240)
        };
        let pal = get(0x100224);
        let mirror = pal & 1;
        let frame = get(0x100226);
        if frame >= 448 && frame < 800 {
            scroll_sky(phase >> 10, frame);
        }
        // Même palette pour toute la couche. En régime établi, le pas
        // matériel de deux mots saute les attributs de chaque tuile.
        let partial = !cfg!(ir68_full_vram)
            && pal == get(0x10023c)
            && (phase >> 10) == (old >> 10)
            && ((old & 1023) < 416) == (frame < 416);

        reg(0x10023c, pal);
        if partial {
            reg(0x100236, get(0x100236) + 1);
            reg(0x3c0004, 2);
        }
        macro_rules! copy_mesh {
            ($full:expr) => {{
                let mut base = 64;
                while base < 1344 {
                    reg(
                        ADDR,
                        if mirror == 0 {
                            3072 + base
                        } else {
                            4416 - base
                        },
                    );
                    macro_rules! row {
                        ($n:expr) => {{
                            reg(DATA, rd(p.add($n)));
                            if $full {
                                reg(DATA, pal);
                            }
                        }};
                    }
                    row!(0);
                    row!(1);
                    row!(2);
                    row!(3);
                    row!(4);
                    row!(5);
                    row!(6);
                    row!(7);
                    row!(8);
                    row!(9);
                    row!(10);
                    row!(11);
                    p = p.add(12);
                    base += 64;
                }
            }};
        }
        if partial {
            copy_mesh!(false);
            reg(0x3c0004, 1);
        } else {
            copy_mesh!(true);
        }
    }
    // Une aile peut toucher les premières lignes. La route commence à la ligne 96.
    vehicles(0x100638);
    if phase != old {
        let frame = get(0x100226);
        if frame >= 448 && frame < 800 {
            landscape(phase >> 10, frame, get(0x100224) & 1);
        }
    }
    beam();
    vehicles(0x1005e0);
}
#[inline(never)]
unsafe fn vehicles(mut addr: usize) {
    macro_rules! strip {
        ($tile:ident,$pal:ident) => {{
            reg(DATA, $tile);
            reg(DATA, $pal);
            reg(DATA, $tile + 1);
            reg(DATA, $pal);
            reg(DATA, $tile + 2);
            reg(DATA, $pal);
            $tile += 3;
        }};
    }
    while addr != 0x100630 {
        let mut tile = get(addr);
        let mut x = get(addr + 2);
        let y = get(addr + 4);
        let pal = get(addr + 6);
        // La position peut changer alors que les tuiles restent en place.
        let cache = addr + 0x100;
        let mut dirty = 0u16;
        let mut id = layer(addr);
        if cfg!(ir68_full_vram) || tile != get(cache) || pal != get(cache + 6) {
            reg(cache, tile);
            reg(cache + 6, pal);
            dirty = 1;
        } else if addr == 0x100638 {
            reg(0x100238, get(0x100238) + 1);
        } else {
            reg(0x10023a, get(0x10023a) + 1);
        }
        let ship = addr == 0x100638;
        let mut n = if ship { 9 } else { 4 };
        while n > 0 {
            if dirty != 0 {
                reg(ADDR, id << 6);
                strip!(tile, pal);
                if ship {
                    strip!(tile, pal);
                    strip!(tile, pal);
                }
            }
            reg(ADDR, 0x8200 + id);
            reg(DATA, y);
            reg(ADDR, 0x8400 + id);
            reg(DATA, x);
            x += 2048;
            id += 1;
            n -= 1;
        }
        if ship {
            return;
        }
        addr += 8;
    }
    reg(0x100bda, get(0x100bda) + 1);
}
#[inline(never)]
pub unsafe fn begin() {
    super::wr(0x100232 as *mut u8, rd(0x300000 as *const u8));
    super::wr(0x100233 as *mut u8, rd(0x380000 as *const u8));
    snap(0x100300, 0x100b00, 24);
    snap(0x100900, 0x100b30, 36);
    snap(0x100a00, 0x100b78, 12);
    snap(0x100222, 0x100b90, 3);
    snap(0x100600, 0x100b96, 32);
    snap(0x100948, 0x100be0, 12);
    snap(0x100a18, 0x100bf8, 4);
    snap(0x100330, 0x100c00, 3);
    snap(0x100d90, 0x100e00, 33);
    reg(0x100bd8, get(0x100bd8) + 1);
    super::front::flush();
    super::station::flush();
    let timer = get(0x10022e);
    if get(0x10022c) != 0 || timer <= 1 {
        reg(0x10022e, 3);
        transfer();
    } else {
        reg(0x10022e, timer - 1);
    }
}

// Couche haute et chaussée sur deux plages de lignes disjointes.
// La chaussée attend que les lignes supérieures soient actualisées.
#[inline(never)]
unsafe fn landscape(level: u16, frame: u16, mirror: u16) {
    let series = level - 1;
    let split = series != 0 && frame < 552;
    let offset = if split {
        384 + (series - 1) * 104 + frame - 448
    } else {
        frame - 448
    };
    let mut p = ROAD.0.as_ptr().cast::<u16>().add(offset as usize * 120);
    let bank = if split { 5 } else { 1 };
    let pal = ((20 + series) << 8) | (bank << 4) | mirror;
    let mut a = 0;
    macro_rules! row {
        ($n:expr) => {{
            reg(DATA, rd(p.add($n)));
            reg(DATA, pal);
        }};
    }
    while a < 1280 {
        reg(ADDR, if mirror == 0 { 1856 + a } else { 3072 - a });
        row!(0);
        row!(1);
        row!(2);
        row!(3);
        row!(4);
        row!(5);
        p = p.add(6);
        a += 64;
    }
}

/// Positions longitudinales par pas de 2 ou 3 vues. Le niveau et la phase
/// forment ensemble la clé de cache, y compris au redémarrage.
#[inline(never)]
unsafe fn scroll_sky(level: u16, frame: u16) {
    let n = if frame < 480 {
        0
    } else {
        ((frame - 480) * 51) >> 7
    };
    let key = ((level - 1) << 7) + n;
    let prev = get(0x100234);
    if prev == key {
        return;
    }
    reg(0x100234, key);
    let mut p = SKY.0.as_ptr().cast::<u16>().add(key as usize * 120);
    let mut a = 64;
    let pal = ((15 + level) << 8) | 16;
    if (prev >> 7) != (key >> 7) {
        reg(0x3c0004, 2);
        while a < 1344 {
            reg(ADDR, a + 1);
            reg(DATA, pal);
            reg(DATA, pal);
            reg(DATA, pal);
            reg(DATA, pal);
            reg(DATA, pal);
            reg(DATA, pal);
            a += 64;
        }
        a = 64;
    } else {
        reg(0x3c0004, 2);
    }
    while a < 1344 {
        reg(ADDR, a);
        reg(DATA, rd(p));
        reg(DATA, rd(p.add(1)));
        reg(DATA, rd(p.add(2)));
        reg(DATA, rd(p.add(3)));
        reg(DATA, rd(p.add(4)));
        reg(DATA, rd(p.add(5)));
        p = p.add(6);
        a += 64;
    }
    reg(0x3c0004, 1);
}

// Les bandes 109..114 passent devant les acteurs et derrière le véhicule.
#[inline(never)]
unsafe fn beam() {
    let mut a = 0x100640;
    let mut id = 109;
    while id < 115 {
        reg(ADDR, id << 6);
        reg(DATA, get(a));
        reg(DATA, 0);
        reg(ADDR, 0x8200 + id);
        reg(DATA, get(a + 4));
        reg(ADDR, 0x8400 + id);
        reg(DATA, get(a + 2));
        id += 1;
        a += 8;
    }
}

// L'identifiant dépend uniquement du descripteur et de son plan courant.
// Pas de compteur de sprites partagé entre deux entités.
#[inline(never)]
unsafe fn layer(addr: usize) -> u16 {
    if addr == 0x100638 {
        return 115;
    }
    let offset = (addr - 0x1005e0) >> 2;
    let base = 69 + (offset as u16) * 2;
    let priority = get(0x100500 + offset);
    let old = get(addr + 0x200);
    if priority != old {
        reg(ADDR, 0x8200 + base + old);
        reg(DATA, 0);
        reg(DATA, 0);
        reg(DATA, 0);
        reg(DATA, 0);
        reg(addr + 0x200, priority);
        reg(addr + 0x100, 0xffff);
    }
    base + priority
}
