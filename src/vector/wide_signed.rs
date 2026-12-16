use wide::{
    i8x16, i8x32, i8x64, i16x8, i16x16, i16x32, i32x4, i32x8, i32x16, i64x2, i64x4, i64x8, u8x16,
    u8x32, u8x64, u16x8, u16x16, u16x32, u32x4, u32x8, u32x16, u64x2, u64x4, u64x8,
};

use crate::{
    Alignment, Dim, TwoThreeOrFour, Vector,
    utils::{specialize, transmute_generic},
};

macro_rules! items {
    ($Wide:ident, $UnsignedWide:ty) => {
        /// Wrapping (modular) addition with unsigned integers. Computes
        /// `self + rhs`, wrapping around at the boundary of the type.
        #[inline]
        #[must_use]
        pub fn add_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> Self {
            self + rhs.cast_signed()
        }

        /// Wrapping (modular) subtraction with unsigned integers. Computes
        /// `self - rhs`, wrapping around at the boundary of the type.
        #[inline]
        #[must_use]
        pub fn sub_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> Self {
            self - rhs.cast_signed()
        }

        /// Returns the absolute values of the elements of `self`.
        ///
        /// Equivalent to `(self.x.abs(), self.y.abs(), ...)`.
        #[inline]
        #[must_use]
        pub fn abs(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::abs_backend(self))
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
        #[inline]
        #[must_use]
        pub fn signum(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::signum_backend(self))
        }

        /// Returns a vector mask where each element is `true` if the
        /// corresponding element of `self` is positive, and `false` if it is
        /// zero or negative.
        ///
        /// Equivalent to `(self.x.is_positive(), self.y.is_positive(), ...)`.
        #[inline]
        #[must_use]
        pub fn positive_mask(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::positive_mask_backend(self))
        }

        /// Returns a vector mask where each element is `true` if the
        /// corresponding element of `self` is negative, and `false` if it is
        /// zero or positive.
        ///
        /// Equivalent to `(self.x.is_negative(), self.y.is_negative(), ...)`.
        #[inline]
        #[must_use]
        pub fn negative_mask(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::negative_mask_backend(self))
        }

        /// Returns the bit patterns of `self` reinterpreted as unsigned
        /// integers of the same size.
        ///
        /// This produces the same result as [`as`] conversions, but ensures
        /// that the bit-width remains the same.
        ///
        /// [`as`]: https://rust-for-c-programmers.com/ch16/16_2_primitive_casting_with_as.html
        #[inline]
        #[must_use]
        pub const fn cast_unsigned(self) -> Vector<N, $UnsignedWide, A> {
            // SAFETY: Both types accept all bit-patterns.
            unsafe { transmute_generic::<Vector<N, $Wide, A>, Vector<N, $UnsignedWide, A>>(self) }
        }

        /// Computes the absolute values of `self`, returning unsigned integers
        /// (making overflow impossible).
        #[inline]
        #[must_use]
        pub fn unsigned_abs(self) -> Vector<N, $UnsignedWide, A> {
            self.abs().cast_unsigned()
        }

        /// Saturating negation. Computes `-self`, saturating `-MIN` (`MAX + 1`) to
        /// `MAX` instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_neg(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_neg_backend(self))
        }

        /// Saturating addition with unsigned integers. Computes `self + rhs`,
        /// saturating at the numeric bounds instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_add_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_add_unsigned_backend(
                self, rhs
            ))
        }

        /// Saturating subtraction with unsigned integers. Computes `self - rhs`,
        /// saturating at the numeric bounds instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_sub_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_sub_unsigned_backend(
                self, rhs
            ))
        }

        /// Saturating absolute value. Computes `self.abs()`, returning `MAX` if
        /// `self == MIN` instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_abs(self) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_abs_backend(self))
        }

        /// Calculates `self + rhs` with an unsigned `rhs`.
        ///
        /// Returns a tuple of the addition along with a vector mask indicating
        /// whether an arithmetic overflow occured in each component index. If an
        /// overflow occurred then the wrapped value is returned.
        #[inline]
        #[must_use]
        pub fn overflowing_add_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_add_unsigned_backend(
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
        pub fn overflowing_sub_unsigned(self, rhs: Vector<N, $UnsignedWide, A>) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_sub_unsigned_backend(
                self, rhs
            ))
        }

        /// Computes the absolute value of `self`.
        ///
        /// Returns a tuple of `self.wrapping_abs()` along with a vector mask
        /// indicating whether an overflow occured.
        #[inline]
        #[must_use]
        pub fn overflowing_abs(self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_abs_backend(self))
        }
    };
}

// Since all wide-signed-integer functions have names that conflict with normal
// signed-integer functions, We cannot implement this API using generics.
// Duplicating the API for each supported wide-signed-integer type works, but
// then documentation shows the duplicated API, making it hard to read.
//
// When generating documentation, Rust does not care that these items are
// conflicting. This allows us to cheat by showing these items in a generic
// context in documentation, but making them separate in all other cases.

