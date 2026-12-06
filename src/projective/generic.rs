use core::{
    fmt::{Debug, Display},
    hash::Hash,
    ops::{Add, Mul, Neg, Sub},
};

use crate::{
    Affine, Aligned, Alignment, Dim, Element, EqTest, Matrix, One, Projective, Rotation2,
    Unaligned, Vector, Zero,
    dim::TwoOrThree,
    utils::{specialize_23, transmute_generic, transmute_ref},
};

impl<const N: usize, T, A: Alignment> Projective<N, T, A>
where
    Dim<N>: TwoOrThree,
    T: Element + Zero,
{
    /// A projective transform with all elements set to `0`.
    ///
    /// This transforms all vectors to the zero vector.
    ///
    /// See [`IDENTITY`] for a transform that keeps all vectors unchanged.
    ///
    /// [`IDENTITY`]: Self::IDENTITY
    pub const ZERO: Self = Self::ZERO_INTERNAL_IMPL;

    /// The internal implementation of [`Self::ZERO`].
    ///
    /// Because of type system limitations, this implementation looks crazy. Use
    /// a separate constant so that IDEs do not show the implementation.
    const ZERO_INTERNAL_IMPL: Self = match N {
        // SAFETY: We are transmuting a type to itself
        2 => unsafe {
            transmute_generic::<Projective<2, T, A>, Projective<N, T, A>>(Projective::<2, T, A>(
                Matrix::<3, T, A>::ZERO,
            ))
        },
        // SAFETY: We are transmuting a type to itself
        3 => unsafe {
            transmute_generic::<Projective<3, T, A>, Projective<N, T, A>>(Projective::<3, T, A>(
                Matrix::<4, T, A>::ZERO,
            ))
        },
        _ => unreachable!(),
    };
}

impl<const N: usize, T, A: Alignment> Projective<N, T, A>
where
    Dim<N>: TwoOrThree,
    T: Element + Zero + One,
{
    /// A projective transform that keeps all vectors unchanged.
    ///
    /// This sets diagonal elements to `1` and other elements to `0`.
    pub const IDENTITY: Self = Self::IDENTITY_INTERNAL_IMPL;

    /// The implementation of [`Self::IDENTITY`].
    ///
    /// Because of type system limitations, this implementation looks crazy. Use
    /// a separate constant so that IDEs do not show the implementation.
    const IDENTITY_INTERNAL_IMPL: Self = match N {
        // SAFETY: We are transmuting a type to itself
        2 => unsafe {
            transmute_generic::<Projective<2, T, A>, Projective<N, T, A>>(Projective::<2, T, A>(
                Matrix::<3, T, A>::IDENTITY,
            ))
        },
        // SAFETY: We are transmuting a type to itself
        3 => unsafe {
            transmute_generic::<Projective<3, T, A>, Projective<N, T, A>>(Projective::<3, T, A>(
                Matrix::<4, T, A>::IDENTITY,
            ))
        },
        _ => unreachable!(),
    };
}

