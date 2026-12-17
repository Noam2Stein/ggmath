#[cfg(feature = "libm")]
use libm::Libm;

use crate::{PrimitiveSigned, PrimitiveUnsigned};

/// An internal trait that wraps primitive-float functions used in generic
/// contexts.
pub(crate) trait PrimitiveFloatUtils: Sized {
    const MIN: Self;

    const MAX: Self;

    const NAN: Self;

    const INFINITY: Self;

    const NEG_INFINITY: Self;

    const EPSILON: Self;

    const PI: Self;

    #[cfg(test)]
    const TAU: Self;

    #[expect(clippy::wrong_self_convention)]
    fn is_nan(self) -> bool;

    #[expect(clippy::wrong_self_convention)]
    fn is_finite(self) -> bool;

    #[expect(clippy::wrong_self_convention)]
    fn is_sign_positive(self) -> bool;

    #[expect(clippy::wrong_self_convention)]
    fn is_sign_negative(self) -> bool;

    fn recip(self) -> Self;

    fn clamp(self, min: Self, max: Self) -> Self;

    fn abs(self) -> Self;

    fn signum(self) -> Self;

    fn copysign(self, sign: Self) -> Self;

    fn floor(self) -> Self;

    fn ceil(self) -> Self;

    fn round(self) -> Self;

    fn trunc(self) -> Self;

    fn mul_add(self, a: Self, b: Self) -> Self;

    fn div_euclid(self, rhs: Self) -> Self;

    fn rem_euclid(self, rhs: Self) -> Self;

    fn powf(self, n: Self) -> Self;

    fn sqrt(self) -> Self;

    fn exp(self) -> Self;

    fn exp2(self) -> Self;

    fn ln(self) -> Self;

    fn log2(self) -> Self;

    fn sin(self) -> Self;

    fn cos(self) -> Self;

    fn tan(self) -> Self;

    fn asin(self) -> Self;

    fn acos(self) -> Self;

    fn atan(self) -> Self;

    fn atan2(self, other: Self) -> Self;

    fn sin_cos(self) -> (Self, Self);

    fn as_from(value: f64) -> Self;
}

/// An internal trait that wraps primitive-integer functions used in generic
/// contexts.
pub(crate) trait PrimitiveIntegerUtils: Sized {
    const MIN: Self;
    const BITS: u32;
    const BITS_AS_SELF: Self;
    const IS_SIGNED: bool;

    fn unbounded_shl(self, rhs: u32) -> Self;

    fn unbounded_shr(self, rhs: u32) -> Self;

    fn checked_div(self, rhs: Self) -> Option<Self>;

    fn checked_rem(self, rhs: Self) -> Option<Self>;

    fn saturating_add(self, rhs: Self) -> Self;

    fn saturating_sub(self, rhs: Self) -> Self;

    fn saturating_mul(self, rhs: Self) -> Self;

    fn saturating_div(self, rhs: Self) -> Self;

    fn wrapping_neg(self) -> Self;

    fn wrapping_add(self, rhs: Self) -> Self;

    fn wrapping_sub(self, rhs: Self) -> Self;

    fn wrapping_mul(self, rhs: Self) -> Self;

    fn wrapping_div(self, rhs: Self) -> Self;

    fn wrapping_rem(self, rhs: Self) -> Self;

    fn wrapping_shl(self, rhs: u32) -> Self;

    fn wrapping_shr(self, rhs: u32) -> Self;

    fn overflowing_add(self, rhs: Self) -> (Self, bool);

    fn overflowing_sub(self, rhs: Self) -> (Self, bool);

    fn overflowing_mul(self, rhs: Self) -> (Self, bool);

    #[track_caller]
    fn overflowing_div(self, rhs: Self) -> (Self, bool);

    #[track_caller]
    fn overflowing_rem(self, rhs: Self) -> (Self, bool);

    #[expect(clippy::wrong_self_convention)]
    fn as_u32(self) -> u32;
}

/// An internal trait that wraps primitive-signed-integer functions used in
/// generic contexts.
pub(crate) trait PrimitiveSignedUtils: Sized {
    fn saturating_abs(self) -> Self;

    fn wrapping_abs(self) -> Self;

    fn signum(self) -> Self;

    #[expect(clippy::wrong_self_convention)]
    fn is_positive(self) -> bool;

