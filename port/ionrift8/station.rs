//! État par pilote, 13 mots en RAM. La couche FIX affiche seulement les changements.
use super::{cell, gates::GATES, mem, num, reg, sound, text, Race};
use ir68_checkpoint::Cursor;
#[repr(C)]
struct State {
    cursor: Cursor,
    arcade: u16,
    wait: u16,
    flash: u16,
    banner: u16,
    voice: u16,
    seconds: u16,
    points: u16,
    hp: u16,
    charges: u16,
    hold: u16,
    bar: u16,
    accum: u16,
}
#[inline(always)]
unsafe fn state() -> &'static mut State {
    &mut *(mem(0x100e60) as *mut State)
}
pub unsafe fn reset(s: &Race, arcade: bool) {
    let mut i = 0;
    while i < 13 {
        reg(0x100e60 + i * 2, 0);
        i += 1;
    }
    let c = state();
    c.arcade = arcade as u16;
    c.cursor.reset(&GATES, s.distance);
}
#[inline(never)]
pub unsafe fn pause() -> bool {
    let c = state();
    if c.wait == 0 {
        return false;
    }
    c.wait -= 1;
    if c.wait == 0 {
        reg(0x100df0, 1);
        reg(0x100d98, 0);
    } else {
        c.accum += 24;
        while c.bar < 24 && c.accum >= c.hold {
            c.accum -= c.hold;
            cell(8 + c.bar, 25, 0xc02b);
            c.bar += 1;
        }
    }
    true
}
#[inline(never)]
pub unsafe fn advance(s: &mut Race) {
    let c = state();
    if c.flash > 0 {
        c.flash -= 1;
    }
    while let Some(g) = c.cursor.take(&GATES, s.distance) {
        let hp = s.hp;
        g.credit(&mut s.time, &mut s.score, &mut s.hp, &mut s.charges, 6);
        c.seconds = g.seconds;
        c.points = g.points;
        c.hp = s.hp - hp;
        c.charges = g.charges;
        c.voice = g.voice;
        c.wait = if c.arcade != 0 { g.hold_ticks } else { 0 };
        c.hold = c.wait;
        c.bar = 0;
        c.accum = 0;
        c.flash = g.flash_ticks;
        c.banner = 3;
        if c.wait > 0 {
            reg(0x100df0, 7);
        }
    }
    if c.wait > 0 {
        return;
    }
    if let Some(g) = GATES.get(c.cursor.0 as usize) {
        if g.warned(s.distance) && g.line() - s.distance > ((g.warning_m as u32 >> 2).min(42) << 6) {
            if c.banner != 1 {
                c.banner = 1;

            }
            return;
        }
    }
    if c.flash > 0 {
        if c.banner != 2 {
            c.banner = 2;

        }
    } else if c.banner != 0 {
        c.banner = 0;

    }
}
// Publier au même moment que le décor, en amont du transfert de tuiles.
// La valeur 3 réserve l'écran de bilan, qui remplace tout le plan FIX.
#[cfg(target_arch = "m68k")]
pub unsafe fn flush() {
    let c = state();
    let old = super::rd(0x100e7a as *const u16);
    if c.banner != old {
        reg(0x100e7a, c.banner);
        if c.banner != 3 {
            notice(c, c.banner);
        }
    }
}
#[cfg(target_arch = "m68k")]
#[inline(never)]
fn notice(c: &State, b: u16) {
    if b == 1 {
        text(8, 3, 12, b"   STATION 00   AHEAD   ");
        num(19, 3, 7, c.cursor.0 + 1, 2);
    } else if b == 2 {
        text(8, 3, 7, b" CHECKPOINT 00  +00 SEC ");
        num(20, 3, 11, c.cursor.0, 2);
        num(25, 3, 7, c.seconds, 2);
    } else {
        text(8, 3, 0, &[0; 24]);
    }
}
pub unsafe fn clear() {
    let c = state();
    c.banner = 0;
}
pub unsafe fn notify() {
    let c = state();
    if c.voice != 0 {
        sound(64 + c.voice as u8);
        c.voice = 0;
    }
}
#[inline(never)]
pub unsafe fn report() {
    let c = state();
    let s = &*(mem(0x100300) as *const Race);
    text(9, 3, 12, b"STATION 00    COMPLETE");
    num(17, 3, 11, c.cursor.0, 2);
    text(5, 5, 7, b"TIME    +00 SEC   POINTS  +000");
    num(14, 5, 7, c.seconds, 2);
    num(32, 5, 7, c.points, 3);
    text(5, 7, 11, b"ARMOUR  +0        PULSE     +0");
    num(14, 7, 11, c.hp, 1);
    num(34, 7, 11, c.charges, 1);
    text(5, 9, 12, b"CORES    00       HULL     0/6");
    num(14, 9, 12, s.collected, 2);
    num(32, 9, 12, s.hp, 1);
    text(8, 25, 12, b"------------------------");
}
