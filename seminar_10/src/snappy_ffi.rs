//! https://github.com/google/snappy

#[link(name = "snappy")]
unsafe extern "C" {
    pub unsafe fn snappy_max_compressed_length(source_length: libc::size_t) -> libc::size_t;
}