    #[expect(clippy::wrong_self_convention)]
    fn is_negative(self) -> bool;

    fn saturating_neg(self) -> Self;

    fn saturating_add_unsigned(self, rhs: Self::Unsigned) -> Self
    where
        Self: PrimitiveSigned;

    fn saturating_sub_unsigned(self, rhs: Self::Unsigned) -> Self
    where
        Self: PrimitiveSigned;

    fn overflowing_add_unsigned(self, rhs: Self::Unsigned) -> (Self, bool)
    where
        Self: PrimitiveSigned;

    fn overflowing_sub_unsigned(self, rhs: Self::Unsigned) -> (Self, bool)
    where
        Self: PrimitiveSigned;
}

/// An internal trait that wraps primitive-unsigned-integer functions used in
/// generic contexts.
pub(crate) trait PrimitiveUnsignedUtils: Sized {
    const U32_MAX_AS_SELF: Self;

    fn saturating_add_signed(self, rhs: Self::Signed) -> Self
    where
        Self: PrimitiveUnsigned;

    fn saturating_sub_signed(self, rhs: Self::Signed) -> Self
    where
        Self: PrimitiveUnsigned;

    fn overflowing_add_signed(self, rhs: Self::Signed) -> (Self, bool)
    where
        Self: PrimitiveUnsigned;

    fn overflowing_sub_signed(self, rhs: Self::Signed) -> (Self, bool)
    where
        Self: PrimitiveUnsigned;
}

