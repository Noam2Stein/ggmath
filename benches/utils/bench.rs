use ggmath::{
    Affine, Alignment, Dim, Element, Mask, Matrix, Projective, Rotation2, Rotor, TwoThreeOrFour,
    Vector,
};
use rand::{RngExt, SeedableRng, rngs::StdRng};
use wide::{f32x4, f32x8, f64x2, f64x4};

use std::hint::black_box;

use divan::Bencher;

/// Benchmarks a function by reading and writing into an array.
///
/// ```ignore
/// bench!({benchmark-name}, {function-path-or-closure-expression});
/// ```
macro_rules! bench {
    ($name:ident, $f:expr $(, work_factor = $work_factor:expr)? $(,)?) => {
        #[divan::bench(sample_count = $crate::SAMPLE_COUNT, sample_size = $crate::SAMPLE_SIZE)]
        fn $name(bencher: divan::Bencher) {
            $crate::utils::bench_helper(bencher, $f, 1 $(* $work_factor)?);
        }
    };

    // TODO: remove the old benchmarks and this macro arm
    ($fn_name:ident, $(($type_name:ident, $f:expr)),* $(,)?) => {
        mod $fn_name {
            use super::*;

            $(
                #[divan::bench(
                    sample_count = $crate::SAMPLE_COUNT,
                    sample_size = $crate::SAMPLE_SIZE,
                )]
                fn $type_name(bencher: divan::Bencher) {
                    $crate::utils::bench_helper(bencher, $f, 1);
                }
            )*
        }
    };
}
pub(crate) use bench;

use crate::ARRAY_LEN;

#[doc(hidden)]
#[expect(private_bounds)]
pub fn bench_helper<Storage>(bencher: Bencher, f: impl Fn(&mut Storage), work_factor: usize)
where
    Storage: BenchStorage,
{
    let lanes = Storage::LANES.unwrap_or(1);
    let mut storage = black_box(Box::from_iter(
        random_iter::<Storage>().take(ARRAY_LEN / work_factor / lanes),
    ));

    for storage in &mut storage {
        f(storage);
    }

    bencher.bench_local(|| {
        for storage in black_box(&mut storage) {
            f(storage);
        }
    });

    black_box(storage);
}

fn random_iter<T>() -> impl Iterator<Item = T>
where
    T: BenchStorage,
{
    let mut rng = StdRng::from_seed([
        45, 12, 90, 120, 102, 15, 162, 12, 36, 78, 250, 125, 195, 104, 26, 75, 28, 68, 11, 16, 104,
        45, 12, 90, 120, 102, 15, 162, 12, 89, 192, 53,
    ]);

    std::iter::from_fn(move || Some(T::random(&mut rng)))
}

trait BenchStorage: Copy {
    const LANES: Option<usize>;

    fn random(rng: &mut StdRng) -> Self;
}

macro_rules! primitive_impl {
    ($T:ident) => {
        impl BenchStorage for $T {
            const LANES: Option<usize> = Some(1);

            fn random(rng: &mut StdRng) -> Self {
                rng.random()
            }
        }
    };
}
primitive_impl!(f32);
primitive_impl!(f64);
primitive_impl!(bool);

impl<T, const N: usize> BenchStorage for [T; N]
where
    T: BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        std::array::from_fn(|_| T::random(rng))
    }
}

macro_rules! variadic {
    ($($T:ident),*) => {
        impl<$($T),*> BenchStorage for ($($T,)*)
        where
            $($T: BenchStorage,)*
        {
            #[allow(unused_labels)]
            const LANES: Option<usize> = 'lanes: {
                $(if let Some(result) = $T::LANES {
                    break 'lanes Some(result);
                })*
                None
            };

            fn random(#[allow(unused_variables)] rng: &mut StdRng) -> Self {
                #[allow(clippy::unused_unit)]
                ($($T::random(rng),)*)
            }
        }
    };
}
variadic!();
variadic!(T0);
variadic!(T0, T1);
variadic!(T0, T1, T2);
variadic!(T0, T1, T2, T3);
variadic!(T0, T1, T2, T3, T4);

