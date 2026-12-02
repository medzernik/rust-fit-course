---
title: unsafe & FFI
author: Matej & David
options:
  implicit_slide_ends: true
---

News
===

<!-- incremental_lists: true -->
- Rust hotfix 1.100.1
- Advent of Code!!!
- Some questions:
  - What did you learn?
  - What did you like the most?
  - What did you like the least?
  - What should the exam and classifications look like?

Unsafe
===
Using `unsafe` blocks. Unsafe blocks give you the following:

<!-- incremental_lists: true -->
- you can call functions marked as `unsafe`
- you can *dereference* raw pointers
- you can access fields of the `union` type
- you can access mutable static variables
- you can access mutable *and immutable* functions and variables defined in `extern`

<!-- pause -->

> [!CAUTION]
> You must adhere to rust's memory management rules when using unsafe functions.

<!-- pause -->

> [!IMPORTANT]
> When using unsafe, the goal is to create a safe checked interface for others to use. Rust is built in unsafe.


Safety Requirements
===
<!-- incremental_lists: true -->
- Programs must not read uninitialized memory
- The program must not create invalid primitive values:
  - References, boxes, or fn pointers that are null,
  - bool values that are not either a 0 or 1,
  - enum values with invalid discriminant values,
  - char values that are not valid, nonsurrogate Unicode code points,
  - str values that are not well-formed UTF-8,
  - Fat pointers with invalid vtables/slice lengths,
  - Any value of the “never” type, written !, for functions that don’t return.
- No reference may outlive its referent; shared access is read-only access; and mutable access is exclusive access.
- The program must not dereference null, incorrectly aligned, or dangling pointers.
- The program must not use a pointer to access memory outside the allocation with which the pointer is associated.
- The program must be free of data races.
- The program must not unwind across a call made from another language, via the foreign function interface.
- If the program uses any unsafe standard library features, it must comply with their contracts.

Unsafe Traits
===
- Some traits are marker traits but require to be `unsafe`.
- Example includes: `Send`, `Sync`, `Zeroable` from the `bytemuck` crate.

```rust
struct VerySafeVeryMultithreaded {
    data: Vec<u32>,
}
unsafe impl Send for VerySafeVeryMultithreaded {};
```


Raw Pointers
===
<!-- incremental_lists: true -->
 - `*mut T`
 - `*const T`
 - Raw pointers are fat pointers, they do include length and other metadata
 - `.` operator does not implicitly dereference raw pointers
 - Raw pointers do not implicitly implement `Deref` trait
 - Comparison operators `==` and others implicitly compare addresses instead of values
 - Hashing a raw pointer results in a hash of the address, not the value
 - `std::fmt::Display` follows references, but not raw pointers
 - `as` operator permits conversions between raw pointer types or from references into raw pointers:
  - you cannot create a reference using `as` from a raw pointer.
    - this is a very dangerous operation, these references have unconstrained lifetime and rules apply.

```rust
&vec![42_u8] as *const Vec<u8> as *const String;
```

Raw Pointer Safety
===
These rules should feel familiar from C/C++:

<!-- incremental_lists: true -->
- Dereferencing null pointers or dangling pointers is undefined behavior.
- Dereferencing pointers that are not properly aligned for their referent type is undefined behavior.
- Reading uninitialized memory is always undefined behavior.
- Assigning to uninitialized memory, *ptr = value, is undefined behavior.
- You may borrow values out of a dereferenced raw pointer only if doing so obeys the rules for reference safety
  - no reference may outlive its referent,
  - shared access is read-only access,
  - and mutable access is exclusive access.
- You may *use* a raw pointer’s referent only if it is a well-formed value of its type.
  - example: you must ensure that dereferencing a *const char yields a proper, nonsurrogate Unicode code point.
- If you *assign* to a raw pointer’s referent, you must not violate the invariants of any type of which the referent is a part.
  - example: if you have a *mut u8 pointing to a byte of a String, you may only store values in that u8 that leave the String holding well-formed UTF-8.
- A pointer’s add and sub methods must only be used to produce new pointers within the same variable or heap allocation, or one byte past the end. Going outside the bounds of the allocation is undefined behavior.
- if you do pointer arithmetic by converting a pointer to an integer, doing arithmetic on the integer, and then converting it back to a pointer, the result must point into the same allocation.
  - If it doesn’t, dereferencing it is undefined behavior.


Example: RefWithFlag
===

```rust
pub struct RefWithFlag<'a, T> {
    ptr_and_bit: *const T,
    behaves_like: PhantomData<&'a T>, // occupies no space
}
impl<'a, T: 'a> RefWithFlag<'a, T> {
    pub fn new(ptr: &'a T, flag: bool) -> Self {
        const {
            assert!(align_of::<T>().is_multiple_of(2));
        }
        let ptr = ptr as *const T;
        RefWithFlag {
            ptr_and_bit: ptr.map_addr(|addr| addr | flag as usize),
            behaves_like: PhantomData,
        }
    }
    pub fn get_ref(&self) -> &'a T {
        let ptr = self.ptr_and_bit.map_addr(|addr| addr & !1);
        // SAFETY: We have just recreated the original `ptr` from the constructor.
        // Now we will reborrow the original reference. We know the value is still
        // there, since the original reference had lifetime 'a, and borrows
        // prevent moves and drops. (We know 'a hasn't expired; Rust ensures that
        // no lifetime in scope is ever expired. It's an error to call this
        // method on `self` after the 'a in its type expires.)
        unsafe { &*ptr }
    }
    pub fn get_flag(&self) -> bool {
        self.ptr_and_bit.addr() & 1 != 0
    }
}
```

Null Pointers
===
`std::ptr::null<T>` to get a null pointer.

FFI
===
Foreign Function Interface
- is easy(-ish),
- can go both ways
  - use (compiled artifacts from) <XYZ> code in Rust
  - use (compiled artifacts from) Rust code in <XYZ>
  - <XYZ> can be any lang, although most often it is C
- `unsafe` as we can't guarantee what is on the "other side".

Build scripts
===
Scripts in Rust code that run _after_ dependencies are built and _before_ the project is built.

- Run on the dev machine (`std` available even when we target `no_std`).
- Used for:
  - compiling your FFI code
  - linking to already compiled code
  - changing how the `rustc` runs
  - changing how the linker runs
  - codegen (e.g. codegen from OpenAPI, AsyncAPI, protobuf)
- `cargo` sets a bunch of ENV vars we can use in the build script (path to `Cargo.toml`, path to output dir)

Resources on FFI and build scritps
===
- https://doc.rust-lang.org/nomicon/ffi.html
- https://docs.rust-embedded.org/book/interoperability/index.html
- https://doc.rust-lang.org/cargo/reference/build-scripts.html
- https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-build-scripts
