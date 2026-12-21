use crate::{
    Alignment, Dim, Mask, PrimitiveInteger, TwoThreeOrFour, Vector,
    backend::IntegerVectorBackend,
    utils::{PrimitiveIntegerUtils, specialize},
};

/// Contains integer vector items that cannot be part of the generic
/// implementation, because their names conflict with float vector items.
///
/// This will be solved once the type system allows disjoint trait
/// implementations.
macro_rules! conflicting_items {
    ($T:ident) => {
        /// A vector with all elements set to [`MIN`].
        ///
        /// [`MIN`]: i32::MIN
        pub const MIN: Self = Self::splat($T::MIN);

        /// A vector with all elements set to [`MAX`].
        ///
        /// [`MAX`]: i32::MAX
        pub const MAX: Self = Self::splat($T::MAX);

        /// Returns the maximum elements between `self` and `other`.
        ///
        /// Equivalent to `(self.x.max(other.x), self.y.max(other.y), ...)`.
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec4;
        /// #
        /// let a = Vec4::<i32>::new(1, 5, 3, 0);
        /// let b = Vec4::<i32>::new(3, 2, 7, -1);
        /// let max = a.max(b);
        ///
        /// assert_eq!(max, Vec4::new(3, 5, 7, 0));
        /// ```
        #[inline]
        #[must_use]
        pub fn max(self, other: Self) -> Self {
            specialize!(<$T as IntegerVectorBackend<N, A>>::max(self, other))
        }

        /// Returns the minimum elements between `self` and `other`.
        ///
        /// Equivalent to `(self.x.min(other.x), self.y.min(other.y), ...)`.
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec4;
        /// #
        /// let a = Vec4::<i32>::new(1, 5, 3, 0);
        /// let b = Vec4::<i32>::new(3, 2, 7, -1);
        /// let min = a.min(b);
        ///
        /// assert_eq!(min, Vec4::new(1, 2, 3, -1));
        /// ```
        #[inline]
        #[must_use]
        pub fn min(self, other: Self) -> Self {
            specialize!(<$T as IntegerVectorBackend<N, A>>::min(self, other))
        }

        /// Clamps the elements of `self` between the elements of `min` and
        /// `max`.
        ///
        /// Equivalent to
        /// `(self.x.clamp(min.x, max.x), self.y.clamp(min.y, max.y), ...)`.
        ///
        /// This assumes `min <= max`.
        ///
        /// # Panics
        ///
        /// When debug assertions are enabled:
        ///
        /// Panics if any element of `min` is greater than the corresponding
        /// element of `max`.
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec4;
        /// #
        /// let vector = Vec4::<i32>::new(1, 2, 3, 0);
        /// let min = Vec4::new(0, 5, 1, -2);
        /// let max = Vec4::new(3, 6, 2, -1);
        /// let clamp = vector.clamp(min, max);
        ///
        /// assert_eq!(clamp, Vec4::new(1, 5, 2, -1));
        /// ```
        #[inline]
        #[must_use]
        #[track_caller]
        pub fn clamp(self, min: Self, max: Self) -> Self {
            debug_assert!(
                (0..N).all(|i| min[i] <= max[i]),
                "min > max: {self:?}.clamp({min:?}, {max:?})"
            );

            self.max(min).min(max)
        }

        /// Returns the maximum element of a vector.
        ///
        /// Equivalent to `self.x.max(self.y).max(self.z)...`.
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec3;
        /// #
        /// let vector = Vec3::<i32>::new(-1, 7, 3);
        /// assert_eq!(vector.max_element(), 7);
        /// ```
        #[inline]
        #[must_use]
        pub fn max_element(self) -> $T {
            specialize!(<$T as IntegerVectorBackend<N, A>>::max_element(self))
        }

        /// Returns the minimum element of a vector.
        ///
        /// Equivalent to `self.x.min(self.y).min(self.z)...`.
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec3;
        /// #
        /// let vector = Vec3::<i32>::new(7, -1, 3);
        /// assert_eq!(vector.min_element(), -1);
        /// ```
        #[inline]
        #[must_use]
        pub fn min_element(self) -> $T {
            specialize!(<$T as IntegerVectorBackend<N, A>>::min_element(self))
        }
    };
}

