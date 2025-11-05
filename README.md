# Rust/C interop playground

Nothing very fancy - just a trial of getting C and Rust code working together.

Currently working:
- project/build setup using meson
- `main` implemented in C
- safe Rust object access from C using u64 object IDs
- bidirectional call-through: C API -> Rust logic layer -> low-level C backend

Currently this is focused on single-thread use and takes some liberties (such as `static mut` usage) accordingly.
