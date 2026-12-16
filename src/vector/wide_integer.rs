use wide::{
    i8x16, i8x32, i8x64, i16x8, i16x16, i16x32, i32x4, i32x8, i32x16, i64x2, i64x4, i64x8, u8x16,
    u8x32, u8x64, u16x8, u16x16, u16x32, u32x4, u32x8, u32x16, u64x2, u64x4, u64x8,
};

use crate::{Alignment, Dim, TwoThreeOrFour, Vector, utils::specialize};

macro_rules! items {
    ($Wide:ident, $WideUnsigned:ty, $IS_SIGNED:expr) => {
        /// A vector with all elements set to [`MIN`].
        ///
        /// [`MIN`]: i32::MIN
        pub const MIN: Self = Self::splat($Wide::MIN);

        /// A vector with all elements set to [`MAX`].
        ///
        /// [`MAX`]: i32::MAX
        pub const MAX: Self = Self::splat($Wide::MAX);

        /// Returns the maximum elements between `self` and `other`.
        ///
        /// Equivalent to `(self.x.max(other.x), self.y.max(other.y), ...)`.
        #[inline]
        #[must_use]
        pub fn max(self, other: Self) -> Self {
            specialize!(Vector::<N, $Wide, A>::max_backend(self, other))
        }

        /// Returns the minimum elements between `self` and `other`.
        ///
        /// Equivalent to `(self.x.min(other.x), self.y.min(other.y), ...)`.
        #[inline]
        #[must_use]
        pub fn min(self, other: Self) -> Self {
            specialize!(Vector::<N, $Wide, A>::min_backend(self, other))
        }

        /// Clamps the elements of `self` between the elements of `min` and
        /// `max`.
        ///
        /// Equivalent to
        /// `(self.x.clamp(min.x, max.x), self.y.clamp(min.y, max.y), ...)`.
        ///
        /// This assumes `min <= max`.
        #[inline]
        #[must_use]
        pub fn clamp(self, min: Self, max: Self) -> Self {
            self.max(min).min(max)
        }

        /// Returns the maximum element of a vector.
        ///
        /// Equivalent to `self.x.max(self.y).max(self.z)...`.
        #[inline]
        #[must_use]
        pub fn max_element(self) -> $Wide {
            specialize!(Vector::<N, $Wide, A>::max_element_backend(self))
        }

        /// Returns the minimum element of a vector.
        ///
        /// Equivalent to `self.x.min(self.y).min(self.z)...`.
        #[inline]
        #[must_use]
        pub fn min_element(self) -> $Wide {
            specialize!(Vector::<N, $Wide, A>::min_element_backend(self))
        }

        /// Unbounded shift left. Computes `self << rhs`, without bounding the value
        /// of `rhs`.
        ///
        /// If `rhs` is larger or equal to the number of bits in each element, the
        /// entire value is shifted out, and `0` is returned.
        #[inline]
        #[must_use]
        pub fn unbounded_shl(self, rhs: Vector<N, $WideUnsigned, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::unbounded_shl_backend(self, rhs))
        }

        // Note about uniform shifts. These are not added yet because it is not
        // obvious what type for `rhs` they should take:
        //
        // - `Simd<T::Unsigned, LANES>` would defeat the purpose of the
        //   function, which is to take advantage of shifting by a uniform value
        //   instead of by a SIMD vector.
        //
        // - `u32` would be unnecessarily restrictive, because shifting each
        //   element (each SIMD vector) by a different uniform value is an
        //   operation that would also take advantage of the optimization.
        //
        // - `Vector<N, u32, Unaligned>` would block the optimization for
        //   theoretical `Aligned` SoA vectors that are internally represented
        //   by wider vectors than `LANES` (e.g., `Vec2A<f32x2>` can be
        //   represented as `f32x4`).

        /// Unbounded shift right. Computes `self >> rhs`, without bounding the value
        /// of `rhs`.
        ///
        /// If `rhs` is larger or equal to the number of bits in each element, the
        /// entire value is shifted out. For unsigned integers, this yields `0`. For
        /// signed integers, this yields `0` for positive numbers and `-1` for
        /// negative numbers.
        #[inline]
        #[must_use]
        pub fn unbounded_shr(self, rhs: Vector<N, $WideUnsigned, A>) -> Self {
            specialize!(Vector::<N, $Wide, A>::unbounded_shr_backend(self, rhs))
        }

        /// Computes `self + rhs`, saturating at the numeric bounds instead of
        /// overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_add(self, rhs: Self) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_add_backend(self, rhs))
        }

        /// Computes `self - rhs`, saturating at the numeric bounds instead of
        /// overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_sub(self, rhs: Self) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_sub_backend(self, rhs))
        }

        /// Computes `self * rhs`, saturating at the numeric bounds instead of
        /// overflowing.
        #[inline]
        #[must_use]
        pub fn saturating_mul(self, rhs: Self) -> Self {
            specialize!(Vector::<N, $Wide, A>::saturating_mul_backend(self, rhs))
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
            specialize!(Vector::<N, $Wide, A>::saturating_div_backend(self, rhs))
        }

        /// Returns wrapping (modular) negation, and a vector mask indicating
        /// whether overflow occured in each component index.
        ///
        /// For signed integers, overflow occurs for `self == MIN`. For unsigned
        /// integers, overflow occurs for `self != 0`.
        #[inline]
        #[must_use]
        pub fn overflowing_neg(self) -> (Self, Self) {
            (
                -self,
                if $IS_SIGNED {
                    self.simd_eq_mask(const { Self::splat($Wide::MIN) })
                } else {
                    self.simd_ne_mask(Self::ZERO)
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
        pub fn overflowing_add(self, rhs: Self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_add_backend(self, rhs))
        }

        /// Calculates `self - rhs`.
        ///
        /// Returns a tuple of the subtraction along with a vector mask indicating
        /// whether an arithmetic overflow occured in each component index. If an
        /// overflow occurred then the wrapped value is returned.
        #[inline]
        #[must_use]
        pub fn overflowing_sub(self, rhs: Self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_sub_backend(self, rhs))
        }

        /// Calculates `self * rhs`.
        ///
        /// Returns a tuple of the multiplication along with a vector mask
        /// indicating whether an arithmetic overflow occured in each component
        /// index. If an overflow occurred then the wrapped value is returned.
        #[inline]
        #[must_use]
        pub fn overflowing_mul(self, rhs: Self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_mul_backend(self, rhs))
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
        pub fn overflowing_div(self, rhs: Self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_div_backend(self, rhs))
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
        pub fn overflowing_rem(self, rhs: Self) -> (Self, Self) {
            specialize!(Vector::<N, $Wide, A>::overflowing_rem_backend(self, rhs))
        }

        /// Returns [`wrapping_shl`](i32::wrapping_shl) and a vector mask
        /// indicating whether overflow occured in each component index.
        #[inline]
        #[must_use]
        pub fn overflowing_shl(
            self,
            rhs: Vector<N, $WideUnsigned, A>,
        ) -> (Self, Vector<N, $WideUnsigned, A>) {
            specialize!(Vector::<N, $Wide, A>::overflowing_shl_backend(self, rhs))
        }

        /// Returns [`wrapping_shr`](Self::wrapping_shr) and a vector mask
        /// indicating whether overflow occured in each component index.
        #[inline]
        #[must_use]
        pub fn overflowing_shr(
            self,
            rhs: Vector<N, $WideUnsigned, A>,
        ) -> (Self, Vector<N, $WideUnsigned, A>) {
            specialize!(Vector::<N, $Wide, A>::overflowing_shr_backend(self, rhs))
        }
    };
}

