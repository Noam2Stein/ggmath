use crate::{
    Alignment, Dim, Mask, PrimitiveSigned, TwoThreeOrFour, Vector,
    backend::SignedVectorBackend,
    utils::{specialize, transmute_generic},
};

/// Contains signed-integer vector items that cannot be part of the generic
/// implementation, because their names conflict with float vector items.
///
/// This will be solved once the type system allows disjoint trait
/// implementations.
macro_rules! conflicting_items {
    ($T:ident) => {
        /// Returns the absolute values of the elements of `self`.
        ///
        /// Equivalent to `(self.x.abs(), self.y.abs(), ...)`.
        ///
        /// # Panics
        ///
        /// When debug assertions or overflow checks are enabled:
        ///
        /// Panics if any component is [`MIN`].
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec3;
        /// #
        /// let vector = Vec3::<i32>::new(7, -1, -3);
        /// assert_eq!(vector.abs(), Vec3::new(7, 1, 3));
        /// ```
        ///
        /// [`MIN`]: i32::MIN
        #[inline]
        #[must_use]
        #[track_caller]
        pub fn abs(self) -> Self {
            debug_assert!(
                self.ne_mask(Self::MIN).all(),
                "cannot negate MIN: {self:?}.abs()"
            );

            specialize!(<$T as SignedVectorBackend<N, A>>::wrapping_abs(self))
        }

        /// Returns the signum of the elements of `self`.
        ///
        /// Equivalent to `(self.x.signum(), self.y.signum(), ...)`.
        ///
        /// For each element:
        ///
        /// - `0` if the element is zero
        /// - `1` if the element is positive
        /// - `-1` if the element is negative
        ///
        /// # Examples
        ///
        /// ```
        /// # use ggmath::Vec4;
        /// #
        /// let vector = Vec4::<i32>::new(7, -1, -3, 0);
        /// assert_eq!(vector.signum(), Vec4::new(1, -1, -1, 0));
        /// ```
        #[inline]
        #[must_use]
        pub fn signum(self) -> Self {
            specialize!(<$T as SignedVectorBackend<N, A>>::signum(self))
        }
    };
}

impl<const N: usize, T, A: Alignment> Vector<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: PrimitiveSigned,
{
    // When generating documentation, Rust does not care that these items are
    // conflicting. This allows us to cheat by showing these items in a generic
    // context in documentation, but making them separate in all other cases.
    //
    // This makes documentation way easier to read, so its worth it even if its
    // slightly lying (the fact that these functions are not available in
    // generic contexts is mentioned in the docs for `PrimitiveSigned`).
    #[cfg(doc)]
    conflicting_items!(T);

    /// Returns a vector mask where each element is `true` if the corresponding
    /// element of `self` is positive, and `false` if it is zero or negative.
    ///
    /// Equivalent to `(self.x.is_positive(), self.y.is_positive(), ...)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mask4, Vec4};
    /// #
    /// let vector = Vec4::new(1, -2, -3, 4);
    /// let mask = vector.positive_mask();
    ///
    /// assert_eq!(mask, Mask4::new(true, false, false, true));
    /// ```
    #[inline]
    #[must_use]
    pub fn positive_mask(self) -> Mask<N, T, A> {
        specialize!(<T as SignedVectorBackend<N, A>>::positive_mask(self))
    }

    /// Returns a vector mask where each element is `true` if the corresponding
    /// element of `self` is negative, and `false` if it is zero or positive.
    ///
    /// Equivalent to `(self.x.is_negative(), self.y.is_negative(), ...)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::{Mask4, Vec4};
    /// #
    /// let vector = Vec4::new(1, -2, -3, 4);
    /// let mask = vector.negative_mask();
    ///
    /// assert_eq!(mask, Mask4::new(false, true, true, false));
    /// ```
    #[inline]
    #[must_use]
    pub fn negative_mask(self) -> Mask<N, T, A> {
        specialize!(<T as SignedVectorBackend<N, A>>::negative_mask(self))
    }

