#![no_std]

use core::panic::PanicInfo;

fn main() {}

#[panic_handler]
/**
 * This is a panic handler, a diverging function (a function that never returns)
 */
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