impl<const N: usize, T, A: Alignment> Projective<N, T, A>
where
    Dim<N>: TwoOrThree,
    T: Element,
{
    /// Creates a projective transform from a non-uniform scale.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_scale(Vec2::new(5, 6));
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(5, 0, 0),
    ///         Vec3::new(0, 6, 0),
    ///         Vec3::new(0, 0, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_scale(scale: Vector<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_scale_backend(scale))
    }

    /// Converts a projective transform to a non-uniform scale.
    ///
    /// This assumes `self` only contains scale, and translation which is
    /// ignored.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` contains anything but scale and translation (according
    /// to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(5, 0, 0),
    ///     Vec3::new(0, 6, 0),
    ///     Vec3::new(-9, -9, 1),
    /// ]);
    ///
    /// assert_eq!(t.to_scale(), Vec2::new(5, 6));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_scale(&self) -> Vector<N, T, A>
    where
        T: Debug + Zero + One + EqTest,
    {
        Matrix::<N, T, A>::from_projective(self).to_scale()
    }

    /// Creates a projective transform from a translation vector.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_translation(Vec2::new(5, 6));
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(1, 0, 0),
    ///         Vec3::new(0, 1, 0),
    ///         Vec3::new(5, 6, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_translation(translation: Vector<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_translation_backend(translation))
    }

    /// Returns the translation part of a projective transform.
    ///
    /// Even if `self` contains a projection, non-translation cells are
    /// completely ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let proj = Proj2::from_rows(&[
    ///     Vec3::new(1, 0, 0),
    ///     Vec3::new(0, 1, 0),
    ///     Vec3::new(6, 8, 1),
    /// ]);
    /// assert_eq!(proj.translation(), Vec2::new(6, 8));
    /// ```
    #[inline]
    #[must_use]
    pub fn translation(&self) -> Vector<N, T, A> {
        specialize_23!(Projective::<N, T, A>::translation_backend(self))
    }

    /// Creates a projective transform from a non-uniform scale and a
    /// translation vector.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_scale_translation(
    ///     Vec2::new(5, 6),
    ///     Vec2::new(-3, -4),
    /// );
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(5, 0, 0),
    ///         Vec3::new(0, 6, 0),
    ///         Vec3::new(-3, -4, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_scale_translation(scale: Vector<N, T, A>, translation: Vector<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_scale_translation_backend(
            scale,
            translation
        ))
    }

    /// Converts a projective transform to a non-uniform scale and a translation
    /// vector.
    ///
    /// This assumes `self` only contains scale and translation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` contains anything but scale and translation (according
    /// to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(5, 0, 0),
    ///     Vec3::new(0, 6, 0),
    ///     Vec3::new(-3, -4, 1),
    /// ]);
    ///
    /// assert_eq!(
    ///     t.to_scale_translation(),
    ///     (Vec2::new(5, 6), Vec2::new(-3, -4)),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn to_scale_translation(&self) -> (Vector<N, T, A>, Vector<N, T, A>)
    where
        T: Debug + Zero + One + EqTest,
    {
        (self.to_scale(), self.translation())
    }

    /// Creates a projective transform from a matrix.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mat2, Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_matrix(&Mat2::from_rows(&[
    ///     Vec2::new(6, 7),
    ///     Vec2::new(8, 9),
    /// ]));
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(6, 7, 0),
    ///         Vec3::new(8, 9, 0),
    ///         Vec3::new(0, 0, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_matrix(matrix: &Matrix<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_matrix_backend(matrix))
    }

    /// Converts a projective transform to a matrix.
    ///
    /// This assumes `self` contains an affine transformation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` does not contain an affine transformation (according to
    /// [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mat2, Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(6, 7, 0),
    ///     Vec3::new(8, 9, 0),
    ///     Vec3::new(-4, -4, 1),
    /// ]);
    ///
    /// assert_eq!(
    ///     t.to_matrix(),
    ///     Mat2::from_rows(&[
    ///         Vec2::new(6, 7),
    ///         Vec2::new(8, 9),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_matrix(&self) -> Matrix<N, T, A>
    where
        T: Debug + Zero + One + EqTest,
    {
        Matrix::<N, T, A>::from_projective(self)
    }

    /// Creates a projective transform from a matrix and a translation vector.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mat2, Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_matrix_translation(
    ///     &Mat2::from_rows(&[
    ///         Vec2::new(6, 7),
    ///         Vec2::new(8, 9),
    ///     ]),
    ///     Vec2::new(-3, -4),
    /// );
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(6, 7, 0),
    ///         Vec3::new(8, 9, 0),
    ///         Vec3::new(-3, -4, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_matrix_translation(matrix: &Matrix<N, T, A>, translation: Vector<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_matrix_translation_backend(
            matrix,
            translation
        ))
    }

    /// Converts a projective transform to a matrix and a translation vector.
    ///
    /// This assumes `self` contains an affine transformation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` does not contain an affine transformation (according to
    /// [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mat2, Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(6, 7, 0),
    ///     Vec3::new(8, 9, 0),
    ///     Vec3::new(-3, -4, 1),
    /// ]);
    ///
    /// assert_eq!(
    ///     t.to_matrix_translation(),
    ///     (
    ///         Mat2::from_rows(&[
    ///             Vec2::new(6, 7),
    ///             Vec2::new(8, 9),
    ///         ]),
    ///         Vec2::new(-3, -4),
    ///     ),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_matrix_translation(&self) -> (Matrix<N, T, A>, Vector<N, T, A>)
    where
        T: Debug + Zero + One + EqTest,
    {
        (self.to_matrix(), self.translation())
    }

    /// Creates a projective transform from an affine transform.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Affine2, Proj2, Vec2, Vec3};
    /// #
    /// let affine = Affine2::from_rows(&[
    ///     Vec2::new(1, 2),
    ///     Vec2::new(3, 4),
    ///     Vec2::new(5, 6),
    /// ]);
    ///
    /// assert_eq!(
    ///     Proj2::from_affine(&affine),
    ///     Proj2::from_rows(&[
    ///         Vec3::new(1, 2, 0),
    ///         Vec3::new(3, 4, 0),
    ///         Vec3::new(5, 6, 1),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_affine(affine: &Affine<N, T, A>) -> Self
    where
        T: Zero + One,
    {
        specialize_23!(Projective::<N, T, A>::from_affine_backend(affine))
    }

    /// Converts a projective transform to an affine transform.
    ///
    /// This assumes `self` contains an affine transformation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` does not contain an affine transformation (according to
    /// [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Affine2, Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(6, 7, 0),
    ///     Vec3::new(8, 9, 0),
    ///     Vec3::new(-3, -4, 1),
    /// ]);
    ///
    /// assert_eq!(
    ///     t.to_affine(),
    ///     Affine2::from_rows(&[
    ///         Vec2::new(6, 7),
    ///         Vec2::new(8, 9),
    ///         Vec2::new(-3, -4),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_affine(&self) -> Affine<N, T, A>
    where
        T: Debug + Zero + One + EqTest,
    {
        Affine::<N, T, A>::from_projective(self)
    }

    /// Transforms a vector applying a linear transformation and translation.
    ///
    /// Equivalent to `(point.extend(1) * self).truncate()`.
    ///
    /// This assumes `self` contains an affine transformation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` does not contain an affine transformation (according to
    /// [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(2, 0, 0),
    ///     Vec3::new(0, 2, 0),
    ///     Vec3::new(100, 100, 1),
    /// ]);
    /// let point = Vec2::new(5, 6);
    ///
    /// assert_eq!(t.transform_point(point), Vec2::new(110, 112));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn transform_point(&self, point: Vector<N, T, A>) -> Vector<N, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        specialize_23!(Projective::<N, T, A>::transform_point_backend(self, point))
    }

    /// Transforms a vector applying a linear transformation, but not
    /// translation.
    ///
    /// Equivalent to `(point.extend(0) * self).truncate()`.
    ///
    /// This assumes `self` contains an affine transformation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` does not contain an affine transformation (according to
    /// [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec2, Vec3};
    /// #
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(2, 0, 0),
    ///     Vec3::new(0, 2, 0),
    ///     Vec3::new(100, 100, 1),
    /// ]);
    /// let vector = Vec2::new(5, 6);
    ///
    /// assert_eq!(t.transform_vector(vector), Vec2::new(10, 12));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn transform_vector(&self, vector: Vector<N, T, A>) -> Vector<N, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        specialize_23!(Projective::<N, T, A>::transform_vector_backend(
            self, vector
        ))
    }

    /// Converts `self` to SIMD-aligned storage.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    #[inline]
    #[must_use]
    pub const fn align(&self) -> Projective<N, T, Aligned> {
        self.to_alignment()
    }

    /// Converts `self` to non-SIMD-aligned storage.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    #[inline]
    #[must_use]
    pub const fn unalign(&self) -> Projective<N, T, Unaligned> {
        self.to_alignment()
    }

    /// Converts `self` to the specified SIMD-alignment mode.
    ///
    /// If the output mode is known to always be [`Aligned`] or always be
    /// [`Unaligned`], use methods [`align`] and [`unalign`] instead.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    ///
    /// [`align`]: Self::align
    /// [`unalign`]: Self::unalign
    #[inline]
    #[must_use]
    pub const fn to_alignment<A2: Alignment>(&self) -> Projective<N, T, A2> {
        match (N, A2::IS_ALIGNED == A::IS_ALIGNED) {
            // SAFETY: If `A` is `A2`, the types of the transmute are the same
            // and make it safe. Otherwhise, matrices with length `4` are
            // guaranteed to be made out of `N * N` consecutive values of `T`
            // with no padding. Meaning they have compatible layouts between
            // alignments.
            (3, _) | (_, true) => unsafe {
                transmute_generic::<Projective<N, T, A>, Projective<N, T, A2>>(*self)
            },

            // SAFETY: Because `N == 2`, `Projective<N, T, A>` and
            // `Projective<2, T, A>` are the same type, and
            // `Projective<N, T, A2>` and `Projective<2, T, A2>` are the same
            // type.
            (2, false) => unsafe {
                let proj = transmute_ref::<Projective<N, T, A>, Projective<2, T, A>>(self);
                transmute_generic::<Projective<2, T, A2>, Projective<N, T, A2>>(Projective::<
                    2,
                    T,
                    A2,
                >(
                    proj.0.to_alignment(),
                ))
            },

            _ => unreachable!(),
        }
    }
}

