#![cfg_attr(not(feature = "bake"), no_std)]
//! Profils de conduite paramétrables, indépendants du matériel vidéo.
/// Les vitesses sont signées, les distances exprimées en unités de monde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Behind,
    ByDepth,
    Ahead,
}
impl Priority {
    /// À égalité de profondeur le pilote conserve la priorité.
    #[inline(always)]
    pub fn foreground(self, depth: u16, player: u16) -> bool {
        match self {
            Self::Behind => false,
            Self::Ahead => true,
            Self::ByDepth => depth < player,
        }
    }
}
/// Valeur 0 au centre, 64 au niveau de la paroi verticale.
#[derive(Clone, Copy, Debug)]
pub enum Steering {
    Fixed(u8),
    Yield {
        cruise: u8,
        refuge: u8,
        start: i16,
        end: i16,
    },
}
impl Steering {
    /// Déplacement signé du joueur vers le côté occupé par le mobile.
    pub fn lane(self, toward: i16) -> u8 {
        match self {
            Self::Fixed(n) => n.min(64),
            Self::Yield {
                cruise,
                refuge,
                start,
                end,
            } => {
                assert!(start < end && cruise <= 64 && refuge <= 64);
                let u = (i64::from(toward.clamp(start, end)) - i64::from(start)) * 256
                    / (i64::from(end) - i64::from(start));
                let w = (u * u * (768 - 2 * u) + 32768) >> 16;
                ((i64::from(cruise) * (256 - w) + i64::from(refuge) * w + 128) >> 8) as u8
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub steering: Steering,
    pub origin: u16,
    pub speed: i16,
    pub height: u8,
    /// 256 suit la tangente de la surface. 0 maintient l'horizontale.
    pub bank_q8: u16,
    pub priority: Priority,
}
/// Rayon horizontal, rayon vertical, distance de l'axe au méplat et demi-largeur roulable.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    pub rx: u16,
    pub ry: u16,
    pub floor: u16,
    pub half: u16,
}
/// Pose relative à l'axe en Q9. Le dévers est exprimé en 64es de quart de tour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub x: i16,
    pub y: i16,
    pub lean: i16,
}
#[cfg(feature = "bake")]
impl Surface {
    /// Préparation sur hôte, plancher horizontal à profondeur constante et flanc elliptique.
    /// La normale de l'ellipse est le gradient de son équation implicite.
    pub fn sample(self, lane: i16, open: u16, height: u8, bank_q8: u16) -> Pose {
        assert!(self.rx > 0 && self.ry > 0 && self.floor <= self.ry && self.half > 0);
        assert!(open <= 256 && height as u16 <= self.floor && bank_q8 <= 256);
        let side = lane.signum() as f64;
        let t = f64::from(lane.clamp(-64, 64).abs()) / 64.;
        let q = f64::from(open) / 256.;
        let a = t * std::f64::consts::FRAC_PI_2;
        let (s, c) = a.sin_cos();
        let (rx, ry, h, flat) = (
            self.rx as f64,
            self.ry as f64,
            height as f64,
            self.floor as f64,
        );
        // Raccord arrondi du sol au flanc sur huit unités autour de l'arête.
        let w = ((flat - ry * c + 4.) / 8.).clamp(0., 1.);
        let w = w * w * (3. - 2. * w);
        let normal = (s / rx).atan2(c / ry) * w;
        let run = rx * s - h * normal.sin();
        let drop = (ry * c).min(flat) - h * normal.cos();
        let x = side * (run * (1. - q) + t * self.half as f64 * q);
        let y = -drop * (1. - q) - (flat - h) * q;
        let lean = side * normal * (1. - q) * bank_q8 as f64 / 256.;
        let fixed = |v: f64| i16::try_from((v * 512.).round() as i32).expect("pose hors Q9");
        Pose {
            x: fixed(x),
            y: fixed(y),
            lean: (lean * 128. / std::f64::consts::PI).round() as i16,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order() {
        for d in 0..1024 {
            assert_eq!(Priority::ByDepth.foreground(d, 96), d < 96);
            assert!(Priority::Ahead.foreground(d, 96));
            assert!(!Priority::Behind.foreground(d, 96));
        }
    }
    #[test]
    fn response() {
        let strategy = Steering::Yield {
            cruise: 52,
            refuge: 16,
            start: 12,
            end: 54,
        };
        assert_eq!(strategy.lane(-64), 52);
        assert_eq!(strategy.lane(64), 16);
        for x in -64..64 {
            assert!(strategy.lane(x) >= strategy.lane(x + 1));
            assert_eq!(Steering::Fixed(35).lane(x), 35);
        }
    }
    #[cfg(feature = "bake")]
    #[test]
    fn mirrored() {
        let s = Surface {
            rx: 46,
            ry: 43,
            floor: 29,
            half: 30,
        };
        for k in 0..=64 {
            for open in 0..=256 {
                let a = s.sample(k, open, 6, 256);
                let b = s.sample(-k, open, 6, 256);
                assert_eq!((a.x, a.y, a.lean), (-b.x, b.y, -b.lean));
                if open == 256 {
                    assert_eq!(a.lean, 0);
                    assert_eq!(a.y, -23 * 512);
                }
            }
        }
        assert_eq!(
            s.sample(64, 0, 6, 256),
            Pose {
                x: 40 * 512,
                y: 0,
                lean: 64
            }
        );
        assert_eq!(s.sample(64, 0, 6, 128).lean, 32);
        assert_eq!(s.sample(64, 0, 8, 0).x, 38 * 512);
    }
}

/// Ligne de course signée. Le tracé fournit un côté et une position de référence.
/// Même valeur pour le dessin, la visée et les contacts. Une voie centrale reste centrée.
#[derive(Clone, Copy, Debug)]
pub enum RacingLine {
    Authored,
    Respond(Steering),
}
impl RacingLine {
    /// Entrées et résultat entre -64 et 64, positifs vers la droite.
    pub fn lane(self, planned: i16, pilot: i16) -> i16 {
        let p = planned.clamp(-64, 64);
        match self {
            Self::Authored => p,
            Self::Respond(rule) => {
                let side = p.signum();
                side * i16::from(rule.lane(side * pilot.clamp(-64, 64)))
            }
        }
    }
}

#[test]
fn signed_line() {
    let line = RacingLine::Respond(Steering::Yield {
        cruise: 48, refuge: 12, start: 16, end: 48,
    });
    for p in -64..=64 {
        for x in -64..=64 {
            assert_eq!(RacingLine::Authored.lane(p, x), p);
            assert_eq!(line.lane(p, x), -line.lane(-p, -x));
            assert_eq!(line.lane(0, x), 0);
        }
    }
    assert_eq!(line.lane(-40, -60), -12);
    assert_eq!(line.lane(-40, 60), -48);
}

