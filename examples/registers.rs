#![no_main]
#![no_std]

use core::ptr;
use cortex_m_rt::entry;
use microbit::hal;
use microbit::hal::pac::{self, p0, p1};
use rtt_target::rprintln;
use panic_rtt_target as _;

#[inline(never)]
fn init() -> (&'static p0::RegisterBlock, &'static p1::RegisterBlock) {
    rtt_target::rtt_init_print!();

    let device_periphs = pac::Peripherals::take().unwrap();

    // display_pins! initializes the display pins as outputs in push-pull mode
    let port0 = hal::gpio::p0::Parts::new(device_periphs.P0);
    let port1 = hal::gpio::p1::Parts::new(device_periphs.P1);
    let _ = microbit::display_pins!(port0, port1);

    (unsafe { &*pac::P0::ptr() }, unsafe { &*pac::P1::ptr() })
}

#[inline(always)]
fn print_out() {
    const P0_OUT: u32 = 0x5000_0504;

    let out = unsafe { ptr::read_volatile(P0_OUT as *const u32) };

    rprintln!("P0.OUT = {:#08x}", out);
}

#[entry]
fn main() -> ! {
    let (p0, _p1) = init();

    // direct write to `PORT_P0_OUT`
    unsafe {
        // memory address
        const PORT_P0_OUT: u32 = 0x50000504;
        // turn on the top row
        *(PORT_P0_OUT as *mut u32) |= 1 << 21;
        // turn on the bottom row
        *(PORT_P0_OUT as *mut u32) |= 1 << 19;
        // turn off the top row
        *(PORT_P0_OUT as *mut u32) &= !(1 << 21);
        // turn off the bottom row
        *(PORT_P0_OUT as *mut u32) &= !(1 << 19);
    }

    // write to `P0_OUTSET` to set, `P0_OUTCLR` to unset, targeting `P0_OUT`.
    unsafe {
        const P0_OUTSET: u32 = 0x5000_0508;
        const P0_OUTCLR: u32 = 0x5000_050C;

        print_out();

        ptr::write_volatile(P0_OUTSET as *mut u32, 1 << 21);
        print_out();

        ptr::write_volatile(P0_OUTSET as *mut u32, 1 << 19);
        print_out();

        ptr::write_volatile(P0_OUTCLR as *mut u32, 1 << 21);
        print_out();

        ptr::write_volatile(P0_OUTCLR as *mut u32, 1 << 19);
        print_out();
    }

    // higher level api to make mem addresses simpler to reason about
    //
    // `p0.out.read` and `p0.out.write` are also okay, `modify` does both
    p0.out.modify(|_, w| w.pin21().set_bit());
    p0.out.modify(|_, w| w.pin19().set_bit());
    p0.out.modify(|_, w| w.pin21().clear_bit());
    p0.out.modify(|_, w| w.pin19().clear_bit());

    loop {}
}
