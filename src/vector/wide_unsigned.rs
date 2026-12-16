use wide::{
    i8x16, i8x32, i8x64, i16x8, i16x16, i16x32, i32x4, i32x8, i32x16, i64x2, i64x4, i64x8, u8x16,
    u8x32, u8x64, u16x8, u16x16, u16x32, u32x4, u32x8, u32x16, u64x2, u64x4, u64x8,
};

use crate::{
    Alignment, Dim, TwoThreeOrFour, Vector,
    utils::{specialize, transmute_generic},
};

macro_rules! items {
    ($Wide:ident, $SignedWide:ty) => {
        /// Wrapping (modular) addition with signed integers. Computes
        /// `self + rhs`, wrapping around at the boundary of the type.
        #[inline]
        #[must_use]
        pub fn add_signed(self, rhs: Vector<N, $SignedWide, A>) -> Self {
            self + rhs.cast_unsigned()
        }

        /// Wrapping (modular) subtraction with signed integers. Computes
        /// `self - rhs`, wrapping around at the boundary of the type.
        #[inline]
        #[must_use]
        pub fn sub_signed(self, rhs: Vector<N, $SignedWide, A>) -> Self {
            self - rhs.cast_unsigned()
        }

        /// Returns the bit patterns of `self` reinterpreted as signed integers
        /// of the same size.
        ///
        /// This produces the same result as [`as`] conversions, but ensures
        /// that the bit-width remains the same.
        ///
        /// [`as`]: https://rust-for-c-programmers.com/ch16/16_2_primitive_casting_with_as.html
        #[inline]
        #[must_use]
        pub const fn cast_signed(self) -> Vector<N, $SignedWide, A> {
            // SAFETY: Both types accept all bit-patterns.
            unsafe { transmute_generic::<Vector<N, $Wide, A>, Vector<N, $SignedWide, A>>(self) }
        }

        /// Saturating addition with signed integers. Computes `self + rhs`,
        /// saturating at the numeric bounds instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_add_signed(self, rhs: Vector<N, $SignedWide, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_add_signed_backend(
                self, rhs
            ))
        }

        /// Saturating subtraction with signed integers. Computes `self - rhs`,
        /// saturating at the numeric bounds instead of overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_sub_signed(self, rhs: Vector<N, $SignedWide, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_sub_signed_backend(
                self, rhs
            ))
        }

        /// Calculates `self + rhs` with a signed `rhs`.
        ///
        /// Returns a tuple of the addition along with a vector mask indicating
        /// whether an arithmetic overflow occured in each component index. If an
        /// overflow occurred then the wrapped value is returned.
        #[inline]
        #[must_use]
        pub fn overflowing_add_signed(self, rhs: Vector<N, $SignedWide, A>) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_add_signed_backend(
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
        pub fn overflowing_sub_signed(self, rhs: Vector<N, $SignedWide, A>) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_sub_signed_backend(
                self, rhs
            ))
        }
    };
}

// Since all wide-unsigned-integer functions have names that conflict with
// normal unsigned-integer functions, We cannot implement this API using
// generics. Duplicating the API for each supported wide-unsigned-integer type
// works, but then documentation shows the duplicated API, making it hard to
// read.
//
// When generating documentation, Rust does not care that these items are
// conflicting. This allows us to cheat by showing these items in a generic
// context in documentation, but making them separate in all other cases.

#[cfg(doc)]
#[doc(hidden)]
pub trait WideUnsigned: crate::Element {
    type Signed: crate::Element;
}

/// Functionality for [SoA] (Structure of Arrays) unsigned-integer vectors.
///
/// This is gated behind the `wide` feature flag.
///
/// This functionality is shown with generics to make it easier to read. This
/// works with all unsigned-integer types from the [`wide`] crate.
///
/// [SoA]: crate#soa
/// [`wide`]: https://crates.io/crates/wide
#[cfg(doc)]
impl<const N: usize, Wide, A: Alignment> Vector<N, Wide, A>
where
    Dim<N>: TwoThreeOrFour,
    Wide: WideUnsigned,
{
    items!(Wide, <Wide as WideUnsigned>::Signed);
}

