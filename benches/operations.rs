//! A module containing benchmarks for single operations.
//!
//! This is helpful for improving the performance of individual functions.

use crate::bench;

mod f32;

bench!(ggmath_mat2u_f32_inverse, |t: ggmath::Mat2<f32>| t.inverse());
