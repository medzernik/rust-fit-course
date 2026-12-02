mod add_ffi;
pub use add_ffi::Point;

mod snappy_ffi;
pub use snappy_ffi::*;

pub fn add_points(a: &Point, b: &Point) -> add_ffi::Point {
    unsafe {
        // we trust the c programmer with all our heart
        add_ffi::add_points(a, b)
    }
}