impl<const N: usize, T, A: Alignment> Vector<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: PrimitiveInteger,
{
    // When generating documentation, Rust does not care that these items are
    // conflicting. This allows us to cheat by showing these items in a generic
    // context in documentation, but making them separate in all other cases.
    //
    // This makes documentation way easier to read, so its worth it even if its
    // slightly lying (the fact that these functions are not available in
    // generic contexts is mentioned in the docs for `PrimitiveInteger`).
    #[cfg(doc)]
    conflicting_items!(T);

    /// Computes `-self`, returning `None` if overflow occured.
    ///
    /// For signed integers, overflow occurs on `self == MIN`. For unsigned
    /// integers, overflow occurs on `self != 0`.
    #[inline]
    #[must_use]
    pub fn checked_neg(self) -> Option<Self> {
        let (result, overflow) = self.overflowing_neg();
        (!overflow.any()).then_some(result)
    }

    /// Computes `self + rhs`, returning `None` if overflow occured.
    #[inline]
    #[must_use]
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_add(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Computes `self - rhs`, returning `None` if overflow occured.
    #[inline]
    #[must_use]
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_sub(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Computes `self * rhs`, returning `None` if overflow occured.
    #[inline]
    #[must_use]
    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let (result, overflow) = self.overflowing_mul(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Computes `self / rhs`, returning `None` if overflow or division
    /// by zero occured.
    #[inline]
    #[must_use]
    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        let fail = if T::IS_SIGNED {
            rhs.eq_mask(Self::ZERO)
                | (self.eq_mask(const { Self::splat(T::MIN) })
                    & rhs.eq_mask(const { Self::splat(T::ALL_BITS_ONE) }))
        } else {
            rhs.eq_mask(Self::ZERO)
        };

        (!fail.any()).then(|| self.wrapping_div(rhs))
    }

    /// Computes `self % rhs`, returning `None` if overflow or division
    /// by zero occurred.
    #[inline]
    #[must_use]
    pub fn checked_rem(self, rhs: Self) -> Option<Self> {
        let fail = if T::IS_SIGNED {
            rhs.eq_mask(Self::ZERO)
                | (self.eq_mask(const { Self::splat(T::MIN) })
                    & rhs.eq_mask(const { Self::splat(T::ALL_BITS_ONE) }))
        } else {
            rhs.eq_mask(Self::ZERO)
        };

        (!fail.any()).then(|| self.wrapping_rem(rhs))
    }

    /// Checked shift left. Computes `self << rhs`, returning `None` if `rhs` is
    /// larger than or equal to the number of bits in each element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`checked_shl_scalar`](Self::checked_shl_scalar), which can be faster
    /// than this function.
    #[inline]
    #[must_use]
    pub fn checked_shl(self, rhs: Vector<N, T::Unsigned, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_shl(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Checked shift left. Computes `self << rhs`, returning `None` if `rhs` is
    /// larger than or equal to the number of bits in each element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`checked_shl`](Self::checked_shl).
    #[inline]
    #[must_use]
    pub fn checked_shl_scalar(self, rhs: u32) -> Option<Self> {
        let (result, overflow) = self.overflowing_shl_scalar(rhs);
        (!overflow).then_some(result)
    }

    /// Checked shift right. Computes `self >> rhs`, returning `None` if `rhs`
    /// is larger than or equal to the number of bits in each element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`checked_shr_scalar`](Self::checked_shr_scalar), which can be faster
    /// than this function.
    #[inline]
    #[must_use]
    pub fn checked_shr(self, rhs: Vector<N, T::Unsigned, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_shr(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Checked shift right. Computes `self >> rhs`, returning `None` if `rhs`
    /// is larger than or equal to the number of bits in each element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`checked_shr`](Self::checked_shr).
    #[inline]
    #[must_use]
    pub fn checked_shr_scalar(self, rhs: u32) -> Option<Self> {
        let (result, overflow) = self.overflowing_shr_scalar(rhs);
        (!overflow).then_some(result)
    }

    /// Strict integer negation. Computes `-self`, panicking if overflow
    /// occurred.
    ///
    /// For signed integers, overflow occurs on `self == MIN`. For unsigned
    /// integers, overflow occurs on `self != 0`.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_neg(self) -> Self {
        let (result, overflow) = self.overflowing_neg();
        assert!(!overflow.any(), "attempt to negate with overflow");
        result
    }

    /// Strict integer addition. Computes `self + rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_add(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_add(rhs);
        assert!(!overflow.any(), "attempt to add with overflow");
        result
    }

    /// Strict integer subtraction. Computes `self - rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_sub(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_sub(rhs);
        assert!(!overflow.any(), "attempt to subtract with overflow");
        result
    }

    /// Strict integer multiplication. Computes `self * rhs`, panicking if
    /// overflow occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_mul(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_mul(rhs);
        assert!(!overflow.any(), "attempt to multiply with overflow");
        result
    }

    /// Strict integer division. Computes `self / rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled. Also panics if any element of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_div(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_div(rhs);
        assert!(!overflow.any(), "attempt to divide with overflow");
        result
    }

    /// Strict integer remainder. Computes `self % rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled. Also panics if any element of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_rem(self, rhs: Self) -> Self {
        let (result, overflow) = self.overflowing_rem(rhs);
        assert!(
            !overflow.any(),
            "attempt to calculate the remainder with overflow"
        );
        result
    }

