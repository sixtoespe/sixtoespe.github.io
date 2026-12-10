// Marvel Warsim 3D engine - Rust compiled to WebAssembly.
#![cfg_attr(sandbox, feature(no_core, lang_items, rustc_attrs, auto_traits))]
#![cfg_attr(sandbox, no_core)]
#![cfg_attr(not(sandbox), no_std)]
#![no_main]
#![allow(internal_features, dead_code, static_mut_refs, unused_unsafe, unused_assignments, unused_mut, unused_parens, non_upper_case_globals)]

#[cfg(sandbox)]
mod lang;

#[cfg(not(sandbox))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! { loop {} }

mod math;
mod mesh;
mod raster;
mod rig;
mod game;