#[cfg(doc)]
#[doc(hidden)]
pub trait WideSigned: crate::Element {
    type Unsigned: crate::Element;
}

/// Functionality for [SoA] (Structure of Arrays) signed-integer vectors.
///
/// This is gated behind the `wide` feature flag.
///
/// This functionality is shown with generics to make it easier to read. This
/// works with all signed-integer types from the [`wide`] crate.
///
/// [SoA]: crate#soa
/// [`wide`]: https://crates.io/crates/wide
#[cfg(doc)]
impl<const N: usize, Wide, A: Alignment> Vector<N, Wide, A>
where
    Dim<N>: TwoThreeOrFour,
    Wide: WideSigned,
{
    items!(Wide, <Wide as WideSigned>::Unsigned);
}

macro_rules! impl_items {
    ($Wide:ident, $UnsignedWide:ident) => {
        #[cfg(not(doc))]
        impl<const N: usize, A: Alignment> Vector<N, $Wide, A>
        where
            Dim<N>: TwoThreeOrFour,
        {
            items!($Wide, $UnsignedWide);
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<2, $Wide, A> {
            #[inline(always)]
            fn positive_mask_backend(self) -> Self {
                Self::new(self.x.is_positive(), self.y.is_positive())
            }

            #[inline(always)]
            fn negative_mask_backend(self) -> Self {
                Self::new(self.x.is_negative(), self.y.is_negative())
            }

            #[inline(always)]
            fn abs_backend(self) -> Self {
                Self::new(self.x.abs(), self.y.abs())
            }

            #[inline(always)]
            fn signum_backend(self) -> Self {
                Self::new(self.x.signum(), self.y.signum())
            }

            #[inline(always)]
            fn saturating_neg_backend(self) -> Self {
                Self::new(self.x.saturating_neg(), self.y.saturating_neg())
            }

            #[inline(always)]
            fn saturating_add_unsigned_backend(self, rhs: Vector<2, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_unsigned(rhs.x),
                    self.y.saturating_add_unsigned(rhs.y),
                )
            }

            #[inline(always)]
            fn saturating_sub_unsigned_backend(self, rhs: Vector<2, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_unsigned(rhs.x),
                    self.y.saturating_sub_unsigned(rhs.y),
                )
            }

            #[inline(always)]
            fn saturating_abs_backend(self) -> Self {
                Self::new(self.x.saturating_abs(), self.y.saturating_abs())
            }

            #[inline(always)]
            fn overflowing_add_unsigned_backend(
                self,
                rhs: Vector<2, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_unsigned(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_sub_unsigned_backend(
                self,
                rhs: Vector<2, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_unsigned(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_abs_backend(self) -> (Self, Self) {
                let min = $Wide::MIN;
                (
                    self.abs(),
                    Self::new(self.x.simd_eq(min), self.y.simd_eq(min)),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<3, $Wide, A> {
            #[inline(always)]
            fn positive_mask_backend(self) -> Self {
                Self::new(
                    self.x.is_positive(),
                    self.y.is_positive(),
                    self.z.is_positive(),
                )
            }

            #[inline(always)]
            fn negative_mask_backend(self) -> Self {
                Self::new(
                    self.x.is_negative(),
                    self.y.is_negative(),
                    self.z.is_negative(),
                )
            }

            #[inline(always)]
            fn abs_backend(self) -> Self {
                Self::new(self.x.abs(), self.y.abs(), self.z.abs())
            }

            #[inline(always)]
            fn signum_backend(self) -> Self {
                Self::new(self.x.signum(), self.y.signum(), self.z.signum())
            }

            #[inline(always)]
            fn saturating_neg_backend(self) -> Self {
                Self::new(
                    self.x.saturating_neg(),
                    self.y.saturating_neg(),
                    self.z.saturating_neg(),
                )
            }

            #[inline(always)]
            fn saturating_add_unsigned_backend(self, rhs: Vector<3, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_unsigned(rhs.x),
                    self.y.saturating_add_unsigned(rhs.y),
                    self.z.saturating_add_unsigned(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_sub_unsigned_backend(self, rhs: Vector<3, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_unsigned(rhs.x),
                    self.y.saturating_sub_unsigned(rhs.y),
                    self.z.saturating_sub_unsigned(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_abs_backend(self) -> Self {
                Self::new(
                    self.x.saturating_abs(),
                    self.y.saturating_abs(),
                    self.z.saturating_abs(),
                )
            }

            #[inline(always)]
            fn overflowing_add_unsigned_backend(
                self,
                rhs: Vector<3, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_unsigned(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add_unsigned(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_sub_unsigned_backend(
                self,
                rhs: Vector<3, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_unsigned(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub_unsigned(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_abs_backend(self) -> (Self, Self) {
                let min = $Wide::MIN;
                (
                    self.abs(),
                    Self::new(
                        self.x.simd_eq(min),
                        self.y.simd_eq(min),
                        self.z.simd_eq(min),
                    ),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<4, $Wide, A> {
            #[inline(always)]
            fn positive_mask_backend(self) -> Self {
                Self::new(
                    self.x.is_positive(),
                    self.y.is_positive(),
                    self.z.is_positive(),
                    self.w.is_positive(),
                )
            }

            #[inline(always)]
            fn negative_mask_backend(self) -> Self {
                Self::new(
                    self.x.is_negative(),
                    self.y.is_negative(),
                    self.z.is_negative(),
                    self.w.is_negative(),
                )
            }

            #[inline(always)]
            fn abs_backend(self) -> Self {
                Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs())
            }

            #[inline(always)]
            fn signum_backend(self) -> Self {
                Self::new(
                    self.x.signum(),
                    self.y.signum(),
                    self.z.signum(),
                    self.w.signum(),
                )
            }

            #[inline(always)]
            fn saturating_neg_backend(self) -> Self {
                Self::new(
                    self.x.saturating_neg(),
                    self.y.saturating_neg(),
                    self.z.saturating_neg(),
                    self.w.saturating_neg(),
                )
            }

            #[inline(always)]
            fn saturating_add_unsigned_backend(self, rhs: Vector<4, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_unsigned(rhs.x),
                    self.y.saturating_add_unsigned(rhs.y),
                    self.z.saturating_add_unsigned(rhs.z),
                    self.w.saturating_add_unsigned(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_sub_unsigned_backend(self, rhs: Vector<4, $UnsignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_unsigned(rhs.x),
                    self.y.saturating_sub_unsigned(rhs.y),
                    self.z.saturating_sub_unsigned(rhs.z),
                    self.w.saturating_sub_unsigned(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_abs_backend(self) -> Self {
                Self::new(
                    self.x.saturating_abs(),
                    self.y.saturating_abs(),
                    self.z.saturating_abs(),
                    self.w.saturating_abs(),
                )
            }

            #[inline(always)]
            fn overflowing_add_unsigned_backend(
                self,
                rhs: Vector<4, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_unsigned(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add_unsigned(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_add_unsigned(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_sub_unsigned_backend(
                self,
                rhs: Vector<4, $UnsignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_unsigned(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_unsigned(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub_unsigned(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_sub_unsigned(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_abs_backend(self) -> (Self, Self) {
                let min = $Wide::MIN;
                (
                    self.abs(),
                    Self::new(
                        self.x.simd_eq(min),
                        self.y.simd_eq(min),
                        self.z.simd_eq(min),
                        self.w.simd_eq(min),
                    ),
                )
            }
        }
    };
}
impl_items!(i8x16, u8x16);
impl_items!(i8x32, u8x32);
impl_items!(i8x64, u8x64);
impl_items!(i16x8, u16x8);
impl_items!(i16x16, u16x16);
impl_items!(i16x32, u16x32);
impl_items!(i32x4, u32x4);
impl_items!(i32x8, u32x8);
impl_items!(i32x16, u32x16);
impl_items!(i64x2, u64x2);
impl_items!(i64x4, u64x4);
impl_items!(i64x8, u64x8);

#[cfg(test)]
mod tests {
    use wide::{i32x4, u32x4};

    use crate::{
        Unaligned, Vector,
        test_utils::{for_types, random_iter},
    };

    #[test]
    fn test_add_unsigned() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.add_unsigned(b),
                    Vector::from_fn(|i| a[i].add_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_sub_unsigned() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.sub_unsigned(b),
                    Vector::from_fn(|i| a[i].sub_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_positive_mask() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(vector.positive_mask(), vector.map(i32x4::is_positive));
            }
        });
    }

    #[test]
    fn test_negative_mask() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(vector.negative_mask(), vector.map(i32x4::is_negative));
            }
        });
    }

    #[test]
    fn test_cast_unsigned() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.cast_unsigned(),
                    Vector::from_lane_fn(|lane| vector.lane(lane).cast_unsigned())
                );
            }
        });
    }

    #[test]
    fn test_abs() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.abs(),
                    Vector::from_lane_fn(|lane| vector.lane(lane).abs())
                );
            }
        });
    }

    #[test]
    fn test_signum() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.signum(),
                    Vector::from_lane_fn(|lane| vector.lane(lane).signum())
                );
            }
        });
    }

    #[test]
    fn test_unsigned_abs() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(vector.unsigned_abs(), vector.map(i32x4::unsigned_abs));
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
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.saturating_add_unsigned(b),
                    Vector::from_fn(|i| a[i].saturating_add_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub_unsigned() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.saturating_sub_unsigned(b),
                    Vector::from_fn(|i| a[i].saturating_sub_unsigned(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_abs() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(vector.saturating_abs(), vector.map(i32x4::saturating_abs));
            }
        });
    }

    #[test]
    fn test_overflowing_add_unsigned() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_add_unsigned(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_add_unsigned(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_add_unsigned(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub_unsigned() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_sub_unsigned(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_sub_unsigned(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_sub_unsigned(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_abs() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(
                    vector.overflowing_abs(),
                    (
                        vector.map(|x| x.overflowing_abs().0),
                        vector.map(|x| x.overflowing_abs().1),
                    )
                );
            }
        });
    }
}
