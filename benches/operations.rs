//! A module containing benchmarks for single operations.
//!
//! This is helpful for improving the performance of individual functions.

use crate::{
    BATCH_LEN,
    utils::{bench, bench_for_types},
};

// inverse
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

// transpose
bench_for_types!(
    transpose,
    |t: &mut Object| *t = t.transpose(),
    {ggmath, glam}::{matrix}::{float},
);

// transformation mul transformation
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

// point mul transformation
bench_for_types!(
    point_mul,
    |(a, b): &mut (Vector, Object)| *a *= *b,
    {ggmath}::{matrix, rot2, rotor}::{float},
);
bench_for_types!(
    point_mul,
    |(a, b): &mut (Vector, Object)| *a = b.transform_point(*a),
    {ggmath}::{affine, projective}::{float},
);
bench_for_types!(
    point_mul,
    |(a, b): &mut (Vector, Object)| *a = *b * *a,
    {glam}::{matrix, rotor}::{float},
);
bench_for_types!(
    point_mul,
    |(a, b): &mut (Vector, Object)| *a = a.rotate(*b),
    {glam}::{rot2}::{float},
);
bench_for_types!(
    point_mul,
    |(a, b): &mut (Vector, Object)| *a = b.transform_point2(*a),
    {glam}::{affine2, proj2}::{float},
);
bench!(glam_affine3a_f32_point_mul, |(a, b): &mut (
    glam::Vec3A,
    glam::Affine3A
)| *a = b.transform_point3a(*a));
bench!(glam_affine3u_f32_point_mul, |(a, b): &mut (
    glam::Vec3,
    glam::Affine3
)| *a = b.transform_point3(*a));
bench!(glam_affine3u_f64_point_mul, |(a, b): &mut (
    glam::DVec3,
    glam::DAffine3
)| *a = b.transform_point3(*a));
bench!(glam_proj3a_f32_point_mul, |(a, b): &mut (
    glam::Vec3A,
    glam::Mat4
)| *a = b.transform_point3a(*a));
bench!(glam_proj3u_f64_point_mul, |(a, b): &mut (
    glam::DVec3,
    glam::DMat4
)| *a = b.transform_point3(*a));

// vector mul transformation
bench_for_types!(
    vector_mul,
    |(a, b): &mut (Vector, Object)| *a *= *b,
    {ggmath}::{matrix, rot2, rotor}::{float},
);
bench_for_types!(
    vector_mul,
    |(a, b): &mut (Vector, Object)| *a = b.transform_vector(*a),
    {ggmath}::{affine, projective}::{float},
);
bench_for_types!(
    vector_mul,
    |(a, b): &mut (Vector, Object)| *a = *b * *a,
    {glam}::{matrix, rotor}::{float},
);
bench_for_types!(
    vector_mul,
    |(a, b): &mut (Vector, Object)| *a = a.rotate(*b),
    {glam}::{rot2}::{float},
);
bench_for_types!(
    vector_mul,
    |(a, b): &mut (Vector, Object)| *a = b.transform_vector2(*a),
    {glam}::{affine2, proj2}::{float},
);
bench!(glam_affine3a_f32_vector_mul, |(a, b): &mut (
    glam::Vec3A,
    glam::Affine3A
)| *a =
    b.transform_vector3a(*a));
bench!(glam_affine3u_f32_vector_mul, |(a, b): &mut (
    glam::Vec3,
    glam::Affine3
)| *a =
    b.transform_vector3(*a));
bench!(glam_affine3u_f64_vector_mul, |(a, b): &mut (
    glam::DVec3,
    glam::DAffine3
)| *a =
    b.transform_vector3(*a));
bench!(glam_proj3a_f32_vector_mul, |(a, b): &mut (
    glam::Vec3A,
    glam::Mat4
)| *a = b.transform_vector3a(*a));
bench!(glam_proj3u_f64_vector_mul, |(a, b): &mut (
    glam::DVec3,
    glam::DMat4
)| *a = b.transform_vector3(*a));