// Since all wide-integer functions have names that conflict with normal integer
// functions, We cannot implement this API using generics. Duplicating the API
// for each supported wide-integer type works, but then documentation shows the
// duplicated API, making it hard to read.
//
// When generating documentation, Rust does not care that these items are
// conflicting. This allows us to cheat by showing these items in a generic
// context in documentation, but making them separate in all other cases.

#[cfg(doc)]
#[doc(hidden)]
pub trait WideInteger: crate::Element {
    type Unsigned: crate::Element;
}

/// Functionality for [SoA] (Structure of Arrays) integer vectors.
///
/// This is gated behind the `wide` feature flag.
///
/// This functionality is shown with generics to make it easier to read. This
/// works with all integer types from the [`wide`] crate.
///
/// [SoA]: crate#soa
/// [`wide`]: https://crates.io/crates/wide
#[cfg(doc)]
impl<const N: usize, Wide, A: Alignment> Vector<N, Wide, A>
where
    Dim<N>: TwoThreeOrFour,
    Wide: WideInteger,
{
    items!(
        Wide,
        Wide::Unsigned,
        // `IS_SIGNED` does not influence documentation so its value does not
        // matter
        false
    );
}

macro_rules! impl_items {
    ($Wide:ident, $WideUnsigned:ident, $IS_SIGNED:expr) => {
        #[cfg(not(doc))]
        impl<const N: usize, A: Alignment> Vector<N, $Wide, A>
        where
            Dim<N>: TwoThreeOrFour,
        {
            items!($Wide, $WideUnsigned, $IS_SIGNED);
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<2, $Wide, A> {
            #[inline(always)]
            fn unbounded_shl_backend(self, rhs: Vector<2, $WideUnsigned, A>) -> Self {
                Self::new(self.x.unbounded_shl(rhs.x), self.y.unbounded_shl(rhs.y))
            }

            #[inline(always)]
            fn unbounded_shr_backend(self, rhs: Vector<2, $WideUnsigned, A>) -> Self {
                Self::new(self.x.unbounded_shr(rhs.x), self.y.unbounded_shr(rhs.y))
            }

            #[inline(always)]
            fn saturating_add_backend(self, rhs: Self) -> Self {
                Self::new(self.x.saturating_add(rhs.x), self.y.saturating_add(rhs.y))
            }

            #[inline(always)]
            fn saturating_sub_backend(self, rhs: Self) -> Self {
                Self::new(self.x.saturating_sub(rhs.x), self.y.saturating_sub(rhs.y))
            }

            #[inline(always)]
            fn saturating_mul_backend(self, rhs: Self) -> Self {
                Self::new(self.x.saturating_mul(rhs.x), self.y.saturating_mul(rhs.y))
            }

            #[inline(always)]
            fn saturating_div_backend(self, rhs: Self) -> Self {
                Self::new(self.x.saturating_div(rhs.x), self.y.saturating_div(rhs.y))
            }

            #[inline(always)]
            fn max_backend(self, other: Self) -> Self {
                Self::new(self.x.max(other.x), self.y.max(other.y))
            }

            #[inline(always)]
            fn min_backend(self, other: Self) -> Self {
                Self::new(self.x.min(other.x), self.y.min(other.y))
            }

            #[inline(always)]
            fn max_element_backend(self) -> $Wide {
                self.x.max(self.y)
            }

            #[inline(always)]
            fn min_element_backend(self) -> $Wide {
                self.x.min(self.y)
            }

            #[inline(always)]
            fn overflowing_add_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_sub_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_mul_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_mul(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_mul(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_div_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_div(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_div(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_rem_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_rem(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_rem(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Self::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_shl_backend(
                self,
                rhs: Vector<2, $WideUnsigned, A>,
            ) -> (Self, Vector<2, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shl(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shl(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Vector::<2, _, _>::new(overflow_x, overflow_y),
                )
            }

            #[inline(always)]
            fn overflowing_shr_backend(
                self,
                rhs: Vector<2, $WideUnsigned, A>,
            ) -> (Self, Vector<2, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shr(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shr(rhs.y);
                (
                    Self::new(result_x, result_y),
                    Vector::<2, _, _>::new(overflow_x, overflow_y),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<3, $Wide, A> {
            #[inline(always)]
            fn unbounded_shl_backend(self, rhs: Vector<3, $WideUnsigned, A>) -> Self {
                Self::new(
                    self.x.unbounded_shl(rhs.x),
                    self.y.unbounded_shl(rhs.y),
                    self.z.unbounded_shl(rhs.z),
                )
            }

            #[inline(always)]
            fn unbounded_shr_backend(self, rhs: Vector<3, $WideUnsigned, A>) -> Self {
                Self::new(
                    self.x.unbounded_shr(rhs.x),
                    self.y.unbounded_shr(rhs.y),
                    self.z.unbounded_shr(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_add_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_add(rhs.x),
                    self.y.saturating_add(rhs.y),
                    self.z.saturating_add(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_sub_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_sub(rhs.x),
                    self.y.saturating_sub(rhs.y),
                    self.z.saturating_sub(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_mul_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_mul(rhs.x),
                    self.y.saturating_mul(rhs.y),
                    self.z.saturating_mul(rhs.z),
                )
            }

            #[inline(always)]
            fn saturating_div_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_div(rhs.x),
                    self.y.saturating_div(rhs.y),
                    self.z.saturating_div(rhs.z),
                )
            }

            #[inline(always)]
            fn max_backend(self, other: Self) -> Self {
                Self::new(
                    self.x.max(other.x),
                    self.y.max(other.y),
                    self.z.max(other.z),
                )
            }

            #[inline(always)]
            fn min_backend(self, other: Self) -> Self {
                Self::new(
                    self.x.min(other.x),
                    self.y.min(other.y),
                    self.z.min(other.z),
                )
            }

            #[inline(always)]
            fn max_element_backend(self) -> $Wide {
                self.x.max(self.y).max(self.z)
            }

            #[inline(always)]
            fn min_element_backend(self) -> $Wide {
                self.x.min(self.y).min(self.z)
            }

            #[inline(always)]
            fn overflowing_add_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_sub_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_mul_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_mul(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_mul(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_mul(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_div_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_div(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_div(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_div(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_rem_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_rem(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_rem(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_rem(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Self::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_shl_backend(
                self,
                rhs: Vector<3, $WideUnsigned, A>,
            ) -> (Self, Vector<3, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shl(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shl(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_shl(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Vector::<3, _, _>::new(overflow_x, overflow_y, overflow_z),
                )
            }

            #[inline(always)]
            fn overflowing_shr_backend(
                self,
                rhs: Vector<3, $WideUnsigned, A>,
            ) -> (Self, Vector<3, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shr(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shr(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_shr(rhs.z);
                (
                    Self::new(result_x, result_y, result_z),
                    Vector::<3, _, _>::new(overflow_x, overflow_y, overflow_z),
                )
            }
        }

        #[cfg(not(doc))]
        impl<A: Alignment> Vector<4, $Wide, A> {
            #[inline(always)]
            fn unbounded_shl_backend(self, rhs: Vector<4, $WideUnsigned, A>) -> Self {
                Self::new(
                    self.x.unbounded_shl(rhs.x),
                    self.y.unbounded_shl(rhs.y),
                    self.z.unbounded_shl(rhs.z),
                    self.w.unbounded_shl(rhs.w),
                )
            }

            #[inline(always)]
            fn unbounded_shr_backend(self, rhs: Vector<4, $WideUnsigned, A>) -> Self {
                Self::new(
                    self.x.unbounded_shr(rhs.x),
                    self.y.unbounded_shr(rhs.y),
                    self.z.unbounded_shr(rhs.z),
                    self.w.unbounded_shr(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_add_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_add(rhs.x),
                    self.y.saturating_add(rhs.y),
                    self.z.saturating_add(rhs.z),
                    self.w.saturating_add(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_sub_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_sub(rhs.x),
                    self.y.saturating_sub(rhs.y),
                    self.z.saturating_sub(rhs.z),
                    self.w.saturating_sub(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_mul_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_mul(rhs.x),
                    self.y.saturating_mul(rhs.y),
                    self.z.saturating_mul(rhs.z),
                    self.w.saturating_mul(rhs.w),
                )
            }

            #[inline(always)]
            fn saturating_div_backend(self, rhs: Self) -> Self {
                Self::new(
                    self.x.saturating_div(rhs.x),
                    self.y.saturating_div(rhs.y),
                    self.z.saturating_div(rhs.z),
                    self.w.saturating_div(rhs.w),
                )
            }

            #[inline(always)]
            fn max_backend(self, other: Self) -> Self {
                Self::new(
                    self.x.max(other.x),
                    self.y.max(other.y),
                    self.z.max(other.z),
                    self.w.max(other.w),
                )
            }

            #[inline(always)]
            fn min_backend(self, other: Self) -> Self {
                Self::new(
                    self.x.min(other.x),
                    self.y.min(other.y),
                    self.z.min(other.z),
                    self.w.min(other.w),
                )
            }

            #[inline(always)]
            fn max_element_backend(self) -> $Wide {
                self.x.max(self.y).max(self.z).max(self.w)
            }

            #[inline(always)]
            fn min_element_backend(self) -> $Wide {
                self.x.min(self.y).min(self.z).min(self.w)
            }

            #[inline(always)]
            fn overflowing_add_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_add(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_add(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_add(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_add(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_sub_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_sub(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_sub(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_sub(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_sub(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_mul_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_mul(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_mul(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_mul(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_mul(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_div_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_div(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_div(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_div(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_div(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            #[track_caller]
            fn overflowing_rem_backend(self, rhs: Self) -> (Self, Self) {
                let (result_x, overflow_x) = self.x.overflowing_rem(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_rem(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_rem(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_rem(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Self::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_shl_backend(
                self,
                rhs: Vector<4, $WideUnsigned, A>,
            ) -> (Self, Vector<4, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shl(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shl(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_shl(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_shl(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Vector::<4, _, _>::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }

            #[inline(always)]
            fn overflowing_shr_backend(
                self,
                rhs: Vector<4, $WideUnsigned, A>,
            ) -> (Self, Vector<4, $WideUnsigned, A>) {
                let (result_x, overflow_x) = self.x.overflowing_shr(rhs.x);
                let (result_y, overflow_y) = self.y.overflowing_shr(rhs.y);
                let (result_z, overflow_z) = self.z.overflowing_shr(rhs.z);
                let (result_w, overflow_w) = self.w.overflowing_shr(rhs.w);
                (
                    Self::new(result_x, result_y, result_z, result_w),
                    Vector::<4, _, _>::new(overflow_x, overflow_y, overflow_z, overflow_w),
                )
            }
        }
    };
}
impl_items!(i8x16, u8x16, true);
impl_items!(i8x32, u8x32, true);
impl_items!(i8x64, u8x64, true);
impl_items!(i16x8, u16x8, true);
impl_items!(i16x16, u16x16, true);
impl_items!(i16x32, u16x32, true);
impl_items!(i32x4, u32x4, true);
impl_items!(i32x8, u32x8, true);
impl_items!(i32x16, u32x16, true);
impl_items!(i64x2, u64x2, true);
impl_items!(i64x4, u64x4, true);
impl_items!(i64x8, u64x8, true);
impl_items!(u8x16, u8x16, false);
impl_items!(u8x32, u8x32, false);
impl_items!(u8x64, u8x64, false);
impl_items!(u16x8, u16x8, false);
impl_items!(u16x16, u16x16, false);
impl_items!(u16x32, u16x32, false);
impl_items!(u32x4, u32x4, false);
impl_items!(u32x8, u32x8, false);
impl_items!(u32x16, u32x16, false);
impl_items!(u64x2, u64x2, false);
impl_items!(u64x4, u64x4, false);
impl_items!(u64x8, u64x8, false);

#[cfg(test)]
mod tests {
    extern crate std;

    use wide::{i32x4, u32x4};

    use crate::{
        Unaligned, Vector,
        test_utils::{assert_panic_test_eq, assert_test_eq_or_panic, for_types, random_iter},
    };

    #[test]
    fn test_constants() {
        for_types!(|N, Wide: WideInteger| {
            assert_eq!(Vector::<N, Wide, Unaligned>::MIN, Vector::splat(Wide::MIN));
            assert_eq!(Vector::<N, Wide, Unaligned>::MAX, Vector::splat(Wide::MAX));
        });
    }

    #[test]
    fn test_unbounded_shl() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.unbounded_shl(b),
                    Vector::from_fn(|i| a[i].unbounded_shl(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_unbounded_shr() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.unbounded_shr(b),
                    Vector::from_fn(|i| a[i].unbounded_shr(b[i]))
                );
            }
        });
    }

    #[test]
    fn test_saturating_add() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.saturating_add(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).saturating_add(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_saturating_sub() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.saturating_sub(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).saturating_sub(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_saturating_mul() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.saturating_mul(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).saturating_mul(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_saturating_div() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                #[cfg(target_family = "wasm")]
                let b = b
                    .simd_eq_mask(Vector::splat(i32x4::ZERO))
                    .select(Vector::splat(i32x4::ONE), b);

                assert_panic_test_eq!(
                    a.saturating_div(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).saturating_div(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_max() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.max(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).max(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_min() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.min(b),
                    Vector::from_lane_fn(|lane| a.lane(lane).min(b.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_clamp() {
        for_types!(|N| {
            for [vector, min, max] in random_iter::<[Vector<N, i32x4, Unaligned>; 3]>().take(100) {
                assert_test_eq_or_panic!(
                    vector.clamp(min, max),
                    Vector::from_lane_fn(|lane| vector
                        .lane(lane)
                        .clamp(min.lane(lane), max.lane(lane)))
                );
            }
        });
    }

    #[test]
    fn test_max_element() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.max_element(),
                    i32x4::from_array(std::array::from_fn(|lane| vector.lane(lane).max_element()))
                );
            }
        });
    }

    #[test]
    fn test_min_element() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>().take(100) {
                assert_eq!(
                    vector.min_element(),
                    i32x4::from_array(std::array::from_fn(|lane| vector.lane(lane).min_element()))
                );
            }
        });
    }

    #[test]
    fn test_overflowing_neg() {
        for_types!(|N| {
            for vector in random_iter::<Vector<N, i32x4, Unaligned>>() {
                assert_eq!(
                    vector.overflowing_neg(),
                    (
                        Vector::from_fn(|i| vector[i].overflowing_neg().0),
                        Vector::from_fn(|i| vector[i].overflowing_neg().1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_add() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.overflowing_add(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_add(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_add(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_sub() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.overflowing_sub(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_sub(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_sub(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_mul() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                assert_eq!(
                    a.overflowing_mul(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_mul(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_mul(b[i]).1)
                    )
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_overflowing_div() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                #[cfg(target_family = "wasm")]
                let b = b
                    .simd_eq_mask(Vector::splat(i32x4::ZERO))
                    .select(Vector::splat(i32x4::ONE), b);

                assert_panic_test_eq!(
                    a.overflowing_div(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_div(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_div(b[i]).1)
                    )
                );
            }
        });
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn test_overflowing_rem() {
        for_types!(|N| {
            for [a, b] in random_iter::<[Vector<N, i32x4, Unaligned>; 2]>().take(100) {
                #[cfg(target_family = "wasm")]
                let b = b
                    .simd_eq_mask(Vector::splat(i32x4::ZERO))
                    .select(Vector::splat(i32x4::ONE), b);

                assert_panic_test_eq!(
                    a.overflowing_rem(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_rem(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_rem(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_shl() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_shl(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_shl(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_shl(b[i]).1)
                    )
                );
            }
        });
    }

    #[test]
    fn test_overflowing_shr() {
        for_types!(|N| {
            for (a, b) in
                random_iter::<(Vector<N, i32x4, Unaligned>, Vector<N, u32x4, Unaligned>)>()
            {
                assert_eq!(
                    a.overflowing_shr(b),
                    (
                        Vector::from_fn(|i| a[i].overflowing_shr(b[i]).0),
                        Vector::from_fn(|i| a[i].overflowing_shr(b[i]).1)
                    )
                );
            }
        });
    }
}