impl<const N: usize, T, A: Alignment> BenchStorage for Vector<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_fn(|_| T::random(rng))
    }
}

impl<const N: usize, T, A: Alignment> BenchStorage for Matrix<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_row_fn(|_| Vector::random(rng))
    }
}

impl<const N: usize, T, A: Alignment> BenchStorage for Mask<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: Element,
{
    const LANES: Option<usize> = Some(1);

    fn random(rng: &mut StdRng) -> Self {
        Self::from_fn(|_| bool::random(rng))
    }
}

impl<const N: usize, T, A: Alignment> BenchStorage for Affine<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_row_fn(|_| Vector::random(rng))
    }
}

impl<T, A: Alignment> BenchStorage for Projective<2, T, A>
where
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_row_fn(|_| BenchStorage::random(rng))
    }
}

impl<T, A: Alignment> BenchStorage for Projective<3, T, A>
where
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_row_fn(|_| BenchStorage::random(rng))
    }
}

impl<T, A: Alignment> BenchStorage for Rotation2<T, A>
where
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_vector(BenchStorage::random(rng))
    }
}

impl<T, A: Alignment> BenchStorage for Rotor<3, T, A>
where
    T: Element + BenchStorage,
{
    const LANES: Option<usize> = T::LANES;

    fn random(rng: &mut StdRng) -> Self {
        Self::from_vector(BenchStorage::random(rng))
    }
}

macro_rules! glam_vector_impl {
    ($T:ty) => {
        impl BenchStorage for $T {
            const LANES: Option<usize> = Some(1);

            fn random(rng: &mut StdRng) -> Self {
                Self::from_array(rng.random())
            }
        }
    };
}
glam_vector_impl!(glam::Vec2);
glam_vector_impl!(glam::Vec3);
glam_vector_impl!(glam::Vec3A);
glam_vector_impl!(glam::Vec4);
glam_vector_impl!(glam::BVec2);
glam_vector_impl!(glam::BVec3);
glam_vector_impl!(glam::BVec3A);
glam_vector_impl!(glam::BVec4);
glam_vector_impl!(glam::BVec4A);
glam_vector_impl!(glam::Quat);
glam_vector_impl!(glam::DVec2);
glam_vector_impl!(glam::DVec3);
glam_vector_impl!(glam::DVec4);
glam_vector_impl!(glam::DQuat);

macro_rules! glam_matrix_impl {
    ($T:ty) => {
        impl BenchStorage for $T {
            const LANES: Option<usize> = Some(1);

            fn random(rng: &mut StdRng) -> Self {
                Self::from_cols_array(&rng.random())
            }
        }
    };
}
glam_matrix_impl!(glam::Mat2);
glam_matrix_impl!(glam::Mat3);
glam_matrix_impl!(glam::Mat3A);
glam_matrix_impl!(glam::Mat4);
glam_matrix_impl!(glam::Affine2);
glam_matrix_impl!(glam::Affine3);
glam_matrix_impl!(glam::Affine3A);
glam_matrix_impl!(glam::DMat2);
glam_matrix_impl!(glam::DMat3);
glam_matrix_impl!(glam::DMat4);
glam_matrix_impl!(glam::DAffine2);
glam_matrix_impl!(glam::DAffine3);

macro_rules! wide_impl {
    ($LANES:literal, $Wide:ident) => {
        impl BenchStorage for $Wide {
            const LANES: Option<usize> = Some($LANES);

            fn random(rng: &mut StdRng) -> Self {
                Self::new(rng.random())
            }
        }
    };
}
wide_impl!(4, f32x4);
wide_impl!(8, f32x8);
wide_impl!(2, f64x2);
wide_impl!(4, f64x4);
