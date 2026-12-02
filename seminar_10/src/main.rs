fn main() {
    println!("Hello, world!");
}

// fn very_trustworthy(shared: &i32) {
//     unsafe {
//         // ... and breaks the rules by turning it into a mut reference
//         // via pointers. This is undefined behavior.
//         let mutable = shared as *const i32 as *mut i32;
//         *mutable = 20;
//     }
// }