macro_rules! impl_float {
    ($T:ident, $UnsignedT:ident) => {
        impl PrimitiveFloatUtils for $T {
            const MIN: Self = Self::MIN;

            const MAX: Self = Self::MAX;

            const NAN: Self = Self::NAN;

            const INFINITY: Self = Self::INFINITY;

            const NEG_INFINITY: Self = Self::NEG_INFINITY;

            const EPSILON: Self = Self::EPSILON;

            const PI: Self = core::$T::consts::PI;

            #[cfg(test)]
            const TAU: Self = core::$T::consts::TAU;

            #[inline(always)]
            fn is_nan(self) -> bool {
                self.is_nan()
            }

            #[inline(always)]
            fn is_finite(self) -> bool {
                self.is_finite()
            }

            #[inline(always)]
            fn is_sign_positive(self) -> bool {
                self.is_sign_positive()
            }

            #[inline(always)]
            fn is_sign_negative(self) -> bool {
                self.is_sign_negative()
            }

            #[inline(always)]
            fn recip(self) -> Self {
                self.recip()
            }

            #[inline(always)]
            fn clamp(self, min: Self, max: Self) -> Self {
                self.clamp(min, max)
            }

            #[inline(always)]
            fn abs(self) -> Self {
                self.abs()
            }

            #[inline(always)]
            fn signum(self) -> Self {
                self.signum()
            }

            #[inline(always)]
            fn copysign(self, sign: Self) -> Self {
                self.copysign(sign)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn floor(self) -> Self {
                self.floor()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn floor(self) -> Self {
                Libm::<$T>::floor(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn ceil(self) -> Self {
                self.ceil()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn ceil(self) -> Self {
                Libm::<$T>::ceil(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn round(self) -> Self {
                self.round()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn round(self) -> Self {
                Libm::<$T>::round(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn trunc(self) -> Self {
                self.trunc()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn trunc(self) -> Self {
                Libm::<$T>::trunc(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn mul_add(self, a: Self, b: Self) -> Self {
                self.mul_add(a, b)
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn mul_add(self, a: Self, b: Self) -> Self {
                Libm::<$T>::fma(self, a, b)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn div_euclid(self, rhs: Self) -> Self {
                self.div_euclid(rhs)
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn div_euclid(self, rhs: Self) -> Self {
                // Based on https://doc.rust-lang.org/src/std/f32.rs.html#293
                let q = (self / rhs).trunc();
                if self % rhs < 0.0 {
                    return if rhs > 0.0 { q - 1.0 } else { q + 1.0 };
                }

                q
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn rem_euclid(self, rhs: Self) -> Self {
                self.rem_euclid(rhs)
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn rem_euclid(self, rhs: Self) -> Self {
                let r = self % rhs;

                if r < 0.0 { r + rhs.abs() } else { r }
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn powf(self, n: Self) -> Self {
                self.powf(n)
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn powf(self, n: Self) -> Self {
                Libm::<$T>::pow(self, n)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn sqrt(self) -> Self {
                self.sqrt()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn sqrt(self) -> Self {
                Libm::<$T>::sqrt(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn exp(self) -> Self {
                self.exp()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn exp(self) -> Self {
                Libm::<$T>::exp(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn exp2(self) -> Self {
                self.exp2()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn exp2(self) -> Self {
                Libm::<$T>::exp2(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn ln(self) -> Self {
                self.ln()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn ln(self) -> Self {
                Libm::<$T>::log(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn log2(self) -> Self {
                self.log2()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn log2(self) -> Self {
                Libm::<$T>::log2(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn sin(self) -> Self {
                self.sin()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn sin(self) -> Self {
                Libm::<$T>::sin(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn cos(self) -> Self {
                self.cos()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn cos(self) -> Self {
                Libm::<$T>::cos(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn tan(self) -> Self {
                self.tan()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn tan(self) -> Self {
                Libm::<$T>::tan(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn asin(self) -> Self {
                self.asin()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn asin(self) -> Self {
                Libm::<$T>::asin(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn acos(self) -> Self {
                self.acos()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn acos(self) -> Self {
                Libm::<$T>::acos(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn atan(self) -> Self {
                self.atan()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn atan(self) -> Self {
                Libm::<$T>::atan(self)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn atan2(self, other: Self) -> Self {
                self.atan2(other)
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn atan2(self, other: Self) -> Self {
                Libm::<$T>::atan2(self, other)
            }

            #[cfg(not(feature = "libm"))]
            #[inline(always)]
            fn sin_cos(self) -> (Self, Self) {
                self.sin_cos()
            }

            #[cfg(feature = "libm")]
            #[inline(always)]
            fn sin_cos(self) -> (Self, Self) {
                Libm::<$T>::sincos(self)
            }

            #[inline(always)]
            fn as_from(value: f64) -> Self {
                value as Self
            }
        }
    };
}
impl_float!(f32, u32);
impl_float!(f64, u64);

macro_rules! impl_integer {
    ($T:ident, $IS_SIGNED:expr) => {
        impl PrimitiveIntegerUtils for $T {
            const MIN: Self = Self::MIN;
            const BITS: u32 = Self::BITS;
            const BITS_AS_SELF: Self = Self::BITS as Self;
            const IS_SIGNED: bool = $IS_SIGNED;

            #[inline(always)]
            fn unbounded_shl(self, rhs: u32) -> Self {
                self.unbounded_shl(rhs)
            }

            #[inline(always)]
            fn unbounded_shr(self, rhs: u32) -> Self {
                self.unbounded_shr(rhs)
            }

            #[inline(always)]
            fn checked_div(self, rhs: Self) -> Option<Self> {
                self.checked_div(rhs)
            }

            #[inline(always)]
            fn checked_rem(self, rhs: Self) -> Option<Self> {
                self.checked_rem(rhs)
            }

            #[inline(always)]
            fn saturating_add(self, rhs: Self) -> Self {
                self.saturating_add(rhs)
            }

            #[inline(always)]
            fn saturating_sub(self, rhs: Self) -> Self {
                self.saturating_sub(rhs)
            }

            #[inline(always)]
            fn saturating_mul(self, rhs: Self) -> Self {
                self.saturating_mul(rhs)
            }

            #[inline(always)]
            fn saturating_div(self, rhs: Self) -> Self {
                self.saturating_div(rhs)
            }

            #[inline(always)]
            fn wrapping_neg(self) -> Self {
                self.wrapping_neg()
            }

            #[inline(always)]
            fn wrapping_add(self, rhs: Self) -> Self {
                self.wrapping_add(rhs)
            }

            #[inline(always)]
            fn wrapping_sub(self, rhs: Self) -> Self {
                self.wrapping_sub(rhs)
            }

            #[inline(always)]
            fn wrapping_mul(self, rhs: Self) -> Self {
                self.wrapping_mul(rhs)
            }

            #[inline(always)]
            fn wrapping_div(self, rhs: Self) -> Self {
                self.wrapping_div(rhs)
            }

            #[inline(always)]
            fn wrapping_rem(self, rhs: Self) -> Self {
                self.wrapping_rem(rhs)
            }

            #[inline(always)]
            fn wrapping_shl(self, rhs: u32) -> Self {
                self.wrapping_shl(rhs)
            }

            #[inline(always)]
            fn wrapping_shr(self, rhs: u32) -> Self {
                self.wrapping_shr(rhs)
            }

            #[inline(always)]
            fn overflowing_add(self, rhs: Self) -> (Self, bool) {
                self.overflowing_add(rhs)
            }

            #[inline(always)]
            fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
                self.overflowing_sub(rhs)
            }

            #[inline(always)]
            fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
                self.overflowing_mul(rhs)
            }

            #[inline(always)]
            fn overflowing_div(self, rhs: Self) -> (Self, bool) {
                self.overflowing_div(rhs)
            }

            #[inline(always)]
            fn overflowing_rem(self, rhs: Self) -> (Self, bool) {
                self.overflowing_rem(rhs)
            }

            #[inline(always)]
            fn as_u32(self) -> u32 {
                self as u32
            }
        }
    };
}
impl_integer!(i8, true);
impl_integer!(i16, true);
impl_integer!(i32, true);
impl_integer!(i64, true);
impl_integer!(i128, true);
impl_integer!(isize, true);
impl_integer!(u8, false);
impl_integer!(u16, false);
impl_integer!(u32, false);
impl_integer!(u64, false);
impl_integer!(u128, false);
impl_integer!(usize, false);

macro_rules! impl_signed {
    ($T:ident, $UnsignedT:ident) => {
        impl PrimitiveSignedUtils for $T {
            #[inline(always)]
            fn saturating_abs(self) -> Self {
                self.saturating_abs()
            }

            #[inline(always)]
            fn wrapping_abs(self) -> Self {
                self.wrapping_abs()
            }

            #[inline(always)]
            fn signum(self) -> Self {
                self.signum()
            }

            #[inline(always)]
            fn is_positive(self) -> bool {
                self.is_positive()
            }

            #[inline(always)]
            fn is_negative(self) -> bool {
                self.is_negative()
            }

            #[inline(always)]
            fn saturating_neg(self) -> Self {
                self.saturating_neg()
            }

            #[inline(always)]
            fn saturating_add_unsigned(self, rhs: $UnsignedT) -> Self {
                self.saturating_add_unsigned(rhs)
            }

            #[inline(always)]
            fn saturating_sub_unsigned(self, rhs: $UnsignedT) -> Self {
                self.saturating_sub_unsigned(rhs)
            }

            #[inline(always)]
            fn overflowing_add_unsigned(self, rhs: $UnsignedT) -> (Self, bool) {
                self.overflowing_add_unsigned(rhs)
            }

            #[inline(always)]
            fn overflowing_sub_unsigned(self, rhs: $UnsignedT) -> (Self, bool) {
                self.overflowing_sub_unsigned(rhs)
            }
        }
    };
}
impl_signed!(i8, u8);
impl_signed!(i16, u16);
impl_signed!(i32, u32);
impl_signed!(i64, u64);
impl_signed!(i128, u128);
impl_signed!(isize, usize);

macro_rules! impl_unsigned {
    ($T:ident, $SignedT:ident) => {
        impl PrimitiveUnsignedUtils for $T {
            const U32_MAX_AS_SELF: Self = u32::MAX as Self;

            #[inline(always)]
            fn saturating_add_signed(self, rhs: $SignedT) -> Self {
                self.saturating_add_signed(rhs)
            }

            #[inline(always)]
            fn saturating_sub_signed(self, rhs: $SignedT) -> Self {
                self.saturating_sub_signed(rhs)
            }

            #[inline(always)]
            fn overflowing_add_signed(self, rhs: $SignedT) -> (Self, bool) {
                self.overflowing_add_signed(rhs)
            }

            #[inline(always)]
            fn overflowing_sub_signed(self, rhs: $SignedT) -> (Self, bool) {
                self.overflowing_sub_signed(rhs)
            }
        }
    };
}
impl_unsigned!(u8, i8);
impl_unsigned!(u16, i16);
impl_unsigned!(u32, i32);
impl_unsigned!(u64, i64);
impl_unsigned!(u128, i128);
impl_unsigned!(usize, isize);