    /// Strict shift left. Computes `self << rhs`, panicking if `rhs` is larger
    /// than or equal to the number of bits in each element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`strict_shl_scalar`](Self::strict_shl_scalar), which can be faster
    /// than this function.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_shl(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        let (result, overflow) = self.overflowing_shl(rhs);
        assert!(!overflow.any(), "attempt to shift left with overflow");
        result
    }

    /// Strict shift left. Computes `self << rhs`, panicking if `rhs` is larger
    /// than or equal to the number of bits in each element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`strict_shl`](Self::strict_shl).
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_shl_scalar(self, rhs: u32) -> Self {
        let (result, overflow) = self.overflowing_shl_scalar(rhs);
        assert!(!overflow, "attempt to shift left with overflow");
        result
    }

    /// Strict shift right. Computes `self >> rhs`, panicking if `rhs` is larger
    /// than or equal to the number of bits in each element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`strict_shr_scalar`](Self::strict_shr_scalar), which can be faster
    /// than this function.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_shr(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        let (result, overflow) = self.overflowing_shr(rhs);
        assert!(!overflow.any(), "attempt to shift right with overflow");
        result
    }

    /// Strict shift right. Computes `self >> rhs`, panicking if `rhs` is larger
    /// than or equal to the number of bits in each element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`strict_shr`](Self::strict_shr).
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_shr_scalar(self, rhs: u32) -> Self {
        let (result, overflow) = self.overflowing_shr_scalar(rhs);
        assert!(!overflow, "attempt to shift right with overflow");
        result
    }

    /// Unbounded shift left. Computes `self << rhs`, without bounding the value
    /// of `rhs`.
    ///
    /// If `rhs` is larger or equal to the number of bits in each element, the
    /// entire value is shifted out, and `0` is returned.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`unbounded_shl_scalar`](Self::unbounded_shl_scalar), which can be
    /// faster than this function.
    #[inline]
    #[must_use]
    pub fn unbounded_shl(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::unbounded_shl(self, rhs))
    }

    /// Unbounded shift left. Computes `self << rhs`, without bounding the value
    /// of `rhs`.
    ///
    /// If `rhs` is larger or equal to the number of bits in each element, the
    /// entire value is shifted out, and `0` is returned.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`unbounded_shl`](Self::unbounded_shl).
    #[inline]
    #[must_use]
    pub fn unbounded_shl_scalar(self, rhs: u32) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::unbounded_shl_scalar(
            self, rhs
        ))
    }

    /// Unbounded shift right. Computes `self >> rhs`, without bounding the value
    /// of `rhs`.
    ///
    /// If `rhs` is larger or equal to the number of bits in each element, the
    /// entire value is shifted out. For unsigned integers, this yields `0`. For
    /// signed integers, this yields `0` for positive numbers and `-1` for
    /// negative numbers.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`unbounded_shr_scalar`](Self::unbounded_shr_scalar), which can be
    /// faster than this function.
    #[inline]
    #[must_use]
    pub fn unbounded_shr(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::unbounded_shr(self, rhs))
    }

    /// Unbounded shift right. Computes `self >> rhs`, without bounding the value
    /// of `rhs`.
    ///
    /// If `rhs` is larger or equal to the number of bits in each element, the
    /// entire value is shifted out. For unsigned integers, this yields `0`. For
    /// signed integers, this yields `0` for positive numbers and `-1` for
    /// negative numbers.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`unbounded_shr`](Self::unbounded_shr).
    #[inline]
    #[must_use]
    pub fn unbounded_shr_scalar(self, rhs: u32) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::unbounded_shr_scalar(
            self, rhs
        ))
    }

    /// Computes `self + rhs`, saturating at the numeric bounds instead of
    /// overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_add(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::saturating_add(self, rhs))
    }

    /// Computes `self - rhs`, saturating at the numeric bounds instead of
    /// overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_sub(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::saturating_sub(self, rhs))
    }

    /// Computes `self * rhs`, saturating at the numeric bounds instead of
    /// overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_mul(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::saturating_mul(self, rhs))
    }

    /// Computes `self / rhs`, saturating at the numeric bounds instead of
    /// overflowing.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn saturating_div(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::saturating_div(self, rhs))
    }

    /// Wrapping (modular) negation. Computes `-self`, wrapping around at the
    /// boundary of the type.
    ///
    /// For signed integers, this wraps `-MIN` (`MAX + 1`) to `MIN` again. For
    /// unsigned integers, this is equivalent to wrapping `0 - self`.
    #[inline]
    #[must_use]
    pub fn wrapping_neg(self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_neg(self))
    }

    /// Computes `self + rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_add(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_add(self, rhs))
    }

    /// Computes `self - rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_sub(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_sub(self, rhs))
    }

    /// Computes `self * rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_mul(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_mul(self, rhs))
    }

    /// Computes `self / rhs`, wrapping around at the boundary of the type.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn wrapping_div(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_div(self, rhs))
    }

    /// Computes `self % rhs`, wrapping around at the boundary of the type.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn wrapping_rem(self, rhs: Self) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_rem(self, rhs))
    }

    /// Computes `self << mask(rhs)`, where `mask` removes any high-order bits
    /// of `rhs` that would cause the shift to exceed the number of bits in each
    /// element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`wrapping_shl_scalar`](Self::wrapping_shl_scalar), which can be faster
    /// than this function.
    #[inline]
    #[must_use]
    pub fn wrapping_shl(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_shl(self, rhs))
    }

    /// Computes `self << mask(rhs)`, where `mask` removes any high-order bits
    /// of `rhs` that would cause the shift to exceed the number of bits in each
    /// element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`wrapping_shl`](Self::wrapping_shl).
    #[inline]
    #[must_use]
    pub fn wrapping_shl_scalar(self, rhs: u32) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_shl_scalar(
            self, rhs
        ))
    }

    /// Computes `self >> mask(rhs)`, where `mask` removes any high-order bits
    /// of `rhs` that would cause the shift to exceed the number of bits in each
    /// element.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`wrapping_shr_scalar`](Self::wrapping_shr_scalar), which can be faster
    /// than this function.
    #[inline]
    #[must_use]
    pub fn wrapping_shr(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_shr(self, rhs))
    }

    /// Computes `self >> mask(rhs)`, where `mask` removes any high-order bits
    /// of `rhs` that would cause the shift to exceed the number of bits in each
    /// element.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over [`wrapping_shr`](Self::wrapping_shr).
    #[inline]
    #[must_use]
    pub fn wrapping_shr_scalar(self, rhs: u32) -> Self {
        specialize!(<T as IntegerVectorBackend<N, A>>::wrapping_shr_scalar(
            self, rhs
        ))
    }

    /// Returns wrapping (modular) negation, and a vector mask indicating
    /// whether overflow occured in each component index.
    ///
    /// For signed integers, overflow occurs for `self == MIN`. For unsigned
    /// integers, overflow occurs for `self != 0`.
    #[inline]
    #[must_use]
    pub fn overflowing_neg(self) -> (Self, Mask<N, T, A>) {
        (
            self.wrapping_neg(),
            if T::IS_SIGNED {
                self.eq_mask(const { Self::splat(T::MIN) })
            } else {
                self.ne_mask(Self::ZERO)
            },
        )
    }

    /// Calculates `self + rhs`.
    ///
    /// Returns a tuple of the addition along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_add(self, rhs: Self) -> (Self, Mask<N, T, A>) {
        specialize!(<T as IntegerVectorBackend<N, A>>::overflowing_add(
            self, rhs
        ))
    }

    /// Calculates `self - rhs`.
    ///
    /// Returns a tuple of the subtraction along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_sub(self, rhs: Self) -> (Self, Mask<N, T, A>) {
        specialize!(<T as IntegerVectorBackend<N, A>>::overflowing_sub(
            self, rhs
        ))
    }

    /// Calculates `self * rhs`.
    ///
    /// Returns a tuple of the multiplication along with a vector mask
    /// indicating whether an arithmetic overflow occured in each component
    /// index. If an overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_mul(self, rhs: Self) -> (Self, Mask<N, T, A>) {
        specialize!(<T as IntegerVectorBackend<N, A>>::overflowing_mul(
            self, rhs
        ))
    }

    /// Calculates `self / rhs`.
    ///
    /// Returns a tuple of the division along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    ///
    /// # Panics
    ///
    /// Panics if any element of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn overflowing_div(self, rhs: Self) -> (Self, Mask<N, T, A>) {
        (
            self.wrapping_div(rhs),
            if T::IS_SIGNED {
                self.eq_mask(const { Self::splat(T::MIN) })
                    & rhs.eq_mask(const { Self::splat(T::ALL_BITS_ONE) })
            } else {
                Mask::splat(false)
            },
        )
    }

    /// Calculates `self % rhs`.
    ///
    /// Returns a tuple of the remainder along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    ///
    /// # Panics
    ///
    /// Panics if any element of `rhs` is `0`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn overflowing_rem(self, rhs: Self) -> (Self, Mask<N, T, A>) {
        (
            self.wrapping_rem(rhs),
            if T::IS_SIGNED {
                self.eq_mask(const { Self::splat(T::MIN) })
                    & rhs.eq_mask(const { Self::splat(T::ALL_BITS_ONE) })
            } else {
                Mask::splat(false)
            },
        )
    }

    /// Returns [`wrapping_shl`](Self::wrapping_shl) and a vector mask
    /// indicating whether overflow occured in each component index.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`overflowing_shl_scalar`](Self::overflowing_shl_scalar), which can be
    /// faster than this function.
    #[inline]
    #[must_use]
    pub fn overflowing_shl(
        self,
        rhs: Vector<N, T::Unsigned, A>,
    ) -> (Self, Mask<N, T::Unsigned, A>) {
        (
            self.wrapping_shl(rhs),
            rhs.ge_mask(const { Vector::splat(T::Unsigned::BITS_AS_SELF) }),
        )
    }

    /// Returns [`wrapping_shl_scalar`](Self::wrapping_shl_scalar) and a boolean
    /// indicating whether overflow occured in each component index.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over
    /// [`overflowing_shl`](Self::overflowing_shl).
    #[inline]
    #[must_use]
    pub fn overflowing_shl_scalar(self, rhs: u32) -> (Self, bool) {
        (self.wrapping_shl_scalar(rhs), rhs >= T::BITS)
    }

    /// Returns [`wrapping_shr`](Self::wrapping_shr) and a vector mask
    /// indicating whether overflow occured in each component index.
    ///
    /// If your `rhs` is a uniform value, consider using
    /// [`overflowing_shr_scalar`](Self::overflowing_shr_scalar), which can be
    /// faster than this function.
    #[inline]
    #[must_use]
    pub fn overflowing_shr(
        self,
        rhs: Vector<N, T::Unsigned, A>,
    ) -> (Self, Mask<N, T::Unsigned, A>) {
        (
            self.wrapping_shr(rhs),
            rhs.ge_mask(const { Vector::splat(T::Unsigned::BITS_AS_SELF) }),
        )
    }

    /// Returns [`wrapping_shr_scalar`](Self::wrapping_shr_scalar) and a boolean
    /// indicating whether overflow occured in each component index.
    ///
    /// Shifting by a uniform `rhs` can be faster than shifting by a vector.
    /// Prefer using this function over
    /// [`overflowing_shr`](Self::overflowing_shr).
    #[inline]
    #[must_use]
    pub fn overflowing_shr_scalar(self, rhs: u32) -> (Self, bool) {
        (self.wrapping_shr_scalar(rhs), rhs >= T::BITS)
    }
}

