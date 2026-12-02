#![allow(unused)]
use std::mem::MaybeUninit;
use seminar_10::{Point, add_points, snappy_max_compressed_length};

fn main() {
    let a = Point { x: 4.2, y: 2.3 };
    let b = Point { x: 3.5, y: 5.4 };
    let c = add_points(&a, &b);
    println!("Result: {c:#?}");

    let x = unsafe { snappy_max_compressed_length(128) };
    println!("max compressed length of a 128 byte buffer: {x}");

    // unsafe { ub_pointer() };
    // unsafe {
    //     very_trustworthy(&23);
    // }
}

// fn very_trustworthy(shared: &i32) {
//     unsafe {
//         // ... and breaks the rules by turning it into a mut reference
//         // via pointers. This is undefined behavior.
//         let mutable = shared as *const i32 as *mut i32;
//         *mutable = 20;
//     }
// }

// fn main() {
//     unsafe { *(0 as *const u8) };
//     unsafe { *(1 as *const u8) };
//     unsafe {
//         *(2 as *const u8);
//         let x = 5;
//     };
// }

unsafe fn ub_pointer() {
    let x = MaybeUninit::<u8>::uninit();
    let valid: u8 = unsafe { x.assume_init() };
}
