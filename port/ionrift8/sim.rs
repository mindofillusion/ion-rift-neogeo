//! Remplacement des accès matériels dans les tests mono-thread PC.
use std::cell::UnsafeCell;
#[repr(align(8))]
struct Memory(UnsafeCell<[u8; 4096]>);
unsafe impl Sync for Memory {}
static RAM: Memory = Memory(UnsafeCell::new([0; 4096]));
pub static mut JOY: u16 = 0;
pub unsafe fn at(addr: usize) -> *mut u8 {
    RAM.0.get().cast::<u8>().add(addr - 0x100000)
}
#[no_mangle]
pub unsafe extern "C" fn step_input(joy: u16) -> *mut u8 {
    JOY = joy;
    super::ir68_frame();
    at(0x100000)
}