macro_rules! impl_conflicting_items {
    ($T:ident) => {
        // See the `cfg(doc)` usage of `conflicting_items`.
        #[cfg(not(doc))]
        impl<const N: usize, A: Alignment> Vector<N, $T, A>
        where
            Dim<N>: TwoThreeOrFour,
        {
            conflicting_items!($T);
        }
    };
}
impl_conflicting_items!(i8);
impl_conflicting_items!(i16);
impl_conflicting_items!(i32);
impl_conflicting_items!(i64);
impl_conflicting_items!(i128);
impl_conflicting_items!(isize);
impl_conflicting_items!(u8);
impl_conflicting_items!(u16);
impl_conflicting_items!(u32);
impl_conflicting_items!(u64);
impl_conflicting_items!(u128);
impl_conflicting_items!(usize);

#[cfg(test)]
mod tests {
    use crate::{
        Mask, PrimitiveInteger, Vector,
        test_utils::{assert_panic_test_eq, assert_test_eq, for_types, random_iter},
    };

    #[test]
    fn test_constants() {
        for_types!(|N, T: PrimitiveInteger, A| {
            assert_eq!(Vector::<N, T, A>::MIN, Vector::splat(T::MIN));
            assert_eq!(Vector::<N, T, A>::MAX, Vector::splat(T::MAX));
        });
    }

