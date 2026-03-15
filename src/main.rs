#![no_std]
#![no_main]

use core::panic::PanicInfo;


#[panic_handler]
/**
 * This is a panic handler, a diverging function (a function that never returns)
 */
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}


#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {}
}