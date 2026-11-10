use core::{
    fmt::Debug,
    ops::{Add, Mul, Neg},
};

use crate::{
    Aligned, Alignment, Dim, Element, EqTest, One, Rotor, Unaligned, Vector, Zero,
    backend::RotorBackend, dim::Three, utils::specialize_3,
};

#[expect(private_bounds)]
impl<const N: usize, T, A: Alignment> Rotor<N, T, A>
where
    Dim<N>: Three,
    T: Element + Zero + One,
{
    /// A rotor that keeps all vectors unchanged.
    ///
    /// This sets `s` to `1` and all other elements to `0`.
    pub const IDENTITY: Self = Self::IDENTITY_INTERNAL_IMPL;

    /// The implementation of [`Self::IDENTITY`].
    ///
    /// We use this helper constant so that IDEs do not show the implementation
    /// of the constant.
    const IDENTITY_INTERNAL_IMPL: Self = Self(Vector::<4, T, A>::W);
}

#[expect(private_bounds)]
impl<const N: usize, T, A: Alignment> Rotor<N, T, A>
where
    Dim<N>: Three,
    T: Element,
{
    /// Returns the conjugate of a rotor.
    ///
    /// This performs the same operation as [`inverse`].
    ///
    /// [`inverse`]: Self::inverse
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn conjugate(self) -> Self
    where
        T: Neg<Output = T>,
    {
        specialize_3!(<T as RotorBackend<N, A>>::conjugate_backend(self))
    }

    /// Returns the inverse of a rotor.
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
            "rotor is not normalized: {self:?}.inverse()"
        );

        self.conjugate()
    }

    /// Computes the dot product of two rotors.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn dot(self, rhs: Self) -> T
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        self.0.dot(rhs.0)
    }

    /// Computes the squared length/magnitude of a rotor.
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
    pub const fn align(self) -> Rotor<N, T, Aligned> {
        self.to_alignment()
    }

    /// Converts `self` to non-SIMD-aligned storage.
    ///
    /// See [`Alignment`] for more information about SIMD-aligned types.
    #[inline]
    #[must_use]
    pub const fn unalign(self) -> Rotor<N, T, Unaligned> {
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
    pub const fn to_alignment<A2: Alignment>(self) -> Rotor<N, T, A2> {
        Rotor(self.0.to_alignment())
    }
}

impl<T, A: Alignment> Rotor<3, T, A>
where
    T: Element,
{
    // Note about `from_elements`: Because rotor fields are not obvious, it
    // would be nice to have `Rotor3 { yz: ..., zx: ..., xy: ..., s: ... }`
    // syntax, however that is impossible to do with a const generic struct.

    /// Creates a 3D rotor from elements `yz, zx, xy, s`.
    ///
    /// Note that a rotor is meant to be normalized, but this function does not
    /// enforce that.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn from_elements(yz: T, zx: T, xy: T, s: T) -> Self {
        Self(Vector::<4, T, A>::new(yz, zx, xy, s))
    }

    /// Creates a 3D rotor from an element array `[yz, zx, xy, s]`.
    ///
    /// Note that a rotor is meant to be normalized, but this function does not
    /// enforce that.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn from_array(array: [T; 4]) -> Self {
        Self(Vector::from_array(array))
    }

    /// Converts a 3D rotor to an element array `[yz, zx, xy, s]`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn to_array(self) -> [T; 4] {
        self.0.to_array()
    }

    /// Returns a reference to a 3D rotor element array `[yz, zx, xy, s]`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn as_array(&self) -> &[T; 4] {
        self.0.as_array()
    }

    /// Returns a mutable reference to a 3D rotor element array
    /// `[yz, zx, xy, s]`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn as_mut_array(&mut self) -> &mut [T; 4] {
        self.0.as_mut_array()
    }

    /// Creates a 3D rotor from an element vector `(yz, zx, xy, s)`.
    ///
    /// Note that a rotor is meant to be normalized, but this function does not
    /// enforce that.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn from_vector(vector: Vector<4, T, A>) -> Self {
        Self(vector)
    }

    /// Converts a 3D rotor to an element vector `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn to_vector(self) -> Vector<4, T, A> {
        self.0
    }

    /// Returns a reference to a 3D rotor element vector `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn as_vector(&self) -> &Vector<4, T, A> {
        &self.0
    }

    /// Returns a mutable reference to a 3D rotor element vector
    /// `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    pub const fn as_mut_vector(&mut self) -> &mut Vector<4, T, A> {
        &mut self.0
    }

    /// Creates a 3D rotor from an element vector `(yz, zx, xy, s)`.
    ///
    /// Note that a rotor is meant to be normalized, but this function does not
    /// enforce that.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    #[deprecated(since = "0.18.3", note = "renamed to `from_vector`")]
    pub const fn from_raw_vector(vector: Vector<4, T, A>) -> Self {
        Self(vector)
    }

    /// Converts a 3D rotor to an element vector `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    #[deprecated(since = "0.18.3", note = "renamed to `to_vector`")]
    pub const fn to_raw_vector(self) -> Vector<4, T, A> {
        self.0
    }

    /// Returns a reference to a 3D rotor element vector `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    #[deprecated(since = "0.18.3", note = "renamed to `as_vector`")]
    pub const fn as_raw_vector(&self) -> &Vector<4, T, A> {
        &self.0
    }

    /// Returns a mutable reference to a 3D rotor element vector
    /// `(yz, zx, xy, s)`.
    ///
    /// Unless you are familiar with rotor/quaternion math, avoid using rotor
    /// elements directly. Instead, use higher level helper functions.
    #[inline]
    #[must_use]
    #[deprecated(since = "0.18.3", note = "renamed to `as_mut_vector`")]
    pub const fn as_mut_raw_vector(&mut self) -> &mut Vector<4, T, A> {
        &mut self.0
    }
}

// Tests are located at `src/rotor.rs`. This module's contents are separated
// into this `generic` module as a workaround for a rustdoc bug, so no reason to
// also move the tests.
