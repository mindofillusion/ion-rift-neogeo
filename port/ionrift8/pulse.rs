//! Les dix âges partagent l'enveloppe longitudinale de la collision historique.
//! On progresse de la queue vers la tête, dans la section de piste courante.
pub const FIRST: u16 = 30691;
pub const STEPS: [u16; 10] = [8, 12, 14, 15, 16, 16, 16, 16, 16, 16];
#[inline(always)]
pub fn depths(age: u16) -> (u16, u16) {
    let step = STEPS[(age as usize).min(9)];
    (super::settings::PLAYER_Z + 48 + 50 * age - 6 * step, step)
}
#[inline(always)]
pub fn point(v: ir68_tube::View, ox: i32, oy: i32, z: u16) -> [i32; 3] {
    let [x, y] = v.axis(z);
    [x + ox, y + oy, (z as i32) << 9]
}
