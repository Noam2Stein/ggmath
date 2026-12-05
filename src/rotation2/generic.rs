use core::{
    fmt::Debug,
    ops::{Add, Mul, Neg, Sub},
};

use crate::{
    Affine, Alignment, Element, EqTest, Matrix, One, Projective, Rot2, Rot2A, Rotation2, Vector,
    Zero,
};

impl<T, A: Alignment> Rotation2<T, A>
where
    T: Element + Zero + One,
{
    /// A 2D rotation that keeps vectors unchanged (an angle equal to zero).
    pub const IDENTITY: Self = Self::from_cos_sin(T::ONE, T::ZERO);
}

impl<T, A: Alignment> Rotation2<T, A>
where
    T: Element,
{
    /// Creates a 2D rotation from raw elements, the cosine and sine of the
    /// angle.
    ///
    /// This is how the rotation is stored, so this function is akin to
    /// [`Vec2::new`]. Note that the rotation is meant to be normalized, but
    /// this function does not enforce that.
    ///
    /// [`Vec2::new`]: crate::Vec2::new
    #[inline]
    #[must_use]
    pub const fn from_cos_sin(cos: T, sin: T) -> Self {
        Self(Vector::<2, T, A>::new(cos, sin))
    }

    /// Creates a 2D rotation from raw elements `[cos(a), sin(a)]`.
    ///
    /// This is how the rotation is stored, so this function is akin to
    /// [`Vec2::from_array`]. Note that the rotation is meant to be normalized,
    /// but this function does not enforce that.
    ///
    /// [`Vec2::from_array`]: crate::Vec2::from_array
    #[inline]
    #[must_use]
    pub const fn from_array(array: [T; 2]) -> Self {
        Self(Vector::from_array(array))
    }

    /// Returns the raw elements of a 2D rotation `[cos(a), sin(a)]`.
    ///
    /// This is how the rotation is stored, so this function is akin to
    /// [`Vec2::to_array`].
    ///
    /// [`Vec2::to_array`]: crate::Vec2::to_array
    #[inline]
    #[must_use]
    pub const fn to_array(self) -> [T; 2] {
        self.0.to_array()
    }

    /// Returns a reference to the raw elements of a 2D rotation
    /// `[cos(a), sin(a)]`.
    #[inline]
    #[must_use]
    pub const fn as_array(&self) -> &[T; 2] {
        self.0.as_array()
    }

    /// Returns a mutable reference to the raw elements of a 2D rotation
    /// `[cos(a), sin(a)]`.
    #[inline]
    #[must_use]
    pub const fn as_mut_array(&mut self) -> &mut [T; 2] {
        self.0.as_mut_array()
    }

    /// Creates a 2D rotation from a raw element vector `(cos(a), sin(a))`.
    ///
    /// This is how the rotation is stored, so this function is akin to
    /// [`Vec2::from_array`]. Note that the rotation is meant to be normalized,
    /// but this function does not enforce that.
    ///
    /// [`Vec2::from_array`]: crate::Vec2::from_array
    #[inline]
    #[must_use]
    pub const fn from_vector(vector: Vector<2, T, A>) -> Self {
        Self(vector)
    }

    /// Returns the raw elements of a 2D rotation `(cos(a), sin(a))`.
    ///
    /// This is how the rotation is stored, so this function is akin to
    /// [`Vec2::to_array`].
    ///
    /// [`Vec2::to_array`]: crate::Vec2::to_array
    #[inline]
    #[must_use]
    pub const fn to_vector(self) -> Vector<2, T, A> {
        self.0
    }

    /// Returns a reference to the raw elements of a 2D rotation
    /// `(cos(a), sin(a))`.
    #[inline]
    #[must_use]
    pub const fn as_vector(&self) -> &Vector<2, T, A> {
        &self.0
    }

    /// Returns a mutable reference to the raw elements of a 2D rotation
    /// `(cos(a), sin(a))`.
    #[inline]
    #[must_use]
    pub const fn as_mut_vector(&mut self) -> &mut Vector<2, T, A> {
        &mut self.0
    }

    /// Converts a 2x2 matrix to a 2D rotation.
    ///
    /// This assumes `matrix` only contains rotation.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `matrix` contains anything but rotation (according to
    /// [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_matrix(matrix: &Matrix<2, T, A>) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + One + EqTest,
    {
        debug_assert!(
            matrix.y_axis.eq_test(&matrix.x_axis.perp())
                && matrix.x_axis.length_squared().eq_test(&T::ONE),
            "not a rotation: Rot2::from_matrix({matrix:?})"
        );

        Self(matrix.x_axis)
    }

    /// Converts a 2D rotation to a 2x2 matrix.
    ///
    /// This assumes `self` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` is not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_matrix(self) -> Matrix<2, T, A>
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + One + EqTest,
    {
        Matrix::from_rotation(self)
    }

    /// Converts a 2D affine transform to a 2D rotation.
    ///
    /// This assumes `affine` only contains rotation, and translation which is
    /// ignored.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `affine` contains anything but rotation and translation
    /// (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_affine(affine: &Affine<2, T, A>) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + One + EqTest,
    {
        Self::from_matrix(&affine.matrix)
    }

    /// Converts a 2D rotation to a 2D affine transform.
    ///
    /// This assumes `self` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` is not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_affine(self) -> Affine<2, T, A>
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        Affine::from_rotation(self)
    }

    /// Converts a 2D projective transform to a 2D rotation.
    ///
    /// This assumes `projective` only contains rotation, and translation which
    /// is ignored.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `projective` contains anything but rotation and translation
    /// (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_projective(projective: &Projective<2, T, A>) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        debug_assert!(
            projective
                .y_axis
                .truncate()
                .eq_test(&projective.x_axis.truncate().perp())
                && projective
                    .x_axis
                    .truncate()
                    .length_squared()
                    .eq_test(&T::ONE)
                && projective.column(2).eq_test(&Vector::<3, T, A>::Z),
            "not a rotation: Rot2::from_projective({projective:?})"
        );

        Self(projective.x_axis.truncate())
    }

    /// Converts a 2D rotation to a 2D projective transform.
    ///
    /// This assumes `self` is normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` is not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn to_projective(self) -> Projective<2, T, A>
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + Zero + One + EqTest,
    {
        Projective::from_rotation(self)
    }

    /// Creates a 2D rotation transforming `from` to `to`.
    ///
    /// This assumes `from` and `to` are normalized.
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `from` or `to` are not normalized (according to [`EqTest`]).
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_rotation_arc(from: Vector<2, T, A>, to: Vector<2, T, A>) -> Self
    where
        T: Debug
            + Neg<Output = T>
            + Add<Output = T>
            + Sub<Output = T>
            + Mul<Output = T>
            + One
            + EqTest,
    {
        debug_assert!(
            from.length_squared().eq_test(&T::ONE) && to.length_squared().eq_test(&T::ONE),
            "vectors are not normalized: from_rotation_arc({from:?}, {to:?})"
        );

        Self::from_cos_sin(from.dot(to), from.perp_dot(to))
    }

    /// Negates the sine element.
    ///
    /// This performs the same operation as [`inverse`].
    ///
    /// [`inverse`]: Rotation2::inverse
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn conjugate(self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self::from_cos_sin(self.cos, -self.sin)
    }

    /// Returns the inverse of a 2D rotation.
    ///
    /// This assumes `self` is normalized.
    ///
    /// This performs the same operation as [`conjugate`].
    ///
    /// # Panics
    ///
    /// When debug assertions are enabled:
    ///
    /// Panics if `self` is not normalized (according to [`EqTest`]).
    ///
    /// [`conjugate`]: Self::conjugate
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn inverse(self) -> Self
    where
        T: Debug + Neg<Output = T> + Add<Output = T> + Mul<Output = T> + One + EqTest,
    {
        debug_assert!(
            self.length_squared().eq_test(&T::ONE),
            "2D rotation is not normalized: {self:?}.inverse()"
        );

        self.conjugate()
    }

    /// Adds 90 degrees to a 2D rotation.
    ///
    /// This rotates `+X` to `+Y`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn perp(self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self(self.0.perp())
    }

    /// Computes the dot product of two 2D rotations.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn dot(self, rhs: Self) -> T
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        self.0.dot(rhs.0)
    }

    /// Computes `self.perp().dot(rhs)`.
    ///
    /// Also reffered to as the wedge/outer product, the 2D cross product, the
    /// determinant and the signed area.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn perp_dot(self, rhs: Self) -> T
    where
        T: Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
    {
        self.0.perp_dot(rhs.0)
    }

    /// Computes the squared length/magnitude of a complex number.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn length_squared(self) -> T
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        self.0.length_squared()
    }

    /// Converts `self` to SIMD-aligned storage.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    #[inline]
    #[must_use]
    pub const fn align(self) -> Rot2A<T> {
        Rotation2(self.0.align())
    }

    /// Converts `self` to non-SIMD-aligned storage.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    #[inline]
    #[must_use]
    pub const fn unalign(self) -> Rot2<T> {
        Rotation2(self.0.unalign())
    }

    /// Converts `self` to the specified SIMD-alignment mode.
    ///
    /// If the output mode is known to always be [`Aligned`] or always be
    /// [`Unaligned`], use methods [`align`] and [`unalign`] instead.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    ///
    /// [`Aligned`]: crate::Aligned
    /// [`Unaligned`]: crate::Unaligned
    /// [`align`]: Self::align
    /// [`unalign`]: Self::unalign
    #[inline]
    #[must_use]
    pub const fn to_alignment<A2: Alignment>(self) -> Rotation2<T, A2> {
        Rotation2(self.0.to_alignment())
    }
}

// Tests are located at `src/rotation2.rs`. This module's contents are separated
// into this `generic` module as a workaround for a rustdoc bug, so no reason to
// also move the tests.
