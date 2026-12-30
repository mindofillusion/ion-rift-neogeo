#![cfg_attr(not(test), no_std)]

//! Progression par distance parcourue et pilotage sous-angulaire du tube.
//! Aucun rapport avec la fréquence de présentation. Un tour de piste
//! correspond à 2^18 unités de 1/64 m. Poses de -64 à 64 par quart de pas.

/// Répartit N vues uniformément sur 4096 m, sans division sur 68000.
#[inline(always)]
pub fn phase<const N: u16>(distance: u32) -> u16 {
    const {
        assert!(N > 0 && N <= 16384);
    }
    (((distance & 0x3ffff) * N as u32) >> 18) as u16
}

/// Valeur signée entre deux clés, fraction 0..=256.
#[inline(always)]
pub fn between(lo: i16, hi: i16, f: u16) -> i16 {
    let t = f.min(256) as i32;
    (lo as i32 + (((hi as i32 - lo as i32) * t + 128) >> 8)) as i16
}

/// Pose de coque [X, Y, variation Y pour l'ouverture, roulis] et hauteur de piste.
/// Le résultat reprend les coordonnées Q9 du moteur 3D. Le second élément
/// est un numéro de dessin dans la série de 129 orientations.
#[inline(always)]
pub fn steer(data: &[[i16; 4]; 129], input: i16, opening: i16) -> ([i32; 3], u16) {
    let idx = (input.clamp(-64, 64) + 64) as usize;
    let [x, y, dy, roll] = data[idx];
    let f = opening.clamp(0, 16);
    let r = (roll * (16 - f) + 8) >> 4;
    (
        [x as i32, y as i32 + ((dy as i32 * f as i32) >> 4), 96 << 9],
        (r + 64) as u16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phase_cycle() {
        for d in 0..262144 {
            let s = phase::<832>(d);
            assert_eq!(s, phase::<832>(d + 262144));
            assert!(s < 832);
            if d > 0 {
                assert!((0..=1).contains(&(s - phase::<832>(d - 1))));
            }
        }
        assert_eq!(phase::<832>(u32::MAX), 831);
    }
    #[test]
    fn pipeline() {
        for v in [314, 321] {
            let mut num = 0;
            for i in 1..8193 {
                if phase::<832>(i * v) != phase::<832>((i - 1) * v) {
                    num += 1;
                }
            }
            assert!(num > 8150);
        }
    }
    #[test]
    fn lerp() {
        assert_eq!(between(-32768, 32767, 256), 32767);
        assert_eq!(between(-48, 16, 128), -16);
        assert_eq!(between(16, -48, 128), -16);
    }
    #[test]
    fn steering() {
        let a = core::array::from_fn(|i| [i as i16, 120, -32, i as i16 - 64]);
        assert_eq!(steer(&a, -64, 0), ([0, 120, 49152], 0));
        assert_eq!(steer(&a, 64, 16), ([128, 88, 49152], 64));
    }
}
