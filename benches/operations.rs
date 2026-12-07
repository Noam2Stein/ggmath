//! A module containing benchmarks for single operations.
//!
//! This is helpful for improving the performance of individual functions.

use crate::utils::operation_benches;

operation_benches!(
    inverse,
    libraries = ["ggmath"],
    objects = ["matrix", "affine", "projective", "rot2", "rotor"],
    element_types = ["float"],
    |t: &mut Object| *t = t.inverse(),
);
operation_benches!(
    inverse,
    libraries = ["glam"],
    objects = ["matrix", "affine", "projective", "rotor"],
    element_types = ["float"],
    |t: &mut Object| *t = t.inverse(),
);
operation_benches!(
    inverse,
    libraries = ["glam"],
    objects = ["rot2"],
    element_types = ["float"],
    |t: &mut Object| *t = Object::new(t.x, -t.y),
);

operation_benches!(
    transpose,
    libraries = ["ggmath", "glam"],
    objects = ["matrix"],
    element_types = ["float"],
    |t: &mut Object| *t = t.transpose(),
);

operation_benches!(
    mul,
    libraries = ["ggmath"],
    objects = ["matrix", "affine", "projective", "rot2", "rotor"],
    element_types = ["float"],
    |(a, b): &mut (Object, Object)| *a *= *b,
);
operation_benches!(
    mul,
    libraries = ["glam"],
    objects = ["matrix", "affine", "projective", "rotor"],
    element_types = ["float"],
    |(a, b): &mut (Object, Object)| *a *= *b,
);
operation_benches!(
    mul,
    libraries = ["glam"],
    objects = ["rot2"],
    element_types = ["float"],
    |(a, b): &mut (Object, Object)| *a = a.rotate(*b),
);
