#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    println!("Hello from my app! 23301087");
    println!("This is a custom user program running in U-mode.");
    let mut sum: u64 = 0;
    for i in 1u64..=100 {
        sum += i;
    }
    println!("Sum 1..=100 = {}", sum);
    0
}
