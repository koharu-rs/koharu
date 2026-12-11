//! stable-diffusion.cpp's C API, resolved from the runtime's build when `load`
//! is called. The header is copied verbatim from `COMMIT`.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unpredictable_function_pointer_comparisons,
    clippy::all
)]

/// The koharu-rs/diffusion release built from `COMMIT`.
pub const RELEASE: &str = "master-1221-9e2415c";

/// The stable-diffusion.cpp commit the header comes from.
pub const COMMIT: &str = "9e2415c";

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
