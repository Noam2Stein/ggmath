use crate::{
    Alignment, Dim, Mask, PrimitiveUnsigned, TwoThreeOrFour, Vector,
    backend::UnsignedVectorBackend,
    utils::{specialize, transmute_generic},
};

impl<const N: usize, T, A: Alignment> Vector<N, T, A>
where
    Dim<N>: TwoThreeOrFour,
    T: PrimitiveUnsigned,
{
    /// Returns the bit patterns of `self` reinterpreted as signed integers of
    /// the same size.
    ///
    /// This produces the same result as [`as`] conversions, but ensures that
    /// the bit-width remains the same.
    ///
    /// [`as`]: https://rust-for-c-programmers.com/ch16/16_2_primitive_casting_with_as.html
    #[inline]
    #[must_use]
    pub const fn cast_signed(self) -> Vector<N, T::Signed, A> {
        if const { size_of::<Vector<N, T, A>>() == size_of::<Vector<N, T::Signed, A>>() } {
            // SAFETY: Both types accept all bit-patterns.
            unsafe { transmute_generic::<Vector<N, T, A>, Vector<N, T::Signed, A>>(self) }
        } else {
            // SAFETY: Both types accept all bit-patterns.
            Vector::from_array(unsafe {
                transmute_generic::<[T; N], [T::Signed; N]>(self.to_array())
            })
        }
    }

    /// Checked addition with signed integers. Computes `self + rhs`,
    /// returning `None` if overflow occurred.
    #[inline]
    #[must_use]
    pub fn checked_add_signed(self, rhs: Vector<N, T::Signed, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_add_signed(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Checked subtraction with signed integers. Computes `self - rhs`,
    /// returning `None` if overflow occurred.
    #[inline]
    #[must_use]
    pub fn checked_sub_signed(self, rhs: Vector<N, T::Signed, A>) -> Option<Self> {
        let (result, overflow) = self.overflowing_sub_signed(rhs);
        (!overflow.any()).then_some(result)
    }

    /// Computes `self + rhs` with a signed `rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_add_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        let (result, overflow) = self.overflowing_add_signed(rhs);
        assert!(!overflow.any(), "attempt to add with overflow");
        result
    }

    /// Computes `self - rhs` with a signed `rhs`, panicking if overflow
    /// occurred.
    ///
    /// # Panics
    ///
    /// Panics on overflow, regardless of whether overflow checks or debug
    /// assertions are enabled.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn strict_sub_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        let (result, overflow) = self.overflowing_sub_signed(rhs);
        assert!(!overflow.any(), "attempt to subtract with overflow");
        result
    }

    /// Saturating addition with signed integers. Computes `self + rhs`,
    /// saturating at the numeric bounds instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_add_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        specialize!(<T as UnsignedVectorBackend<N, A>>::saturating_add_signed(
            self, rhs
        ))
    }

    /// Saturating subtraction with signed integers. Computes `self - rhs`,
    /// saturating at the numeric bounds instead of overflowing.
    #[inline]
    #[must_use]
    pub fn saturating_sub_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        specialize!(<T as UnsignedVectorBackend<N, A>>::saturating_sub_signed(
            self, rhs
        ))
    }

    /// Wrapping (modular) addition with signed integers. Computes
    /// `self + rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_add_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        self.wrapping_add(rhs.cast_unsigned())
    }

    /// Wrapping (modular) subtraction with signed integers. Computes
    /// `self - rhs`, wrapping around at the boundary of the type.
    #[inline]
    #[must_use]
    pub fn wrapping_sub_signed(self, rhs: Vector<N, T::Signed, A>) -> Self {
        self.wrapping_sub(rhs.cast_unsigned())
    }

    /// Calculates `self + rhs` with a signed `rhs`.
    ///
    /// Returns a tuple of the addition along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_add_signed(self, rhs: Vector<N, T::Signed, A>) -> (Self, Mask<N, T, A>) {
        specialize!(<T as UnsignedVectorBackend<N, A>>::overflowing_add_signed(
            self, rhs
        ))
    }

    /// Calculates `self - rhs` with a signed `rhs`.
    ///
    /// Returns a tuple of the subtraction along with a vector mask indicating
    /// whether an arithmetic overflow occured in each component index. If an
    /// overflow occurred then the wrapped value is returned.
    #[inline]
    #[must_use]
    pub fn overflowing_sub_signed(self, rhs: Vector<N, T::Signed, A>) -> (Self, Mask<N, T, A>) {
        specialize!(<T as UnsignedVectorBackend<N, A>>::overflowing_sub_signed(
            self, rhs
        ))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    use crate::test_utils::assert_panic_test_eq;
    use crate::{
        Mask, Vec3A, Vector,
        test_utils::{for_types, random_iter},
    };

    #[test]
    fn test_cast_signed() {
        for_types!(|T: PrimitiveUnsigned| {
            let vector = Vec3A::<T>::new(1, T::MAX / 2, T::MAX);
            assert_eq!(vector.cast_signed(), vector.map(T::cast_signed));
        });
    }

    #[test]
    fn test_checked_add_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.checked_add_signed(b),
                    Vector::option_from_fn(|i| a[i].checked_add_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_checked_sub_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.checked_sub_signed(b),
                    Vector::option_from_fn(|i| a[i].checked_sub_signed(b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_add_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_panic_test_eq!(
                    a.strict_add_signed(b),
                    Vector::from_fn(|i| a[i].strict_add_signed(b[i]))
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_strict_sub_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_panic_test_eq!(
                    a.strict_sub_signed(b),
                    Vector::from_fn(|i| a[i].strict_sub_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_add_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.saturating_add_signed(b),
                    Vector::from_fn(|i| a[i].saturating_add_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.saturating_sub_signed(b),
                    Vector::from_fn(|i| a[i].saturating_sub_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_add_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.wrapping_add_signed(b),
                    Vector::from_fn(|i| a[i].wrapping_add_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_wrapping_sub_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.wrapping_sub_signed(b),
                    Vector::from_fn(|i| a[i].wrapping_sub_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_overflowing_add_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.overflowing_add_signed(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_add_signed(b[i]).0),
                        Mask::from_fn(|i| a[i].overflowing_add_signed(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub_signed() {
        for_types!(|N, T: PrimitiveUnsigned, A| {
            for (a, b) in random_iter::<(Vector<N, T, A>, Vector<N, TSigned, A>)>() {
                assert_eq!(
                    a.overflowing_sub_signed(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_sub_signed(b[i]).0),
                        Mask::from_fn(|i| a[i].overflowing_sub_signed(b[i]).1)
                    )
                );
            }
        });
    }
}