    /// Returns the bit patterns of `self` reinterpreted as unsigned integers of
    /// the same size.
    ///
    /// This produces the same result as [`as`] conversions, but ensures that
    /// the bit-width remains the same.
    ///
    /// [`as`]: https://rust-for-c-programmers.com/ch16/16_2_primitive_casting_with_as.html
    #[inline]
    #[must_use]
    pub const fn cast_unsigned(self) -> Vector<N, T::Unsigned, A> {
        if const { size_of::<Vector<N, T, A>>() == size_of::<Vector<N, T::Unsigned, A>>() } {
            // SAFETY: Both types accept all bit-patterns.
            unsafe { transmute_generic::<Vector<N, T, A>, Vector<N, T::Unsigned, A>>(self) }
        } else {
            // SAFETY: Both types accept all bit-patterns.
            Vector::from_array(unsafe {
                transmute_generic::<[T; N], [T::Unsigned; N]>(self.to_array())
            })
        }
    }

    /// Computes the absolute values of `self`, returning unsigned integers
    /// (making overflow impossible).
    #[inline]
    #[must_use]
    pub fn unsigned_abs(self) -> Vector<N, T::Unsigned, A> {
        self.wrapping_abs().cast_unsigned()
    }

    /// Checked addition with unsigned integers. Computes `self + rhs`,
    /// returning `None` if overflow occurred.
    #[inline]
    #[must_use]
    pub fn checked_add_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_add_unsigned(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Checked subtraction with unsigned integers. Computes `self + rhs`,
    /// returning `None` if overflow occurred.
    #[inline]
    #[must_use]
    pub fn checked_sub_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_sub_unsigned(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Computes the absolute values of `self`, returning `None` if overflow
    /// occured for any component.
    #[inline]
    #[must_use]
    pub fn checked_abs(self) -> Option<Self> {
        let (result, overflow) = self.overflowing_abs();
        (!overflow.any()).then_some(result)
    }

    /// Computes `self + rhs` with an unsigned `rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_add_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        let (result, overflow) = self.overflowing_add_unsigned(rhs);
        assert!(!overflow.any(), "attempt to add with overflow");
        result
    }

    /// Computes `self - rhs` with an unsigned `rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_sub_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        let (result, overflow) = self.overflowing_sub_unsigned(rhs);
        assert!(!overflow.any(), "attempt to subtract with overflow");
        result
    }

