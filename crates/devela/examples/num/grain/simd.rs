#!/usr/bin/env -S rust-script -t nightly -c
//! devela/examples/num/grain/simd.rs
//!
//! ```cargo
//! [package]
//! name = "simd"
//! description = "test different APIS of the lane types"
//!
//! [features]
//! default = ["dep_wide"]
//! dep_wide = ["devela/dep_wide"]
//!
//! [dependencies.devela]
//! path = "../../.."
//! ```
//
// To enable portable_simd API run:
// ```sh
// RUSTFLAGS="--cfg nightly_simd" ./simd.rs
// ```

#![allow(unexpected_cfgs)]
#![cfg_attr(nightly_simd, feature(portable_simd))]

use devela::lane;

fn main() {
    lane!(auto TestLane4 lanes(4); signed(i32); float(f32););

    // auto
    let mut i1 = TestLane4::<i32>::splat(10);
    let i2 = TestLane4::<i32>::splat(20);
    i1.add_assign(i2);
    println!("auto: {i1:?}");

    // _plain
    let mut i1 = TestLane4::<i32>::splat(10);
    i1.add_assign_plain(i2);
    println!("plain: {i1:?}");

    // _core_simd
    #[cfg(nightly_simd)]
    {
        let mut i1 = TestLane4::<i32>::splat(10);
        i1.add_assign_core_simd(i2);
        println!("core_simd: {i1:?}");
    }

    // _dep_wide
    #[cfg(feature = "dep_wide")]
    {
        let mut i1 = TestLane4::<i32>::splat(10);
        i1.add_assign_dep_wide(i2);
        println!("dep_wide: {i1:?}");
    }
}