macro_rules! impl_items {
    ($Wide:ident, $SignedWide:ident) => {
        #[cfg(not(doc))]
        impl<const N: usize, A: Alignment> Vector<N, $Wide, A>
        where
            Dim<N>: TwoThreeOrFour,
        {
            items!($Wide, $SignedWide);
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<2, $Wide, A> {
            #[inline(always)]
            fn saturating_add_signed_backend(self, rhs: Vector<2, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_signed(rhs.x),
                    self.y.saturating_add_signed(rhs.y),
                )
            }

            #[inline(always)]
            fn saturating_sub_signed_backend(self, rhs: Vector<2, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_signed(rhs.x),
                    self.y.saturating_sub_signed(rhs.y),
                )
            }

            #[inline(always)]
            fn overflowing_add_signed_backend(
                self,
                rhs: Vector<2, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_signed(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_sub_signed_backend(
                self,
                rhs: Vector<2, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_signed(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<3, $Wide, A> {
            #[inline(always)]
            fn saturating_add_signed_backend(self, rhs: Vector<3, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_signed(rhs.x),
                    self.y.saturating_add_signed(rhs.y),
                    self.z.saturating_add_signed(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_sub_signed_backend(self, rhs: Vector<3, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_signed(rhs.x),
                    self.y.saturating_sub_signed(rhs.y),
                    self.z.saturating_sub_signed(rhs.z),
                )
            }

            #[inline(always)]
            fn overflowing_add_signed_backend(
                self,
                rhs: Vector<3, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_signed(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add_signed(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_sub_signed_backend(
                self,
                rhs: Vector<3, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_signed(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub_signed(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<4, $Wide, A> {
            #[inline(always)]
            fn saturating_add_signed_backend(self, rhs: Vector<4, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_add_signed(rhs.x),
                    self.y.saturating_add_signed(rhs.y),
                    self.z.saturating_add_signed(rhs.z),
                    self.w.saturating_add_signed(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_sub_signed_backend(self, rhs: Vector<4, $SignedWide, A>) -> Self {
                Self::new(
                    self.x.saturating_sub_signed(rhs.x),
                    self.y.saturating_sub_signed(rhs.y),
                    self.z.saturating_sub_signed(rhs.z),
                    self.w.saturating_sub_signed(rhs.w),
                )
            }

            #[inline(always)]
            fn overflowing_add_signed_backend(
                self,
                rhs: Vector<4, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add_signed(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add_signed(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_add_signed(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_sub_signed_backend(
                self,
                rhs: Vector<4, $SignedWide, A>,
            ) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub_signed(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub_signed(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub_signed(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_sub_signed(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }
        }
    };
}
impl_items!(u8x16, i8x16);
impl_items!(u8x32, i8x32);
impl_items!(u8x64, i8x64);
impl_items!(u16x8, i16x8);
impl_items!(u16x16, i16x16);
impl_items!(u16x32, i16x32);
impl_items!(u32x4, i32x4);
impl_items!(u32x8, i32x8);
impl_items!(u32x16, i32x16);
impl_items!(u64x2, i64x2);
impl_items!(u64x4, i64x4);
impl_items!(u64x8, i64x8);

#[cfg(test)]
mod tests {
    use wide::{i32x4, u32x4};

    use crate::{
        Unaligned, Vector,
        test_utils::{for_types, random_iter},
    };

    #[test]
    fn test_add_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(a.add_signed(b), Vector::from_fn(|i| a[i].add_signed(b[i])));
            }
        });
    }

    #[test]
    fn test_sub_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(a.sub_signed(b), Vector::from_fn(|i| a[i].sub_signed(b[i])));
            }
        });
    }

    #[test]
    fn test_cast_signed() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, u32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.cast_signed(),
                    Vector::from_lane_fn(|lane| vector.lane(lane).cast_signed())
                );
            }
        });
    }

    #[test]
    fn test_saturating_add_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.saturating_add_signed(b),
                    Vector::from_fn(|i| a[i].saturating_add_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.saturating_sub_signed(b),
                    Vector::from_fn(|i| a[i].saturating_sub_signed(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_overflowing_add_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_add_signed(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_add_signed(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_add_signed(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub_signed() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, u32x4, Unaligned>, Vector<N, i32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_sub_signed(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_sub_signed(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_sub_signed(b[i]).1)
                    )
                );
            }
        });
    }
}
