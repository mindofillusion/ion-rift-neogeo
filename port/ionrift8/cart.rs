//! Étend le banc graphique de la cartouche issue du compilateur sans toucher au SDK historique.
use std::fs;
fn main() {
    let mut rom = fs::read("demo.neo").unwrap();
    let atlas = fs::read("atlas.bin").unwrap();
    assert_eq!(atlas.len(), 50331648);
    assert_eq!(&rom[0..4], b"NEO\x01");
    assert_eq!(u32::from_le_bytes(rom[24..28].try_into().unwrap()), 1048576);
    assert_eq!(rom.len(), 3411968);
    rom.truncate(rom.len() - 1048576);
    rom[24..28].copy_from_slice(&(atlas.len() as u32).to_le_bytes());
    let mut bank = fs::read("second.bin").unwrap();
    assert_eq!(bank.len(), 998400);
    bank.resize(1048576, 0);
    for pair in bank.chunks_exact_mut(2) {
        pair.swap(0, 1);
    }
    rom.splice(4096 + 1048576..4096 + 1048576, bank);
    rom[4..8].copy_from_slice(&2097152u32.to_le_bytes());
    rom.extend(atlas);
    fs::write("demo.neo", &rom).unwrap();
}