// point mul transformation batched
bench_for_types!(
    point_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a *= *b },
    work_factor = BATCH_LEN,
    {ggmath}::{matrix, rot2, rotor}::{float},
);
bench_for_types!(
    point_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = b.transform_point(*a) },
    work_factor = BATCH_LEN,
    {ggmath}::{affine, projective}::{float},
);
bench_for_types!(
    point_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = *b * *a },
    work_factor = BATCH_LEN,
    {glam}::{matrix, rotor}::{float},
);
bench_for_types!(
    point_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = a.rotate(*b) },
    work_factor = BATCH_LEN,
    {glam}::{rot2}::{float},
);
bench_for_types!(
    point_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = b.transform_point2(*a) },
    work_factor = BATCH_LEN,
    {glam}::{affine2, proj2}::{float},
);
bench!(
    glam_affine3a_f32_point_mul_batched,
    |(a, b): &mut ([glam::Vec3A; BATCH_LEN], glam::Affine3A)| for a in a {
        *a = b.transform_point3a(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_affine3u_f32_point_mul_batched,
    |(a, b): &mut ([glam::Vec3; BATCH_LEN], glam::Affine3)| for a in a {
        *a = b.transform_point3(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_affine3u_f64_point_mul_batched,
    |(a, b): &mut ([glam::DVec3; BATCH_LEN], glam::DAffine3)| for a in a {
        *a = b.transform_point3(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_proj3a_f32_point_mul_batched,
    |(a, b): &mut ([glam::Vec3A; BATCH_LEN], glam::Mat4)| for a in a {
        *a = b.transform_point3a(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_proj3u_f64_point_mul_batched,
    |(a, b): &mut ([glam::DVec3; BATCH_LEN], glam::DMat4)| for a in a {
        *a = b.transform_point3(*a)
    },
    work_factor = BATCH_LEN,
);

// vector mul transformation batched
bench_for_types!(
    vector_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a *= *b },
    work_factor = BATCH_LEN,
    {ggmath}::{matrix, rot2, rotor}::{float},
);
bench_for_types!(
    vector_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = b.transform_vector(*a) },
    work_factor = BATCH_LEN,
    {ggmath}::{affine, projective}::{float},
);
bench_for_types!(
    vector_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = *b * *a },
    work_factor = BATCH_LEN,
    {glam}::{matrix, rotor}::{float},
);
bench_for_types!(
    vector_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = a.rotate(*b) },
    work_factor = BATCH_LEN,
    {glam}::{rot2}::{float},
);
bench_for_types!(
    vector_mul_batched,
    |(a, b): &mut ([Vector; BATCH_LEN], Object)| for a in a { *a = b.transform_vector2(*a) },
    work_factor = BATCH_LEN,
    {glam}::{affine2, proj2}::{float},
);
bench!(
    glam_affine3a_f32_vector_mul_batched,
    |(a, b): &mut ([glam::Vec3A; BATCH_LEN], glam::Affine3A)| for a in a {
        *a = b.transform_vector3a(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_affine3u_f32_vector_mul_batched,
    |(a, b): &mut ([glam::Vec3; BATCH_LEN], glam::Affine3)| for a in a {
        *a = b.transform_vector3(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_affine3u_f64_vector_mul_batched,
    |(a, b): &mut ([glam::DVec3; BATCH_LEN], glam::DAffine3)| for a in a {
        *a = b.transform_vector3(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_proj3a_f32_vector_mul_batched,
    |(a, b): &mut ([glam::Vec3A; BATCH_LEN], glam::Mat4)| for a in a {
        *a = b.transform_vector3a(*a)
    },
    work_factor = BATCH_LEN,
);
bench!(
    glam_proj3u_f64_vector_mul_batched,
    |(a, b): &mut ([glam::DVec3; BATCH_LEN], glam::DMat4)| for a in a {
        *a = b.transform_vector3(*a)
    },
    work_factor = BATCH_LEN,
);