    #[test]
    fn test_max() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_eq!(
                    vector_a.max(vector_b),
                    Vector::from_fn(|i| vector_a[i].max(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_min() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_eq!(
                    vector_a.min(vector_b),
                    Vector::from_fn(|i| vector_a[i].min(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_clamp() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector, min, max] in random_iter::<[Vector<N, T, A>; 3]>() {
                if cfg!(debug_assertions) {
                    assert_panic_test_eq!(
                        vector.clamp(min, max),
                        Vector::from_fn(|i| vector[i].clamp(min[i], max[i]))
                    );
                } else if min.le_mask(max).all() {
                    assert_test_eq!(
                        vector.clamp(min, max),
                        Vector::from_fn(|i| vector[i].clamp(min[i], max[i]))
                    );
                }
            }
        });
    }

    #[test]
    fn test_max_element() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(vector.max_element(), vector.iter().max().unwrap());
            }
        });
    }

    #[test]
    fn test_min_element() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(vector.min_element(), vector.iter().min().unwrap());
            }
        });
    }

    #[test]
    fn test_checked_neg() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_test_eq!(
                    vector.checked_neg(),
                    Vector::option_from_fn(|i| vector[i].checked_neg())
                );
            }
        });
    }

    #[test]
    fn test_checked_add() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[2, 3], [T::MAX - 1, 3], [T::MAX - 1, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_test_eq!(
                    vector_a.checked_add(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_add(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MIN + 1, -3], [T::MIN + 1, -1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_test_eq!(
                    vector_a.checked_add(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_add(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_sub() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MIN + 1, 3], [T::MIN + 1, 1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_test_eq!(
                    vector_a.checked_sub(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_sub(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -3], [T::MAX - 1, -1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_test_eq!(
                    vector_a.checked_sub(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_sub(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_mul() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MAX - 1, 2], [T::MAX, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_test_eq!(
                    vector_a.checked_mul(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_mul(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -2], [T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_test_eq!(
                    vector_a.checked_mul(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_mul(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_div() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_test_eq!(
                    vector_a.checked_div(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_div(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_test_eq!(
                    vector_a.checked_div(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_div(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_rem() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_test_eq!(
                    vector_a.checked_rem(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_rem(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_test_eq!(
                    vector_a.checked_rem(vector_b),
                    Vector::option_from_fn(|i| vector_a[i].checked_rem(vector_b[i]))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_checked_shl() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_test_eq!(
                    a.checked_shl(b),
                    Vector::option_from_fn(|i| a[i].checked_shl(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_checked_shl_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_test_eq!(
                    a.checked_shl_scalar(b),
                    Vector::option_from_fn(|i| a[i].checked_shl(b))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_checked_shr() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_test_eq!(
                    a.checked_shr(b),
                    Vector::option_from_fn(|i| a[i].checked_shr(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_checked_shr_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_test_eq!(
                    a.checked_shr_scalar(b),
                    Vector::option_from_fn(|i| a[i].checked_shr(b))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_neg() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_panic_test_eq!(
                    vector.strict_neg(),
                    Vector::from_fn(|i| vector[i].strict_neg())
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_add() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_panic_test_eq!(
                    vector_a.strict_add(vector_b),
                    Vector::from_fn(|i| vector_a[i].strict_add(vector_b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_sub() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_panic_test_eq!(
                    vector_a.strict_sub(vector_b),
                    Vector::from_fn(|i| vector_a[i].strict_sub(vector_b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_mul() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_panic_test_eq!(
                    vector_a.strict_mul(vector_b),
                    Vector::from_fn(|i| vector_a[i].strict_mul(vector_b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_div() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_panic_test_eq!(
                    vector_a.strict_div(vector_b),
                    Vector::from_fn(|i| vector_a[i].strict_div(vector_b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_rem() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_panic_test_eq!(
                    vector_a.strict_rem(vector_b),
                    Vector::from_fn(|i| vector_a[i].strict_rem(vector_b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_strict_shl() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_panic_test_eq!(
                    a.strict_shl(b),
                    Vector::from_fn(|i| a[i].strict_shl(b[i] as u32))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_shl_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_panic_test_eq!(
                    a.strict_shl_scalar(b),
                    Vector::from_fn(|i| a[i].strict_shl(b))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_strict_shr() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_panic_test_eq!(
                    a.strict_shr(b),
                    Vector::from_fn(|i| a[i].strict_shr(b[i] as u32))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_shr_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_panic_test_eq!(
                    a.strict_shr_scalar(b),
                    Vector::from_fn(|i| a[i].strict_shr(b))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_unbounded_shl() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.unbounded_shl(b),
                    Vector::from_fn(|i| a[i].unbounded_shl(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_unbounded_shl_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.unbounded_shl_scalar(b),
                    Vector::from_fn(|i| a[i].unbounded_shl(b))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_unbounded_shr() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.unbounded_shr(b),
                    Vector::from_fn(|i| a[i].unbounded_shr(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_unbounded_shr_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.unbounded_shr_scalar(b),
                    Vector::from_fn(|i| a[i].unbounded_shr(b))
                );
            }
        });
    }

    #[test]
    fn test_saturating_add() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[2, 3], [T::MAX - 1, 3], [T::MAX - 1, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.saturating_add(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_add(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MIN + 1, -3], [T::MIN + 1, -1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.saturating_add(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_add(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MIN + 1, 3], [T::MIN + 1, 1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.saturating_sub(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_sub(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -3], [T::MAX - 1, -1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.saturating_sub(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_sub(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_mul() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MAX - 1, 2], [T::MAX, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.saturating_mul(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_mul(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -2], [T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.saturating_mul(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_mul(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_div() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>()
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.saturating_div(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_div(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.saturating_div(vector_b),
                    Vector::from_fn(|i| vector_a[i].saturating_div(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_neg() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_panic_test_eq!(
                    vector.wrapping_neg(),
                    Vector::from_fn(|i| vector[i].wrapping_neg())
                );
            }
        });
    }

    #[test]
    fn test_wrapping_add() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[2, 3], [T::MAX - 1, 3], [T::MAX - 1, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.wrapping_add(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_add(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MIN + 1, -3], [T::MIN + 1, -1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.wrapping_add(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_add(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_sub() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MIN + 1, 3], [T::MIN + 1, 1], [T::MIN, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.wrapping_sub(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_sub(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -3], [T::MAX - 1, -1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.wrapping_sub(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_sub(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_mul() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in [[3, 2], [T::MAX - 1, 2], [T::MAX, 1], [T::MAX, 0]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .chain(random_iter())
            {
                assert_eq!(
                    vector_a.wrapping_mul(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_mul(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX - 1, -2], [T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
            {
                assert_eq!(
                    vector_a.wrapping_mul(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_mul(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_div() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>()
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.wrapping_div(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_div(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.wrapping_div(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_div(vector_b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_rem() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>()
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.wrapping_rem(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_rem(vector_b[i]))
                );
            }
        });
        for_types!(|N, T: PrimitiveSigned, A| {
            for [vector_a, vector_b] in [[T::MAX, -1], [T::MIN, -1]]
                .into_iter()
                .map(|values| values.map(Vector::<N, T, A>::splat))
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.wrapping_rem(vector_b),
                    Vector::from_fn(|i| vector_a[i].wrapping_rem(vector_b[i]))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_wrapping_shl() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.wrapping_shl(b),
                    Vector::from_fn(|i| a[i].wrapping_shl(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_shl_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.wrapping_shl_scalar(b),
                    Vector::from_fn(|i| a[i].wrapping_shl(b))
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_wrapping_shr() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.wrapping_shr(b),
                    Vector::from_fn(|i| a[i].wrapping_shr(b[i] as u32))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_shr_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.wrapping_shr_scalar(b),
                    Vector::from_fn(|i| a[i].wrapping_shr(b))
                );
            }
        });
    }

    #[test]
    fn test_overflowing_neg() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.overflowing_neg(),
                    (
                        Vector::from_fn(|i| vector[i].overflowing_neg().0),
                        Mask::from_fn(|i| vector[i].overflowing_neg().1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_add() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_eq!(
                    vector_a.overflowing_add(vector_b),
                    (
                        Vector::from_fn(|i| vector_a[i].overflowing_add(vector_b[i]).0),
                        Mask::from_fn(|i| vector_a[i].overflowing_add(vector_b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_eq!(
                    vector_a.overflowing_sub(vector_b),
                    (
                        Vector::from_fn(|i| vector_a[i].overflowing_sub(vector_b[i]).0),
                        Mask::from_fn(|i| vector_a[i].overflowing_sub(vector_b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_mul() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>() {
                assert_eq!(
                    vector_a.overflowing_mul(vector_b),
                    (
                        Vector::from_fn(|i| vector_a[i].overflowing_mul(vector_b[i]).0),
                        Mask::from_fn(|i| vector_a[i].overflowing_mul(vector_b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_div() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>()
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.overflowing_div(vector_b),
                    (
                        Vector::from_fn(|i| vector_a[i].overflowing_div(vector_b[i]).0),
                        Mask::from_fn(|i| vector_a[i].overflowing_div(vector_b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_rem() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for [vector_a, vector_b] in random_iter::<[Vector<N, T, A>; 2]>()
                .filter(|[_, b]| !cfg!(target_family = "wasm") || b.ne_mask(Vector::splat(0)).all())
            {
                assert_panic_test_eq!(
                    vector_a.overflowing_rem(vector_b),
                    (
                        Vector::from_fn(|i| vector_a[i].overflowing_rem(vector_b[i]).0),
                        Mask::from_fn(|i| vector_a[i].overflowing_rem(vector_b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_overflowing_shl() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.overflowing_shl(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_shl(b[i] as u32).0),
                        Mask::from_fn(|i| a[i].overflowing_shl(b[i] as u32).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_shl_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.overflowing_shl_scalar(b).0,
                    Vector::from_fn(|i| a[i].overflowing_shl(b).0),
                );
                for i in 0..N {
                    assert_eq!(a.overflowing_shl_scalar(b).1, a[i].overflowing_shl(b).1);
                }
            }
        });
    }

    #[test]
    #[expect(clippy::unnecessary_cast)]
    fn test_overflowing_shr() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(
                Vector<N, T, A>,
                Vector<N, <T as PrimitiveInteger>::Unsigned, A>,
            )>() {
                // Wrap `b` such that it can be converted to `u32` without
                // truncation.
                let b = b & (u32::MAX as TUnsigned);

                assert_eq!(
                    a.overflowing_shr(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_shr(b[i] as u32).0),
                        Mask::from_fn(|i| a[i].overflowing_shr(b[i] as u32).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_shr_scalar() {
        for_types!(|N, T: PrimitiveInteger, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, u32)>() {
                assert_eq!(
                    a.overflowing_shr_scalar(b).0,
                    Vector::from_fn(|i| a[i].overflowing_shr(b).0),
                );
                for i in 0..N {
                    assert_eq!(a.overflowing_shr_scalar(b).1, a[i].overflowing_shr(b).1);
                }
            }
        });
    }
}
