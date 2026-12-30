#![no_std]
//! Conduite, profils de courbe et classement. Indépendant du pilote vidéo.
#[derive(Clone, Copy, Debug)]
pub struct Driver {
    pub notice: u16,
    pub commit: u16,
    pub clearance: i16,
    pub dodge: i16,
    pub stride: i16,
    pub interval: u16,
}
#[repr(C)]
#[derive(Default, Debug, Clone, Copy)]
pub struct Rival {
    pub tag: u16,
    pub lane: i16,
    pub goal: i16,
    pub cooldown: u16,
}
impl Driver {
    pub const fn valid(self) -> bool {
        self.notice > self.commit
            && self.clearance > 0
            && self.clearance <= 64
            && self.dodge >= 0
            && self.dodge <= 64
            && self.stride >= 1
            && self.stride <= 8
            && self.interval > 0
    }
    /// Un appel par tick et par concurrent. Les identifiants sont non nuls.
    /// Le choix du côté n'est pris qu'une fois pour éviter les oscillations.
    #[inline(always)]
    pub fn step(&self, r: &mut Rival, tag: u16, path: i16, player: i16, z: u16) -> i16 {
        if r.tag != tag {
            r.tag = tag;
            r.lane = path;
            r.goal = path;
            r.cooldown = 0;
        }
        if z > self.commit && z <= self.notice {
            if r.goal == path && (path - player).abs() < self.clearance {
                let left = path < player || (path == player && tag & 1 == 0);
                let mut dir = if left { -self.dodge } else { self.dodge };
                if (path + dir).abs() > 60 {
                    dir = -dir;
                }
                r.goal = (path + dir).clamp(-64, 64);
            }
            if r.cooldown == 0 {
                let d = (r.goal - r.lane).max(-self.stride).min(self.stride);
                r.lane += d;
                r.cooldown = self.interval - 1;
            } else {
                r.cooldown -= 1;
            }
        }
        r.lane
    }
}
/// Deux positions de contrôle par tronçon, interpolation à tangente nulle aux nœuds.
pub fn bend(keys: &[[i16; 2]], at: u16, length: u16) -> [i16; 2] {
    assert!(length > 0 && at <= length && keys.len() >= 2);
    let u = at as usize * (keys.len() - 1);
    let j = (u / length as usize).min(keys.len() - 2);
    let t = ((u - j * length as usize) * 1024 / length as usize) as i64;
    let w = (t * t * (3072 - 2 * t) + 524288) >> 20;
    core::array::from_fn(|i| {
        ((i64::from(keys[j][i]) * (1024 - w) + i64::from(keys[j + 1][i]) * w + 512) >> 10) as i16
    })
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct ResultLine {
    pub points: u16,
    pub stage: u16,
    pub initials: [u16; 3],
}
/// Tri stable par score décroissant. Les lignes libres ont un secteur nul.
#[inline(never)]
pub fn insert<const N: usize>(table: &mut [ResultLine; N], points: u16, stage: u16) -> usize {
    let mut at = 0;
    while at < N && table[at].stage != 0 && table[at].points >= points {
        at += 1;
    }
    if at >= N {
        return N;
    }
    let mut i = N - 1;
    while i > at {
        let v = unsafe { *table.get_unchecked(i - 1) };
        table[i].points = v.points;
        table[i].stage = v.stage;
        table[i].initials[0] = v.initials[0];
        table[i].initials[1] = v.initials[1];
        table[i].initials[2] = v.initials[2];
        i -= 1;
    }
    table[at].points = points;
    table[at].stage = stage;
    table[at].initials[0] = 65;
    table[at].initials[1] = 65;
    table[at].initials[2] = 65;
    at
}
#[cfg(test)]
mod tests {
    use super::*;
    const D: Driver = Driver {
        notice: 360,
        commit: 116,
        clearance: 20,
        dodge: 24,
        stride: 2,
        interval: 3,
    };
    #[test]
    fn stable_and_bounded() {
        for x in -64i16..=64 {
            for a in -16i16..=16 {
                let mut r = Rival::default();
                let mut last = a * 4;
                for z in (36..=550).rev() {
                    let next = D.step(&mut r, 7, a * 4, x, z);
                    assert!(next.abs() <= 64 && (next - last).abs() <= 2);
                    if z <= D.commit || z > D.notice {
                        assert_eq!(next, last);
                    }
                    last = next;
                }
                assert_eq!(D.step(&mut r, 15, -8, x, 600), -8);
            }
        }
    }
    #[test]
    fn no_flip() {
        let mut r = Rival::default();
        D.step(&mut r, 2, 0, 1, 300);
        for i in 0..50 {
            D.step(&mut r, 2, 0, -1, 299 - i);
            assert_eq!(r.goal, -24);
        }
        assert_eq!(r.lane, -24);
    }
    #[test]
    fn ranking() {
        let mut t = [ResultLine::default(); 3];
        for (s, p) in [(25, 0), (50, 0), (25, 2), (24, 3), (100, 0)] {
            assert_eq!(insert(&mut t, s, 1), p);
        }
        assert_eq!(t.map(|x| x.points), [100, 50, 25]);
        let mut empty = [];
        assert_eq!(insert(&mut empty, 0, 1), 0);
    }
    #[test]
    fn knots() {
        let k = [[0, 0], [64, -10], [-40, 50]];
        for i in 0..3 {
            assert_eq!(bend(&k, 10 * i, 20), k[i as usize]);
        }
    }
}
