//! Trois pages de 40 × 28 caractères FIX, sans colonne de sprite supplémentaire.
use super::{cell, mem, num, rd, reg, sound, text, Race};
use ir68_race::ResultLine;
const COUNT: usize = 5;
const PAGE: usize = 0x100d90;
const RANK: usize = PAGE + 2;
const CURSOR: usize = PAGE + 4;
unsafe fn table() -> &'static mut [ResultLine; COUNT] {
    &mut *(mem(0x100da0) as *mut [ResultLine; COUNT])
}
unsafe fn word(a: usize) -> u16 {
    rd(mem(a) as *const u16)
}
#[inline(never)]
fn screen(start: u16) {
    // Ordre haut-bas pour rester en avance sur le balayage.
    reg(0x3c0004, 32);
    let mut row = 0;
    while row < 28 {
        reg(0x3c0000, 0x7002 + row);
        if start == 0 {
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
            reg(0x3c0002, 0);
        } else {
            let tile = 0xe000 | start + row;
            reg(0x3c0002, tile + 0);
            reg(0x3c0002, tile + 28);
            reg(0x3c0002, tile + 56);
            reg(0x3c0002, tile + 84);
            reg(0x3c0002, tile + 112);
            reg(0x3c0002, tile + 140);
            reg(0x3c0002, tile + 168);
            reg(0x3c0002, tile + 196);
            reg(0x3c0002, tile + 224);
            reg(0x3c0002, tile + 252);
            reg(0x3c0002, tile + 280);
            reg(0x3c0002, tile + 308);
            reg(0x3c0002, tile + 336);
            reg(0x3c0002, tile + 364);
            reg(0x3c0002, tile + 392);
            reg(0x3c0002, tile + 420);
            reg(0x3c0002, tile + 448);
            reg(0x3c0002, tile + 476);
            reg(0x3c0002, tile + 504);
            reg(0x3c0002, tile + 532);
            reg(0x3c0002, tile + 560);
            reg(0x3c0002, tile + 588);
            reg(0x3c0002, tile + 616);
            reg(0x3c0002, tile + 644);
            reg(0x3c0002, tile + 672);
            reg(0x3c0002, tile + 700);
            reg(0x3c0002, tile + 728);
            reg(0x3c0002, tile + 756);
            reg(0x3c0002, tile + 784);
            reg(0x3c0002, tile + 812);
            reg(0x3c0002, tile + 840);
            reg(0x3c0002, tile + 868);
            reg(0x3c0002, tile + 896);
            reg(0x3c0002, tile + 924);
            reg(0x3c0002, tile + 952);
            reg(0x3c0002, tile + 980);
            reg(0x3c0002, tile + 1008);
            reg(0x3c0002, tile + 1036);
            reg(0x3c0002, tile + 1064);
            reg(0x3c0002, tile + 1092);
        }
        row += 1;
    }
    reg(0x3c0004, 1);
}
pub fn init() {
    let mut i = 0;
    while i < 25 {
        reg(0x100da0 + i * 2, 0);
        i += 1;
    }
    reg(PAGE, 0);
    reg(RANK, 5);
    reg(CURSOR, 0);
    reg(0x100df0, 0);
    screen(512);
}
#[inline(never)]
pub fn play() {
    reg(PAGE, 0);
    reg(PAGE + 8, 0);
    reg(0x100df0, 1);
    let mut k = 0;
    while k < 8 {
        reg(0x100d00 + k * 8, 0);
        k += 1;
    }
}
#[inline(never)]
pub unsafe fn flush() {
    let req = word(0x100df0);
    if req == 0 {
        return;
    }
    if req == 1 && word(PAGE + 6) != 0 {
        reg(0x100df0, 6);
        return;
    }
    reg(0x100df0, 0);
    if req == 7 {
        screen(2752);
        super::station::report();
        return;
    }
    if req == 2 {
        screen(512);
        return;
    }
    if req == 3 || req == 4 {
        draw_scores(req == 4);
        return;
    }
    screen(0);
    let mut i = 0;
    while i < 40 {
        cell(i, 24, 0xb100 + i);
        cell(i, 25, 0xb128 + i);
        cell(i, 26, 0xb150 + i);
        cell(i, 27, 0xb178 + i);
        i += 1;
    }
    super::panel(&*(mem(0x100300) as *const Race));
}
pub unsafe fn finish(s: &Race) {
    let rank = if word(PAGE + 6) == 0 {
        ir68_race::insert(table(), s.score, s.level)
    } else {
        COUNT
    };
    reg(RANK, rank as u16);
    reg(CURSOR, 0);
}
#[inline(never)]
unsafe fn rows(edit: bool) {
    let t = table();
    let mut i = 0;
    while i < COUNT {
        let v = &t[i];
        let y = 10 + 2 * i as u16;
        let active = edit && i == word(RANK) as usize;
        let p = if active { 7 } else { 12 };
        if v.stage == 0 {
            text(11, y, 12, b"---");
            text(19, y, 12, b"-----");
            text(29, y, 12, b"-");
        } else {
            let mut j = 0;
            while j < 3 {
                let col = if active && j == word(CURSOR) as usize {
                    9
                } else {
                    p
                };
                cell(11 + j as u16, y, (col << 12) | v.initials[j]);
                j += 1;
            }
            num(19, y, p, v.points, 5);
            num(29, y, p, v.stage, 1);
        }
        i += 1;
    }
}
unsafe fn scores(edit: bool) {
    reg(PAGE, 1);
    reg(0x100df0, if edit { 4 } else { 3 });
}
unsafe fn draw_scores(edit: bool) {
    screen(1632);
    rows(edit);
    if word(RANK) < 5 && word(0x100300) >= 2 {
        text(5, 22, 11, b"UP DOWN   LETTER    L R   MOVE");
        text(14, 24, 7, b"A   CONFIRM");
    } else {
        text(14, 23, 7, b"A   RETURN");
    }
}
#[inline(never)]
pub unsafe fn input(s: &mut Race, edge: u16) -> bool {
    if s.mode == 0 {
        if word(PAGE) == 1 {
            if edge & 0x130 != 0 {
                reg(PAGE, 0);
                reg(0x100df0, 2);
            }
            return false;
        }
        if edge & 32 != 0 {
            scores(false);
            return false;
        }
        if edge & 0x190 != 0 {
            reg(PAGE + 6, edge & 128);
            return true;
        }
        return false;
    }
    if s.end == 1 {
        scores(word(RANK) < 5);
        return false;
    }
    if s.end != 0 {
        return false;
    }
    if edge & 0x110 != 0 {
        s.mode = 0;
        reg(PAGE, 0);
        reg(0x100df0, 2);
        sound(31);
    } else if word(RANK) < 5 && edge & 15 != 0 {
        let mut j = word(CURSOR);
        if edge & 4 != 0 {
            j = if j == 0 { 2 } else { j - 1 };
        }
        if edge & 8 != 0 {
            j = if j == 2 { 0 } else { j + 1 };
        }
        reg(CURSOR, j);
        let Some(row) = table().get_mut(word(RANK) as usize) else {
            return false;
        };
        let Some(c) = row.initials.get_mut(j as usize) else {
            return false;
        };
        if edge & 1 != 0 {
            *c = if *c == 90 { 65 } else { *c + 1 };
        }
        if edge & 2 != 0 {
            *c = if *c == 65 { 90 } else { *c - 1 };
        }
        rows(true);
    }
    false
}

#[inline(never)]
pub unsafe fn sector(s: &Race) {
    let n = if s.passed < 7 { s.level } else { 0 };
    if n == word(PAGE + 8) {
        return;
    }
    reg(PAGE + 8, n);
    match n {
        1 => text(12, 1, 11, b" 01  RED CANYON "),
        2 => text(12, 1, 11, b" 02  ICE BRIDGE "),
        3 => text(12, 1, 11, b" 03  NIGHT CITY "),
        4 => text(12, 1, 11, b" 04  GREEN RIFT "),
        _ => text(12, 1, 0, &[0; 16]),
    }
}