impl<T, A: Alignment> Projective<2, T, A>
where
    T: Element,
{
    /// Creates a row-major projective transform from an array of homogeneous
    /// row vectors.
    #[inline]
    #[must_use]
    pub const fn from_rows(rows: &[Vector<3, T, A>; 3]) -> Self {
        Self(Matrix::from_rows(rows))
    }

    /// Converts a row-major projective transform to an array of homogeneous row
    /// vectors.
    #[inline]
    #[must_use]
    pub const fn to_rows(&self) -> [Vector<3, T, A>; 3] {
        self.0.to_rows()
    }

    /// Returns a reference to a row-major projective transform's homogeneous
    /// rows.
    #[inline]
    #[must_use]
    pub const fn as_rows(&self) -> &[Vector<3, T, A>; 3] {
        self.0.as_rows()
    }

    /// Returns a mutable reference to a row-major projective transform's
    /// homogeneous rows.
    #[inline]
    #[must_use]
    pub const fn as_mut_rows(&mut self) -> &mut [Vector<3, T, A>; 3] {
        self.0.as_mut_rows()
    }

    /// Creates a row-major projective transform by calling function `f` for
    /// each homogeneous row index.
    ///
    /// Equivalent to `[f(0), f(1), f(2), ...]` where each item is a homogeneous
    /// row vector.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let transform = Proj3::from_row_fn(|i| Vec4::new(i, i, i, 0));
    ///
    /// assert_eq!(transform[0], Vec4::new(0, 0, 0, 0));
    /// assert_eq!(transform[1], Vec4::new(1, 1, 1, 0));
    /// assert_eq!(transform[2], Vec4::new(2, 2, 2, 0));
    /// assert_eq!(transform[3], Vec4::new(3, 3, 3, 0));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_row_fn<F>(f: F) -> Self
    where
        F: FnMut(usize) -> Vector<3, T, A>,
    {
        Self(Matrix::from_row_fn(f))
    }

    /// Creates a row-major projective transform from a row-major array of
    /// elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec3};
    /// #
    /// let proj = Proj2::from_row_array(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    /// assert_eq!(
    ///     proj,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(1, 2, 3),
    ///         Vec3::new(4, 5, 6),
    ///         Vec3::new(7, 8, 9),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub const fn from_row_array(array: &[T; 9]) -> Self {
        Self(Matrix::<3, T, A>::from_row_array(array))
    }

    /// Converts a row-major projective transform to a row-major array of
    /// elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec3};
    /// #
    /// let proj = Proj2::from_rows(&[
    ///     Vec3::new(1, 2, 3),
    ///     Vec3::new(4, 5, 6),
    ///     Vec3::new(7, 8, 9),
    /// ]);
    /// assert_eq!(proj.to_row_array(), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    /// ```
    #[inline]
    #[must_use]
    pub const fn to_row_array(&self) -> [T; 9] {
        self.0.to_row_array()
    }

    /// Creates a 2D projective transform from a 2D rotation.
    ///
    /// This assumes `rotation` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `rotation` is not normalized (according to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Rot2, Vec3};
    /// #
    /// let (sin, cos) = 2.4_f32.sin_cos();
    /// let t = Proj2::from_rotation(Rot2::from_cos_sin(cos, sin));
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(cos, sin, 0.0),
    ///         Vec3::new(-sin, cos, 0.0),
    ///         Vec3::new(0.0, 0.0, 1.0),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_rotation(rotation: Rotation2<T, A>) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            rotation.length_squared().eq_test(&T::ONE),
            "rotation is not normalized: from_rotation({rotation:?})"
        );

        Self::from_rows(&[
            rotation.0.extend(T::ZERO),
            Vector::<3, T, A>::new(-rotation.sin, rotation.cos, T::ZERO),
            Vector::<3, T, A>::Z,
        ])
    }

    /// Converts a 2D projective transform to a 2D rotation.
    ///
    /// This assumes `self` only contains rotation, and translation which is
    /// ignored.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` contains anything but rotation and translation
    /// (according to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Rot2, Vec3};
    /// #
    /// let (sin, cos) = 2.4_f32.sin_cos();
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(cos, sin, 0.0),
    ///     Vec3::new(-sin, cos, 0.0),
    ///     Vec3::new(500.0, 500.0, 1.0),
    /// ]);;
    ///
    /// assert_eq!(t.to_rotation(), Rot2::from_cos_sin(cos, sin));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_rotation(&self) -> Rotation2<T, A>
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        Rotation2::<T, A>::from_projective(self)
    }

    /// Creates a 2D projective transform from a non-uniform scale and a 2D
    /// rotation.
    ///
    /// This assumes `rotation` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `rotation` is not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_scale_rotation(scale: Vector<2, T, A>, rotation: Rotation2<T, A>) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            rotation.length_squared().eq_test(&T::ONE),
            "rotation is not normalized: from_rotation({rotation:?})"
        );

        Self::from_rows(&[
            (rotation.0 * scale.x).extend(T::ZERO),
            Vector::<3, T, A>::new(-rotation.sin * scale.y, rotation.cos * scale.y, T::ZERO),
            Vector::<3, T, A>::Z,
        ])
    }

    /// Creates a 2D projective transform from a 2D rotation and a translation
    /// vector.
    ///
    /// This assumes `rotation` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `rotation` is not normalized (according to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Rot2, Vec2, Vec3};
    /// #
    /// let (sin, cos) = 2.4_f32.sin_cos();
    /// let t = Proj2::from_rotation_translation(
    ///     Rot2::from_cos_sin(cos, sin),
    ///     Vec2::new(50.0, 51.0),
    /// );
    ///
    /// assert_eq!(
    ///     t,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(cos, sin, 0.0),
    ///         Vec3::new(-sin, cos, 0.0),
    ///         Vec3::new(50.0, 51.0, 1.0),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_rotation_translation(
        rotation: Rotation2<T, A>,
        translation: Vector<2, T, A>,
    ) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            rotation.length_squared().eq_test(&T::ONE),
            "rotation is not normalized: from_rotation({rotation:?})"
        );

        Self::from_rows(&[
            rotation.0.extend(T::ZERO),
            Vector::<3, T, A>::new(-rotation.sin, rotation.cos, T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    /// Converts a 2D projective transform to a 2D rotation and a translation
    /// vector.
    ///
    /// This assumes `self` only contains rotation and translation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` contains anything but rotation and translation
    /// (according to [`EqTest`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Rot2, Vec2, Vec3};
    /// #
    /// let (sin, cos) = 2.4_f32.sin_cos();
    /// let t = Proj2::from_rows(&[
    ///     Vec3::new(cos, sin, 0.0),
    ///     Vec3::new(-sin, cos, 0.0),
    ///     Vec3::new(50.0, 51.0, 1.0),
    /// ]);;
    ///
    /// assert_eq!(
    ///     t.to_rotation_translation(),
    ///     (
    ///         Rot2::from_cos_sin(cos, sin),
    ///         Vec2::new(50.0, 51.0),
    ///     ),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_rotation_translation(&self) -> (Rotation2<T, A>, Vector<2, T, A>)
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        (self.to_rotation(), self.translation())
    }

    /// Creates a 2D projective transform from a non-uniform scale, a 2D
    /// rotation and a translation vector.
    ///
    /// This assumes `rotation` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `rotation` is not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_scale_rotation_translation(
        scale: Vector<2, T, A>,
        rotation: Rotation2<T, A>,
        translation: Vector<2, T, A>,
    ) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            rotation.length_squared().eq_test(&T::ONE),
            "rotation is not normalized: from_rotation({rotation:?})"
        );

        Self::from_rows(&[
            (rotation.0 * scale.x).extend(T::ZERO),
            Vector::<3, T, A>::new(-rotation.sin * scale.y, rotation.cos * scale.y, T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    /// Reinterprets a homogeneous matrix as a projective transform.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn from_homogeneous(homogeneous: &Matrix<3, T, A>) -> Self {
        Self(*homogeneous)
    }

    /// Reinterprets a projective transform as a homogeneous matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn to_homogeneous(&self) -> Matrix<3, T, A> {
        self.0
    }

    /// Reinterprets a projective transform as a reference to a homogeneous
    /// matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn as_homogeneous(&self) -> &Matrix<3, T, A> {
        &self.0
    }

    /// Reinterprets a projective transform as a mutable reference to a
    /// homogeneous matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn as_mut_homogeneous(&mut self) -> &mut Matrix<3, T, A> {
        &mut self.0
    }

    /// Returns the given column of a row-major projective transform.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than or equal to `N + 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let t = Proj3::from_rows(&[
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(0, 0, 0, 1),
    /// ]);
    ///
    /// assert_eq!(t.column(0), Vec4::new(1, 1, 1, 0));
    /// assert_eq!(t.column(1), Vec4::new(2, 2, 2, 0));
    /// assert_eq!(t.column(2), Vec4::new(3, 3, 3, 0));
    /// assert_eq!(t.column(3), Vec4::new(4, 4, 4, 1));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn column(&self, index: usize) -> Vector<3, T, A> {
        self.0.column(index)
    }

    /// Sets the given column of a row-major projective transform.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than or equal to `N + 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let mut t = Proj3::from_rows(&[
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(0, 0, 0, 1),
    /// ]);
    /// t.set_column(1, Vec4::new(5, 5, 5, 0));
    ///
    /// assert_eq!(t[0], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[1], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[2], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[3], Vec4::new(0, 0, 0, 1));
    /// ```
    #[inline]
    #[track_caller]
    pub const fn set_column(&mut self, index: usize, value: Vector<3, T, A>) {
        self.0.set_column(index, value);
    }

    #[inline(always)]
    fn from_scale_backend(scale: Vector<2, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self(Matrix::from_diagonal(scale.to_homogeneous()))
    }

    #[inline(always)]
    fn from_translation_backend(translation: Vector<2, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            Vector::<3, T, A>::X,
            Vector::<3, T, A>::Y,
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_scale_translation_backend(scale: Vector<2, T, A>, translation: Vector<2, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            Vector::<3, T, A>::new(scale.x, T::ZERO, T::ZERO),
            Vector::<3, T, A>::new(T::ZERO, scale.y, T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_matrix_backend(matrix: &Matrix<2, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            matrix.x_axis.extend(T::ZERO),
            matrix.y_axis.extend(T::ZERO),
            Vector::<3, T, A>::new(T::ZERO, T::ZERO, T::ONE),
        ])
    }

    #[inline(always)]
    fn from_matrix_translation_backend(
        matrix: &Matrix<2, T, A>,
        translation: Vector<2, T, A>,
    ) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            matrix.x_axis.extend(T::ZERO),
            matrix.y_axis.extend(T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_affine_backend(affine: &Affine<2, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            affine.matrix.x_axis.extend(T::ZERO),
            affine.matrix.y_axis.extend(T::ZERO),
            affine.translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn translation_backend(&self) -> Vector<2, T, A> {
        self.0.z_axis.truncate()
    }

    #[inline(always)]
    #[track_caller]
    fn transform_point_backend(&self, point: Vector<2, T, A>) -> Vector<2, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            self.column(2).eq_test(&Vector::<3, T, A>::Z),
            "not an affine transformation: {self:?}.transform_point({point:?})"
        );

        self.x_axis.truncate() * point.x + self.y_axis.truncate() * point.y + self.z_axis.truncate()
    }

    #[inline(always)]
    #[track_caller]
    fn transform_vector_backend(&self, vector: Vector<2, T, A>) -> Vector<2, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            self.column(2).eq_test(&Vector::<3, T, A>::Z),
            "not an affine transformation: {self:?}.transform_vector({vector:?})"
        );

        self.x_axis.truncate() * vector.x + self.y_axis.truncate() * vector.y
    }

    #[inline(always)]
    pub(in crate::projective) fn debug_backend(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result
    where
        T: Debug,
    {
        write!(f, "{:?}", self.as_homogeneous())
    }

    #[inline(always)]
    pub(in crate::projective) fn display_backend(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result
    where
        T: Display,
    {
        write!(f, "{}", self.as_homogeneous())
    }

    #[inline(always)]
    pub(in crate::projective) fn eq_backend(&self, other: &Self) -> bool
    where
        T: PartialEq,
    {
        self.0 == other.0
    }

    #[inline(always)]
    pub(in crate::projective) fn hash_backend<H: core::hash::Hasher>(&self, (state,): (&mut H,))
    where
        T: Hash,
    {
        self.0.hash(state);
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn neg_backend(&self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self(-self.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn add_backend(&self, rhs: &Self) -> Self
    where
        T: Add<Output = T>,
    {
        Self(self.0 + rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn sub_backend(&self, rhs: &Self) -> Self
    where
        T: Sub<Output = T>,
    {
        Self(self.0 - rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn mul_backend(&self, rhs: &Self) -> Self
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        Self(self.0 * rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn mul_scalar_backend(&self, rhs: T) -> Self
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        Self(self.0 * rhs)
    }
}

impl<T, A: Alignment> Projective<3, T, A>
where
    T: Element,
{
    /// Creates a row-major projective transform from an array of homogeneous
    /// row vectors.
    #[inline]
    #[must_use]
    pub const fn from_rows(rows: &[Vector<4, T, A>; 4]) -> Self {
        Self(Matrix::from_rows(rows))
    }

    /// Converts a row-major projective transform to an array of homogeneous row
    /// vectors.
    #[inline]
    #[must_use]
    pub const fn to_rows(&self) -> [Vector<4, T, A>; 4] {
        self.0.to_rows()
    }

    /// Returns a reference to a row-major projective transform's homogeneous rows.
    #[inline]
    #[must_use]
    pub const fn as_rows(&self) -> &[Vector<4, T, A>; 4] {
        self.0.as_rows()
    }

    /// Returns a mutable reference to a row-major projective transform's
    /// homogeneous rows.
    #[inline]
    #[must_use]
    pub const fn as_mut_rows(&mut self) -> &mut [Vector<4, T, A>; 4] {
        self.0.as_mut_rows()
    }

    /// Creates a row-major projective transform by calling function `f` for
    /// each homogeneous row index.
    ///
    /// Equivalent to `[f(0), f(1), f(2), ...]` where each item is a homogeneous
    /// row vector.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let transform = Proj3::from_row_fn(|i| Vec4::new(i, i, i, 0));
    ///
    /// assert_eq!(transform[0], Vec4::new(0, 0, 0, 0));
    /// assert_eq!(transform[1], Vec4::new(1, 1, 1, 0));
    /// assert_eq!(transform[2], Vec4::new(2, 2, 2, 0));
    /// assert_eq!(transform[3], Vec4::new(3, 3, 3, 0));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_row_fn<F>(f: F) -> Self
    where
        F: FnMut(usize) -> Vector<4, T, A>,
    {
        Self(Matrix::from_row_fn(f))
    }

    /// Creates a row-major projective transform from a row-major array of
    /// elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec3};
    /// #
    /// let proj = Proj2::from_row_array(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    /// assert_eq!(
    ///     proj,
    ///     Proj2::from_rows(&[
    ///         Vec3::new(1, 2, 3),
    ///         Vec3::new(4, 5, 6),
    ///         Vec3::new(7, 8, 9),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub const fn from_row_array(array: &[T; 16]) -> Self {
        Self(Matrix::<4, T, A>::from_row_array(array))
    }

    /// Converts a row-major projective transform to a row-major array of
    /// elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj2, Vec3};
    /// #
    /// let proj = Proj2::from_rows(&[
    ///     Vec3::new(1, 2, 3),
    ///     Vec3::new(4, 5, 6),
    ///     Vec3::new(7, 8, 9),
    /// ]);
    /// assert_eq!(proj.to_row_array(), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    /// ```
    #[inline]
    #[must_use]
    pub const fn to_row_array(&self) -> [T; 16] {
        self.0.to_row_array()
    }

    /// Reinterprets a homogeneous matrix as a projective transform.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn from_homogeneous(homogeneous: &Matrix<4, T, A>) -> Self {
        Self(*homogeneous)
    }

    /// Reinterprets a projective transform as a homogeneous matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn to_homogeneous(&self) -> Matrix<4, T, A> {
        self.0
    }

    /// Reinterprets a projective transform as a reference to a homogeneous
    /// matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn as_homogeneous(&self) -> &Matrix<4, T, A> {
        &self.0
    }

    /// Reinterprets a projective transform as a mutable reference to a
    /// homogeneous matrix.
    ///
    /// This is a no-op, because the representation is the same.
    #[inline]
    #[must_use]
    pub const fn as_mut_homogeneous(&mut self) -> &mut Matrix<4, T, A> {
        &mut self.0
    }

    /// Returns the given column of a row-major projective transform.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than or equal to `N + 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let t = Proj3::from_rows(&[
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(0, 0, 0, 1),
    /// ]);
    ///
    /// assert_eq!(t.column(0), Vec4::new(1, 1, 1, 0));
    /// assert_eq!(t.column(1), Vec4::new(2, 2, 2, 0));
    /// assert_eq!(t.column(2), Vec4::new(3, 3, 3, 0));
    /// assert_eq!(t.column(3), Vec4::new(4, 4, 4, 1));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn column(&self, index: usize) -> Vector<4, T, A> {
        self.0.column(index)
    }

    /// Sets the given column of a row-major projective transform.
    ///
    /// # Panics
    ///
    /// Panics if `index` is greater than or equal to `N + 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Proj3, Vec4};
    /// #
    /// let mut t = Proj3::from_rows(&[
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(1, 2, 3, 4),
    ///     Vec4::new(0, 0, 0, 1),
    /// ]);
    /// t.set_column(1, Vec4::new(5, 5, 5, 0));
    ///
    /// assert_eq!(t[0], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[1], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[2], Vec4::new(1, 5, 3, 4));
    /// assert_eq!(t[3], Vec4::new(0, 0, 0, 1));
    /// ```
    #[inline]
    #[track_caller]
    pub const fn set_column(&mut self, index: usize, value: Vector<4, T, A>) {
        self.0.set_column(index, value);
    }

    #[inline(always)]
    fn from_scale_backend(scale: Vector<3, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self(Matrix::from_diagonal(scale.to_homogeneous()))
    }

    #[inline(always)]
    fn from_translation_backend(translation: Vector<3, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            Vector::<4, T, A>::X,
            Vector::<4, T, A>::Y,
            Vector::<4, T, A>::Z,
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_scale_translation_backend(scale: Vector<3, T, A>, translation: Vector<3, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            Vector::<4, T, A>::new(scale.x, T::ZERO, T::ZERO, T::ZERO),
            Vector::<4, T, A>::new(T::ZERO, scale.y, T::ZERO, T::ZERO),
            Vector::<4, T, A>::new(T::ZERO, T::ZERO, scale.z, T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_matrix_backend(matrix: &Matrix<3, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            matrix.x_axis.extend(T::ZERO),
            matrix.y_axis.extend(T::ZERO),
            matrix.z_axis.extend(T::ZERO),
            Vector::<4, T, A>::new(T::ZERO, T::ZERO, T::ZERO, T::ONE),
        ])
    }

    #[inline(always)]
    fn from_matrix_translation_backend(
        matrix: &Matrix<3, T, A>,
        translation: Vector<3, T, A>,
    ) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            matrix.x_axis.extend(T::ZERO),
            matrix.y_axis.extend(T::ZERO),
            matrix.z_axis.extend(T::ZERO),
            translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn from_affine_backend(affine: &Affine<3, T, A>) -> Self
    where
        T: Zero + One,
    {
        Self::from_rows(&[
            affine.matrix.x_axis.extend(T::ZERO),
            affine.matrix.y_axis.extend(T::ZERO),
            affine.matrix.z_axis.extend(T::ZERO),
            affine.translation.to_homogeneous(),
        ])
    }

    #[inline(always)]
    fn translation_backend(&self) -> Vector<3, T, A> {
        self.0.w_axis.truncate()
    }

    #[inline(always)]
    #[track_caller]
    fn transform_point_backend(&self, point: Vector<3, T, A>) -> Vector<3, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            self.column(3).eq_test(&Vector::<4, T, A>::W),
            "not an affine transformation: {self:?}.transform_point({point:?})"
        );

        self.x_axis.truncate() * point.x
            + self.y_axis.truncate() * point.y
            + self.z_axis.truncate() * point.z
            + self.w_axis.truncate()
    }

    #[inline(always)]
    #[track_caller]
    fn transform_vector_backend(&self, vector: Vector<3, T, A>) -> Vector<3, T, A>
    where
        T: Debug + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            self.column(3).eq_test(&Vector::<4, T, A>::W),
            "not an affine transformation: {self:?}.transform_vector({vector:?})"
        );

        self.x_axis.truncate() * vector.x
            + self.y_axis.truncate() * vector.y
            + self.z_axis.truncate() * vector.z
    }

    #[inline(always)]
    pub(in crate::projective) fn debug_backend(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result
    where
        T: Debug,
    {
        write!(f, "{:?}", self.as_homogeneous())
    }

    #[inline(always)]
    pub(in crate::projective) fn display_backend(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result
    where
        T: Display,
    {
        write!(f, "{}", self.as_homogeneous())
    }

    #[inline(always)]
    pub(in crate::projective) fn eq_backend(&self, other: &Self) -> bool
    where
        T: PartialEq,
    {
        self.0 == other.0
    }

    #[inline(always)]
    pub(in crate::projective) fn hash_backend<H: core::hash::Hasher>(&self, (state,): (&mut H,))
    where
        T: Hash,
    {
        self.0.hash(state);
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn neg_backend(&self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self(-self.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn add_backend(&self, rhs: &Self) -> Self
    where
        T: Add<Output = T>,
    {
        Self(self.0 + rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn sub_backend(&self, rhs: &Self) -> Self
    where
        T: Sub<Output = T>,
    {
        Self(self.0 - rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn mul_backend(&self, rhs: &Self) -> Self
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        Self(self.0 * rhs.0)
    }

    #[inline(always)]
    #[track_caller]
    pub(in crate::projective) fn mul_scalar_backend(&self, rhs: T) -> Self
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        Self(self.0 * rhs)
    }
}

// Tests are located at `src/projective.rs`. This module's contents are
// separated into this `generic` module as a workaround for a rustdoc bug, so no
// reason to also move the tests.
