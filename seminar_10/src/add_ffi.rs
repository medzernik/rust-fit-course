#[repr(C)]
#[derive(Debug)]
pub struct Point {
    pub x: core::ffi::c_float,
    pub y: core::ffi::c_float,
}

unsafe extern "C" {
    pub unsafe fn add_points(a: *const Point, b: *const Point) -> Point;
}
