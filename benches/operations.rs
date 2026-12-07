//! A module containing benchmarks for single operations.
//!
//! This is helpful for improving the performance of individual functions.

use crate::utils::bench_for_types;

bench_for_types!(
    inverse,
    |t: &mut Object| *t = t.inverse(),
    {ggmath, glam}::{matrix, affine, projective, rotor}::{float},
    {ggmath}::{rot2}::{float},
);
bench_for_types!(
    inverse,
    |t: &mut Object| *t = Object::new(t.x, -t.y),
    {glam}::{rot2}::{float},
);

bench_for_types!(
    transpose,
    |t: &mut Object| *t = t.transpose(),
    {ggmath, glam}::{matrix}::{float},
);

bench_for_types!(
    mul,
    |(a, b): &mut (Object, Object)| *a *= *b,
    {ggmath, glam}::{matrix, affine, projective, rotor}::{float},
    {ggmath}::{rot2}::{float},
);
bench_for_types!(
    mul,
    |(a, b): &mut (Object, Object)| *a = a.rotate(*b),
    {glam}::{rot2}::{float},
);
