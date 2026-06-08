#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    println!("new app start");
    for i in 0..5 {
        println!("tick {}", i);
        yield_();
    }
    println!("time = {}", get_time());
    println!("new app done");
    0
}
