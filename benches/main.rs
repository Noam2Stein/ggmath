//! A benchmark suite for [`ggmath`].
//!
//! Using the [`bench!`] macro, benchmarks compare the performance of
//! aligned vs unaligned, [`ggmath`] vs [`glam`] and AoS vs SoA.
//!
//! Benchmarks are seperated into [`operations`] and [`workloads`].
//! Note that benchmarks from both categories are micro-benchmarks, which can
//! have misleading results.
//!
//! The constants below can be modified to benchmark different scenarios.

mod operations;
mod workloads;

/// Controls the [`divan`] parameter [`sample_count`] for all benchmarks.
///
/// [`sample_count`]: https://docs.rs/divan/latest/divan/attr.bench.html#sample_count
const SAMPLE_COUNT: u32 = 100;

/// Controls the [`divan`] parameter [`sample_size`] for all benchmarks.
///
/// [`sample_size`]: https://docs.rs/divan/latest/divan/attr.bench.html#sample_size
const SAMPLE_SIZE: u32 = 100;

/// Benchmarks operate on arrays of inputs and outputs. This contols the number
/// of elements in those arrays.
///
/// For SoA functions, this length is divided by the lane count in order to
/// benchmark a consistent amount of data.
const ARRAY_LEN: usize = 20_000;

/// The number of values batched together in batch-operation benchmarks.
///
/// For example, multiplying multiple vectors by the same matrix.
const BATCH_LEN: usize = 20;

fn main() {
    divan::main();
}

mod bench_macro {
    use ggmath::{Affine, Alignment, Dim, Element, Mask, Matrix, TwoThreeOrFour, Vector};
    use rand::{RngExt, SeedableRng, rngs::StdRng};
    use wide::{f32x4, f32x8, f64x4};

    use std::hint::black_box;

    use divan::Bencher;

    use crate::ARRAY_LEN;

