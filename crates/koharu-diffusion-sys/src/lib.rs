//! stable-diffusion.cpp's C API, resolved from the runtime's build when `load`
//! is called. The header is copied verbatim from `RELEASE`.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unpredictable_function_pointer_comparisons,
    clippy::all
)]

/// The stable-diffusion.cpp release the header comes from.
pub const RELEASE: &str = "master-1275-3bde50d";

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
