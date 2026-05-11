#![no_std]
#![no_main]
#[macro_use]

mod console;
mod lang_items;
mod sbi;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

#[inline(always)]
fn linker_sym_addr(sym: unsafe extern "C" fn()) -> usize {
    sym as *const () as usize
}

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    (linker_sym_addr(sbss)..linker_sym_addr(ebss))
        .for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[no_mangle]
pub fn rust_main() -> ! {
    extern "C" {
        fn stext();
        fn etext();
        fn srodata();
        fn erodata();
        fn sdata();
        fn edata();
        fn sbss();
        fn ebss();
        fn boot_stack();
        fn boot_stack_top();
    }
    clear_bss();
    println!("Hello, world! 23301087");
    println!(
        ".text [{:#x}, {:#x})",
        linker_sym_addr(stext),
        linker_sym_addr(etext)
    );
    println!(
        ".rodata [{:#x}, {:#x})",
        linker_sym_addr(srodata),
        linker_sym_addr(erodata)
    );
    println!(
        ".data [{:#x}, {:#x})",
        linker_sym_addr(sdata),
        linker_sym_addr(edata)
    );
    println!(
        "boot_stack [{:#x}, {:#x})",
        linker_sym_addr(boot_stack),
        linker_sym_addr(boot_stack_top)
    );
    println!(
        ".bss [{:#x}, {:#x})",
        linker_sym_addr(sbss),
        linker_sym_addr(ebss)
    );
    panic!("Shutdown machine!");
}