    /// Computes the absolute values of `self`, panicking if overflow occured
    /// for any component.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_abs(self) -> Self {
        let (result, overflow) = self.overflowing_abs();
        assert!(!overflow.any(), "attempt to negate with overflow");
        result
    }

    /// Saturating negation. Computes `-self`, saturating `-MIN` (`MAX + 1`) to
    /// `MAX` instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_neg(self) -> Self {
        specialize!(<T as SignedVectorBackend<N, A>>::saturating_neg(self))
    }

    /// Saturating addition with unsigned integers. Computes `self + rhs`,
    /// saturating at the numeric bounds instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_add_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as SignedVectorBackend<N, A>>::saturating_add_unsigned(
            self, rhs
        ))
    }

    /// Saturating subtraction with unsigned integers. Computes `self - rhs`,
    /// saturating at the numeric bounds instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_sub_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        specialize!(<T as SignedVectorBackend<N, A>>::saturating_sub_unsigned(
            self, rhs
        ))
    }

    /// Saturating absolute value. Computes `self.abs()`, returning `MAX` if
    /// `self == MIN` instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_abs(self) -> Self {
        specialize!(<T as SignedVectorBackend<N, A>>::saturating_abs(self))
    }

    /// Wrapping (modular) addition with unsigned integers. Computes
    /// `self + rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_add_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        self.wrapping_add(rhs.cast_signed())
    }

    /// Wrapping (modular) subtraction with unsigned integers. Computes
    /// `self - rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_sub_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> Self {
        self.wrapping_sub(rhs.cast_signed())
    }

    /// Wrapping (modular) absolute value. Computes `self.abs()`, wrapping the
    /// result of `MIN.abs()` (`MAX + 1`) to `MIN` again.
    #[inline]
    #[must_use]
    pub fn wrapping_abs(self) -> Self {
        specialize!(<T as SignedVectorBackend<N, A>>::wrapping_abs(self))
    }

    /// Calculates `self + rhs` with an unsigned `rhs`.
    ///
    /// Returns a tuple of the addition along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_add_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> (Self, Mask<N, T, A>) {
        specialize!(<T as SignedVectorBackend<N, A>>::overflowing_add_unsigned(
            self, rhs
        ))
    }

    /// Calculates `self - rhs` with an unsigned `rhs`.
    ///
    /// Returns a tuple of the subtraction along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_sub_unsigned(self, rhs: Vector<N, T::Unsigned, A>) -> (Self, Mask<N, T, A>) {
        specialize!(<T as SignedVectorBackend<N, A>>::overflowing_sub_unsigned(
            self, rhs
        ))
    }

    /// Computes the absolute value of `self`.
    ///
    /// Returns a tuple of `self.wrapping_abs()` along with a vector mask
    /// indicating whether an overflow occured.
    #[inline]
    #[must_use]
    pub fn overflowing_abs(self) -> (Self, Mask<N, T, A>) {
        (self.wrapping_abs(), self.eq_mask(Self::splat(T::MIN)))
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

#[cfg(test)]
mod tests {
    use crate::{
        Mask, Vec3A, Vector,
        test_utils::{assert_panic_test_eq, for_types, random_iter},
    };

    #[test]
    fn test_positive_mask() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.positive_mask(),
                    Mask::from_fn(|i| vector[i].is_positive())
                );
            }
        });
    }

    #[test]
    fn test_negative_mask() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.negative_mask(),
                    Mask::from_fn(|i| vector[i].is_negative())
                );
            }
        });
    }

    #[test]
    fn test_cast_unsigned() {
        for_types!(|T: PrimitiveSigned| {
            let vector = Vec3A::<T>::new(1, -1, T::MAX);
            assert_eq!(vector.cast_unsigned(), vector.map(T::cast_unsigned));
        });
    }

    #[test]
    fn test_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_panic_test_eq!(vector.abs(), vector.map(T::abs));
            }
        });
    }

    #[test]
    fn test_signum() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_panic_test_eq!(vector.signum(), vector.map(T::signum));
            }
        });
    }

    #[test]
    fn test_unsigned_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(vector.unsigned_abs(), vector.map(T::unsigned_abs));
            }
        });
    }

    #[test]
    fn test_checked_add_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.checked_add_unsigned(b),
                    Vector::option_from_fn(|i| a[i].checked_add_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_sub_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.checked_sub_unsigned(b),
                    Vector::option_from_fn(|i| a[i].checked_sub_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.checked_abs(),
                    Vector::option_from_fn(|i| vector[i].checked_abs())
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_add_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_panic_test_eq!(
                    a.strict_add_unsigned(b),
                    Vector::from_fn(|i| a[i].strict_add_unsigned(b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_sub_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_panic_test_eq!(
                    a.strict_sub_unsigned(b),
                    Vector::from_fn(|i| a[i].strict_sub_unsigned(b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_panic_test_eq!(vector.strict_abs(), vector.map(T::strict_abs));
            }
        });
    }

    #[test]
    fn test_saturating_neg() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.saturating_neg(),
                    Vector::from_fn(|i| vector[i].saturating_neg())
                );
            }
        });
    }

    #[test]
    fn test_saturating_add_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.saturating_add_unsigned(b),
                    Vector::from_fn(|i| a[i].saturating_add_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.saturating_sub_unsigned(b),
                    Vector::from_fn(|i| a[i].saturating_sub_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(vector.saturating_abs(), vector.map(T::saturating_abs));
            }
        });
    }

    #[test]
    fn test_wrapping_add_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.wrapping_add_unsigned(b),
                    Vector::from_fn(|i| a[i].wrapping_add_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_sub_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.wrapping_sub_unsigned(b),
                    Vector::from_fn(|i| a[i].wrapping_sub_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(vector.wrapping_abs(), vector.map(T::wrapping_abs));
            }
        });
    }

    #[test]
    fn test_overflowing_add_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.overflowing_add_unsigned(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_add_unsigned(b[i]).0),
                        Mask::from_fn(|i| a[i].overflowing_add_unsigned(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub_unsigned() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TUnsigned, A>)>() {
                assert_eq!(
                    a.overflowing_sub_unsigned(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_sub_unsigned(b[i]).0),
                        Mask::from_fn(|i| a[i].overflowing_sub_unsigned(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_abs() {
        for_types!(|N, T: PrimitiveSigned, A| {
            for vector in random_iter::<Vector<N, T, A>>() {
                assert_eq!(
                    vector.overflowing_abs(),
                    (
                        vector.map(|x| x.overflowing_abs().0),
                        Mask::from_fn(|i| vector[i].overflowing_abs().1),
                    )
                );
            }
        });
    }
}