    /// Benchmarks a functions by reading and writing into an array.
    ///
    /// ```ignore
    /// bench!({benchmark-name}, {function-path-or-closure-expression});
    /// ```
    #[macro_export(local_inner_macros)]
    macro_rules! bench {
    ($name:ident, $f:expr $(,)?) => {
        #[divan::bench(
            sample_count = $crate::SAMPLE_COUNT,
            sample_size = $crate::SAMPLE_SIZE,
        )]
        fn $name(bencher: divan::Bencher) {
            $crate::bench_macro::bench_helper(bencher, $f);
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
                    $crate::bench_macro::bench_helper(bencher, $f);
                }
            )*
        }
    };
}

    #[doc(hidden)]
    #[expect(private_bounds)]
    pub fn bench_helper<F, I, O>(bencher: Bencher, f: F)
    where
        F: VariadicFn<I, O>,
        I: BenchIo,
        O: BenchIo,
    {
        const {
            assert!(I::LANES == O::LANES);
        }

        let inputs = Box::from_iter(random_iter::<I>().take(ARRAY_LEN / I::LANES));
        let mut outputs = Box::from_iter(random_iter::<O>().take(ARRAY_LEN / I::LANES));

        for _ in 0..ARRAY_LEN / I::LANES {
            let inputs = black_box(&inputs);
            let outputs = black_box(&mut outputs);

            for (input, output) in inputs.iter().copied().zip(outputs.iter_mut()) {
                *output = f.invoke(input);
            }

            black_box(inputs);
            black_box(outputs);
        }

        bencher.bench_local(|| {
            let inputs = black_box(&inputs);
            let outputs = black_box(&mut outputs);

            for (input, output) in inputs.iter().copied().zip(outputs.iter_mut()) {
                *output = f.invoke(input);
            }

            black_box(inputs);
            black_box(outputs);
        });

        black_box(inputs);
        black_box(outputs);
    }

    trait VariadicFn<I, O>: Copy {
        fn invoke(self, input: I) -> O;
    }

    impl<F, I0, O> VariadicFn<(I0,), O> for F
    where
        F: Copy + Fn(I0) -> O,
    {
        #[inline(always)]
        fn invoke(self, input: (I0,)) -> O {
            self(input.0)
        }
    }

    impl<F, I0, I1, O> VariadicFn<(I0, I1), O> for F
    where
        F: Copy + Fn(I0, I1) -> O,
    {
        #[inline(always)]
        fn invoke(self, input: (I0, I1)) -> O {
            self(input.0, input.1)
        }
    }

    impl<F, I0, I1, I2, O> VariadicFn<(I0, I1, I2), O> for F
    where
        F: Copy + Fn(I0, I1, I2) -> O,
    {
        #[inline(always)]
        fn invoke(self, input: (I0, I1, I2)) -> O {
            self(input.0, input.1, input.2)
        }
    }

    impl<F, I0, I1, I2, I3, O> VariadicFn<(I0, I1, I2, I3), O> for F
    where
        F: Copy + Fn(I0, I1, I2, I3) -> O,
    {
        #[inline(always)]
        fn invoke(self, input: (I0, I1, I2, I3)) -> O {
            self(input.0, input.1, input.2, input.3)
        }
    }

    fn random_iter<T>() -> impl Iterator<Item = T>
    where
        T: BenchIo,
    {
        let mut rng = StdRng::from_seed([
            45, 12, 90, 120, 102, 15, 162, 12, 36, 78, 250, 125, 195, 104, 26, 75, 28, 68, 11, 16,
            104, 45, 12, 90, 120, 102, 15, 162, 12, 89, 192, 53,
        ]);

        std::iter::from_fn(move || Some(T::random(&mut rng)))
    }

    trait BenchIo: Copy {
        const LANES: usize;

        fn random(rng: &mut StdRng) -> Self;
    }

    macro_rules! primitive_impl {
        ($T:ident) => {
            impl BenchIo for $T {
                const LANES: usize = 1;

                fn random(rng: &mut StdRng) -> Self {
                    rng.random()
                }
            }
        };
    }
    primitive_impl!(f32);
    primitive_impl!(f64);
    primitive_impl!(bool);

    impl<T, const N: usize> BenchIo for [T; N]
    where
        T: BenchIo,
    {
        const LANES: usize = T::LANES;

        fn random(rng: &mut StdRng) -> Self {
            std::array::from_fn(|_| T::random(rng))
        }
    }

    impl<T0> BenchIo for (T0,)
    where
        T0: BenchIo,
    {
        const LANES: usize = T0::LANES;

        fn random(rng: &mut StdRng) -> Self {
            (T0::random(rng),)
        }
    }

    impl<T0, T1> BenchIo for (T0, T1)
    where
        T0: BenchIo,
        T1: BenchIo,
    {
        const LANES: usize = T0::LANES;

        fn random(rng: &mut StdRng) -> Self {
            const {
                assert!(T0::LANES == T1::LANES);
            }

            (T0::random(rng), T1::random(rng))
        }
    }

    impl<T0, T1, T2> BenchIo for (T0, T1, T2)
    where
        T0: BenchIo,
        T1: BenchIo,
        T2: BenchIo,
    {
        const LANES: usize = T0::LANES;

        fn random(rng: &mut StdRng) -> Self {
            const {
                assert!(T0::LANES == T1::LANES);
                assert!(T1::LANES == T2::LANES);
            }

            (T0::random(rng), T1::random(rng), T2::random(rng))
        }
    }

    impl<T0, T1, T2, T3> BenchIo for (T0, T1, T2, T3)
    where
        T0: BenchIo,
        T1: BenchIo,
        T2: BenchIo,
        T3: BenchIo,
    {
        const LANES: usize = T0::LANES;

        fn random(rng: &mut StdRng) -> Self {
            const {
                assert!(T0::LANES == T1::LANES);
                assert!(T1::LANES == T2::LANES);
                assert!(T2::LANES == T3::LANES);
            }

            (
                T0::random(rng),
                T1::random(rng),
                T2::random(rng),
                T3::random(rng),
            )
        }
    }

    impl<const N: usize, T, A: Alignment> BenchIo for Vector<N, T, A>
    where
        Dim<N>: TwoThreeOrFour,
        T: Element + BenchIo,
    {
        const LANES: usize = T::LANES;

        fn random(rng: &mut StdRng) -> Self {
            Self::from_fn(|_| T::random(rng))
        }
    }

    impl<const N: usize, T, A: Alignment> BenchIo for Matrix<N, T, A>
    where
        Dim<N>: TwoThreeOrFour,
        T: Element + BenchIo,
    {
        const LANES: usize = T::LANES;

        fn random(rng: &mut StdRng) -> Self {
            Self::from_row_fn(|_| Vector::random(rng))
        }
    }

    impl<const N: usize, T, A: Alignment> BenchIo for Mask<N, T, A>
    where
        Dim<N>: TwoThreeOrFour,
        T: Element,
    {
        const LANES: usize = 1;

        fn random(rng: &mut StdRng) -> Self {
            Self::from_fn(|_| bool::random(rng))
        }
    }

    impl<const N: usize, T, A: Alignment> BenchIo for Affine<N, T, A>
    where
        Dim<N>: TwoThreeOrFour,
        T: Element + BenchIo,
    {
        const LANES: usize = T::LANES;

        fn random(rng: &mut StdRng) -> Self {
            Self::from_row_fn(|_| Vector::random(rng))
        }
    }

    macro_rules! glam_vector_impl {
        ($T:ty) => {
            impl BenchIo for $T {
                const LANES: usize = 1;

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

    macro_rules! glam_matrix_impl {
        ($T:ty) => {
            impl BenchIo for $T {
                const LANES: usize = 1;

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

    macro_rules! wide_impl {
        ($LANES:literal, $Wide:ident) => {
            impl BenchIo for $Wide {
                const LANES: usize = $LANES;

                fn random(rng: &mut StdRng) -> Self {
                    Self::new(rng.random())
                }
            }
        };
    }
    wide_impl!(4, f32x4);
    wide_impl!(4, f32x8);
    wide_impl!(4, f64x4);
}
