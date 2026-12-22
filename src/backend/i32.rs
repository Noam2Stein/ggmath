#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;
#[cfg(target_arch = "aarch64")]
use core::{arch::aarch64::*, mem::transmute};

use wide::i32x4;

#[cfg(feature = "libm")]
#[allow(
    unused_imports,
    reason = "rust-analyser incorrectly treats this import as unused"
)]
use crate::utils::PrimitiveFloatUtils;
use crate::{
    Aligned, Mask, Mask3A, Mask4A, Rotor, Rotor3A, Vec3A, Vec4A, Vector,
    backend::{
        AffineBackend, IntegerVectorBackend, MaskBackend, RotorBackend, SignedVectorBackend,
        VectorBackend,
    },
    utils::safe_target_feature,
};

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<3, Aligned> for i32 {
    type Inner = i32x4;

    #[inline]
    fn eq(vector: &Vec3A<i32>, other: &Vec3A<i32>) -> bool {
        vector.eq_mask(*other).all()
    }

    #[inline]
    fn ne(vector: &Vec3A<i32>, other: &Vec3A<i32>) -> bool {
        !(vector == other)
    }

    #[inline]
    fn neg(vector: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_neg(),
            _ => vector.wrapping_neg(),
        }
    }

    #[inline]
    fn not(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(!vector.0)
    }

    #[inline]
    fn add(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_add(rhs),
            _ => vector.wrapping_add(rhs),
        }
    }

    #[inline]
    fn sub(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_sub(rhs),
            _ => vector.wrapping_sub(rhs),
        }
    }

    #[inline]
    fn mul(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_mul(rhs),
            _ => vector.wrapping_mul(rhs),
        }
    }

    #[inline]
    fn div(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_div(rhs),
            _ => vector.wrapping_div(rhs),
        }
    }

    #[inline]
    fn rem(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_rem(rhs),
            _ => vector.wrapping_rem(rhs),
        }
    }

    #[inline]
    fn shl(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shl(rhs.cast_unsigned()),
            _ => vector.wrapping_shl(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shl_scalar(vector: Vec3A<i32>, rhs: i32) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shl_scalar(rhs.cast_unsigned()),
            _ => vector.wrapping_shl_scalar(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shr(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shr(rhs.cast_unsigned()),
            _ => vector.wrapping_shr(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shr_scalar(vector: Vec3A<i32>, rhs: i32) -> Vec3A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shr_scalar(rhs.cast_unsigned()),
            _ => vector.wrapping_shr_scalar(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn bitand(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 & rhs.0)
    }

    #[inline]
    fn bitor(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 | rhs.0)
    }

    #[inline]
    fn bitxor(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 ^ rhs.0)
    }

    #[inline]
    fn element_sum(vector: Vec3A<i32>) -> i32 {
        vector.x + vector.y + vector.z
    }

    #[inline]
    fn element_product(vector: Vec3A<i32>) -> i32 {
        vector.x * vector.y * vector.z
    }

    #[inline]
    fn eq_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_eq(other.0))
    }

    #[inline]
    fn ne_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_ne(other.0))
    }

    #[inline]
    fn lt_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_lt(other.0))
    }

    #[inline]
    fn gt_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_gt(other.0))
    }

    #[inline]
    fn le_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_le(other.0))
    }

    #[inline]
    fn ge_mask(vector: Vec3A<i32>, other: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.simd_ge(other.0))
    }
}

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<4, Aligned> for i32 {
    type Inner = i32x4;

    #[inline]
    fn eq(vector: &Vec4A<i32>, other: &Vec4A<i32>) -> bool {
        vector.0 == other.0
    }

    #[inline]
    fn ne(vector: &Vec4A<i32>, other: &Vec4A<i32>) -> bool {
        !(vector == other)
    }

    #[inline]
    fn neg(vector: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_neg(),
            _ => vector.wrapping_neg(),
        }
    }

    #[inline]
    fn not(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(!vector.0)
    }

    #[inline]
    fn add(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_add(rhs),
            _ => vector.wrapping_add(rhs),
        }
    }

    #[inline]
    fn sub(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_sub(rhs),
            _ => vector.wrapping_sub(rhs),
        }
    }

    #[inline]
    fn mul(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_mul(rhs),
            _ => vector.wrapping_mul(rhs),
        }
    }

    #[inline]
    fn div(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_div(rhs),
            _ => vector.wrapping_div(rhs),
        }
    }

    #[inline]
    fn rem(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_rem(rhs),
            _ => vector.wrapping_rem(rhs),
        }
    }

    #[inline]
    fn shl(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shl(rhs.cast_unsigned()),
            _ => vector.wrapping_shl(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shl_scalar(vector: Vec4A<i32>, rhs: i32) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shl_scalar(rhs.cast_unsigned()),
            _ => vector.wrapping_shl_scalar(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shr(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shr(rhs.cast_unsigned()),
            _ => vector.wrapping_shr(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn shr_scalar(vector: Vec4A<i32>, rhs: i32) -> Vec4A<i32> {
        cfg_select! {
            debug_assertions => vector.strict_shr_scalar(rhs.cast_unsigned()),
            _ => vector.wrapping_shr_scalar(rhs.cast_unsigned()),
        }
    }

    #[inline]
    fn bitand(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 & rhs.0)
    }

    #[inline]
    fn bitor(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 | rhs.0)
    }

    #[inline]
    fn bitxor(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 ^ rhs.0)
    }

    #[inline]
    fn element_sum(vector: Vec4A<i32>) -> i32 {
        vector.x + vector.y + (vector.z + vector.w)
    }

    #[inline]
    fn element_product(vector: Vec4A<i32>) -> i32 {
        vector.x * vector.y * (vector.z * vector.w)
    }

    #[inline]
    fn eq_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_eq(other.0))
    }

    #[inline]
    fn ne_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_ne(other.0))
    }

    #[inline]
    fn lt_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_lt(other.0))
    }

    #[inline]
    fn gt_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_gt(other.0))
    }

    #[inline]
    fn le_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_le(other.0))
    }

    #[inline]
    fn ge_mask(vector: Vec4A<i32>, other: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.simd_ge(other.0))
    }
}

// SAFETY: The first `i32x4` represents the matrix, the first two elements of
// the second `i32x4` represent the vector, and the two remaining elements are
// padding. The padding satisfies the requirements of `Pod`. `Mat2A<i32>` is
// represented by `Vec4A<i32>` which is represented by `i32x4`, so we have the
// same alignment.
unsafe impl AffineBackend<2, Aligned> for i32 {
    type Inner = [i32x4; 2];
}

impl RotorBackend<3, Aligned> for i32 {
    #[inline]
    fn conjugate(rotor: Rotor3A<i32>) -> Rotor3A<i32> {
        const SIGNS: Vec4A<i32> = Vec4A::<i32>::new(-1, -1, -1, 1);

        Rotor3A::from_vector(rotor.0 * SIGNS)
    }

    #[inline]
    fn mul(rotor: Rotor3A<i32>, rhs: Rotor3A<i32>) -> Rotor3A<i32> {
        const PNPN: Vec4A<i32> = Vec4A::new(1, -1, 1, -1);
        const PPNN: Vec4A<i32> = Vec4A::new(1, 1, -1, -1);
        const NPPN: Vec4A<i32> = Vec4A::new(-1, 1, 1, -1);

        Rotor(
            rotor.0 * rhs.0.wwww()
                + PNPN * rotor.0.wzyx() * rhs.0.xxxx()
                + PPNN * rotor.0.zwxy() * rhs.0.yyyy()
                + NPPN * rotor.0.yxwz() * rhs.0.zzzz(),
        )
    }
}

// `Self::Inner` follows its requirements.
unsafe impl MaskBackend<3, Aligned> for i32 {
    type Inner = i32x4;

    #[inline]
    fn from_array(array: [bool; 3]) -> Mask3A<i32> {
        Mask(-i32x4::from_array([
            array[0] as i32,
            array[1] as i32,
            array[2] as i32,
            array[2] as i32,
        ]))
    }

    #[inline]
    fn splat(value: bool) -> Mask3A<i32> {
        Mask(i32x4::splat(-(value as i32)))
    }

    #[inline]
    fn to_array(mask: Mask3A<i32>) -> [bool; 3] {
        let bitmask = mask.0.to_bitmask();
        [
            bitmask & 0b001 != 0,
            bitmask & 0b010 != 0,
            bitmask & 0b100 != 0,
        ]
    }

    safe_target_feature! {
    #[inline]
    fn all(mask: Mask3A<i32>) -> bool {
        cfg_select! {
            target_feature = "sse2" => {
                let mask = _mm_castsi128_ps(__m128i::from(mask.0));
                _mm_movemask_ps(mask) & 0b111 == 0b111
            }
            target_arch = "aarch64" => {
                // SAFETY: Both types accept all bit-patterns.
                const MASK: uint32x4_t = unsafe {
                    transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0])
                };

                let mask = uint32x4_t::from(mask.0.cast_unsigned());
                let masked = vandq_u32(mask, MASK);
                let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
                let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

                bitmask == 0b111
            }
            target_arch = "wasm32" => {
                mask.0.to_bitmask() & 0b111 == 0b111
            }
        }
    }
    }

    safe_target_feature! {
    #[inline]
    fn any(mask: Mask3A<i32>) -> bool {
        cfg_select! {
            target_feature = "sse2" => {
                let mask = _mm_castsi128_ps(__m128i::from(mask.0));
                _mm_movemask_ps(mask) & 0b111 != 0
            }
            target_arch = "aarch64" => {
                // SAFETY: Both types accept all bit-patterns.
                const MASK: uint32x4_t = unsafe {
                    transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0])
                };

                let mask = uint32x4_t::from(mask.0.cast_unsigned());
                let masked = vandq_u32(mask, MASK);
                let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
                let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

                bitmask != 0
            }
            target_arch = "wasm32" => {
                mask.0.to_bitmask() & 0b111 != 0
            }
        }
    }
    }

    #[inline]
    fn select(mask: Mask3A<i32>, if_true: Vec3A<i32>, if_false: Vec3A<i32>) -> Vec3A<i32> {
        Vector(mask.0.select(if_true.0, if_false.0))
    }

    #[inline]
    fn get(mask: Mask3A<i32>, index: usize) -> bool {
        match index {
            0 => mask.0.to_bitmask() & 0b001 != 0,
            1 => mask.0.to_bitmask() & 0b010 != 0,
            2 => mask.0.to_bitmask() & 0b100 != 0,
            _ => panic!("index out of bounds"),
        }
    }

    #[inline]
    fn set(mask: &mut Mask3A<i32>, index: usize, value: bool) {
        if index < 3 {
            // SAFETY: `*mut i32x4` is valid as `*mut i32` for 4 values. Adding
            // `index` is valid because it was just checked to be less then 3,
            // and the result is a pointer to a valid `i32`.
            let slot = unsafe {
                core::ptr::from_mut::<i32x4>(&mut mask.0)
                    .cast::<i32>()
                    .add(index)
                    .as_mut()
                    .unwrap_unchecked()
            };

            *slot = -(value as i32);
        } else {
            panic!("index out of bounds")
        }
    }

    safe_target_feature! {
    #[inline]
    fn eq(mask: &Mask3A<i32>, other: &Mask3A<i32>) -> bool {
        cfg_select! {
            target_feature = "sse2" => {
                let mask = _mm_castsi128_ps(__m128i::from(mask.0));
                let other = _mm_castsi128_ps(__m128i::from(other.0));
                _mm_movemask_ps(mask) & 0b111 == _mm_movemask_ps(other) & 0b111
            }
            target_arch = "aarch64" => {
                // SAFETY: Both types accept all bit-patterns.
                const MASK: uint32x4_t = unsafe {
                    transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0])
                };

                let mask = uint32x4_t::from(mask.0.cast_unsigned());
                let other = uint32x4_t::from(other.0.cast_unsigned());
                let masked = vandq_u32(vceqq_u32(mask, other), MASK);
                let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
                let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

                bitmask == 0b111
            }
            target_arch = "wasm32" => {
                mask.0.to_bitmask() & 0b111 == other.0.to_bitmask() & 0b111
            }
        }
    }
    }

    #[inline]
    fn ne(mask: &Mask3A<i32>, other: &Mask3A<i32>) -> bool {
        !(mask == other)
    }

    #[inline]
    fn not(mask: Mask3A<i32>) -> Mask3A<i32> {
        Mask(!mask.0)
    }

    #[inline]
    fn bitand(mask: Mask3A<i32>, rhs: Mask3A<i32>) -> Mask3A<i32> {
        Mask(mask.0 & rhs.0)
    }

    #[inline]
    fn bitor(mask: Mask3A<i32>, rhs: Mask3A<i32>) -> Mask3A<i32> {
        Mask(mask.0 | rhs.0)
    }

    #[inline]
    fn bitxor(mask: Mask3A<i32>, rhs: Mask3A<i32>) -> Mask3A<i32> {
        Mask(mask.0 ^ rhs.0)
    }
}

// `Self::Inner` follows its requirements.
unsafe impl MaskBackend<4, Aligned> for i32 {
    type Inner = i32x4;

    #[inline]
    fn from_array(array: [bool; 4]) -> Mask4A<i32> {
        Mask(-i32x4::from_array([
            array[0] as i32,
            array[1] as i32,
            array[2] as i32,
            array[3] as i32,
        ]))
    }

    #[inline]
    fn splat(value: bool) -> Mask4A<i32> {
        Mask(i32x4::splat(-(value as i32)))
    }

    #[inline]
    fn to_array(mask: Mask4A<i32>) -> [bool; 4] {
        let bitmask = mask.0.to_bitmask();
        [
            bitmask & 0b0001 != 0,
            bitmask & 0b0010 != 0,
            bitmask & 0b0100 != 0,
            bitmask & 0b1000 != 0,
        ]
    }

    #[inline]
    fn all(mask: Mask4A<i32>) -> bool {
        mask.0.all()
    }

    #[inline]
    fn any(mask: Mask4A<i32>) -> bool {
        mask.0.any()
    }

    #[inline]
    fn select(mask: Mask4A<i32>, if_true: Vec4A<i32>, if_false: Vec4A<i32>) -> Vec4A<i32> {
        Vector(mask.0.select(if_true.0, if_false.0))
    }

    #[inline]
    fn get(mask: Mask4A<i32>, index: usize) -> bool {
        match index {
            0 => mask.0.to_bitmask() & 0b0001 != 0,
            1 => mask.0.to_bitmask() & 0b0010 != 0,
            2 => mask.0.to_bitmask() & 0b0100 != 0,
            3 => mask.0.to_bitmask() & 0b1000 != 0,
            _ => panic!("index out of bounds"),
        }
    }

    #[inline]
    fn set(mask: &mut Mask4A<i32>, index: usize, value: bool) {
        if index < 4 {
            // SAFETY: `*mut i32x4` is valid as `*mut i32` for 4 values. Adding
            // `index` is valid because it was just checked to be less then 4,
            // and the result is a pointer to a valid `i32`.
            let slot = unsafe {
                core::ptr::from_mut::<i32x4>(&mut mask.0)
                    .cast::<i32>()
                    .add(index)
                    .as_mut()
                    .unwrap_unchecked()
            };

            *slot = -(value as i32);
        } else {
            panic!("index out of bounds")
        }
    }

    #[inline]
    fn eq(mask: &Mask4A<i32>, other: &Mask4A<i32>) -> bool {
        mask.0 == other.0
    }

    #[inline]
    fn ne(mask: &Mask4A<i32>, other: &Mask4A<i32>) -> bool {
        !(mask == other)
    }

    #[inline]
    fn not(mask: Mask4A<i32>) -> Mask4A<i32> {
        Mask(!mask.0)
    }

    #[inline]
    fn bitand(mask: Mask4A<i32>, rhs: Mask4A<i32>) -> Mask4A<i32> {
        Mask(mask.0 & rhs.0)
    }

    #[inline]
    fn bitor(mask: Mask4A<i32>, rhs: Mask4A<i32>) -> Mask4A<i32> {
        Mask(mask.0 | rhs.0)
    }

    #[inline]
    fn bitxor(mask: Mask4A<i32>, rhs: Mask4A<i32>) -> Mask4A<i32> {
        Mask(mask.0 ^ rhs.0)
    }
}

impl IntegerVectorBackend<3, Aligned> for i32 {
    #[inline]
    fn max(vector: Vec3A<i32>, other: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.max(other.0))
    }

    #[inline]
    fn min(vector: Vec3A<i32>, other: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.min(other.0))
    }

    #[inline]
    fn max_element(vector: Vec3A<i32>) -> i32 {
        vector.x.max(vector.y).max(vector.z)
    }

    #[inline]
    fn min_element(vector: Vec3A<i32>) -> i32 {
        vector.x.min(vector.y).min(vector.z)
    }

    #[inline]
    fn unbounded_shl(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0.unbounded_shl(rhs.0))
    }

    #[inline]
    fn unbounded_shl_scalar(vector: Vec3A<i32>, rhs: u32) -> Vec3A<i32> {
        Vector(vector.0.unbounded_shl_scalar(rhs))
    }

    #[inline]
    fn unbounded_shr(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0.unbounded_shr(rhs.0))
    }

    #[inline]
    fn unbounded_shr_scalar(vector: Vec3A<i32>, rhs: u32) -> Vec3A<i32> {
        Vector(vector.0.unbounded_shr_scalar(rhs))
    }

    #[inline]
    fn saturating_add(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_add(rhs.0))
    }

    #[inline]
    fn saturating_sub(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_sub(rhs.0))
    }

    #[inline]
    fn saturating_mul(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_mul(rhs.0))
    }

    #[inline]
    fn saturating_div(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vec3A::new(
            vector.x.saturating_div(rhs.x),
            vector.y.saturating_div(rhs.y),
            vector.z.saturating_div(rhs.z),
        )
    }

    #[inline]
    fn wrapping_neg(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(-vector.0)
    }

    #[inline]
    fn wrapping_add(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 + rhs.0)
    }

    #[inline]
    fn wrapping_sub(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 - rhs.0)
    }

    #[inline]
    fn wrapping_mul(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0 * rhs.0)
    }

    #[inline]
    fn wrapping_div(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vec3A::new(
            vector.x.wrapping_div(rhs.x),
            vector.y.wrapping_div(rhs.y),
            vector.z.wrapping_div(rhs.z),
        )
    }

    #[inline]
    fn wrapping_rem(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> Vec3A<i32> {
        Vec3A::new(
            vector.x.wrapping_rem(rhs.x),
            vector.y.wrapping_rem(rhs.y),
            vector.z.wrapping_rem(rhs.z),
        )
    }

    #[inline]
    fn wrapping_shl(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0 << rhs.0)
    }

    #[inline]
    fn wrapping_shl_scalar(vector: Vec3A<i32>, rhs: u32) -> Vec3A<i32> {
        Vector(vector.0 << rhs)
    }

    #[inline]
    fn wrapping_shr(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0 >> rhs.0)
    }

    #[inline]
    fn wrapping_shr_scalar(vector: Vec3A<i32>, rhs: u32) -> Vec3A<i32> {
        Vector(vector.0 >> rhs)
    }

    #[inline]
    fn overflowing_add(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> (Vec3A<i32>, Mask3A<i32>) {
        let (result, overflow) = vector.0.overflowing_add(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_sub(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> (Vec3A<i32>, Mask3A<i32>) {
        let (result, overflow) = vector.0.overflowing_sub(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_mul(vector: Vec3A<i32>, rhs: Vec3A<i32>) -> (Vec3A<i32>, Mask3A<i32>) {
        let (result, overflow) = vector.0.overflowing_mul(rhs.0);
        (Vector(result), Mask(overflow))
    }
}

impl IntegerVectorBackend<4, Aligned> for i32 {
    #[inline]
    fn max(vector: Vec4A<i32>, other: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.max(other.0))
    }

    #[inline]
    fn min(vector: Vec4A<i32>, other: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.min(other.0))
    }

    #[inline]
    fn max_element(vector: Vec4A<i32>) -> i32 {
        vector.0.reduce_max()
    }

    #[inline]
    fn min_element(vector: Vec4A<i32>) -> i32 {
        vector.0.reduce_min()
    }

    #[inline]
    fn unbounded_shl(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0.unbounded_shl(rhs.0))
    }

    #[inline]
    fn unbounded_shl_scalar(vector: Vec4A<i32>, rhs: u32) -> Vec4A<i32> {
        Vector(vector.0.unbounded_shl_scalar(rhs))
    }

    #[inline]
    fn unbounded_shr(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0.unbounded_shr(rhs.0))
    }

    #[inline]
    fn unbounded_shr_scalar(vector: Vec4A<i32>, rhs: u32) -> Vec4A<i32> {
        Vector(vector.0.unbounded_shr_scalar(rhs))
    }

    #[inline]
    fn saturating_add(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_add(rhs.0))
    }

    #[inline]
    fn saturating_sub(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_sub(rhs.0))
    }

    #[inline]
    fn saturating_mul(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_mul(rhs.0))
    }

    #[inline]
    fn saturating_div(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_div(rhs.0))
    }

    #[inline]
    fn wrapping_neg(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(-vector.0)
    }

    #[inline]
    fn wrapping_add(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 + rhs.0)
    }

    #[inline]
    fn wrapping_sub(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 - rhs.0)
    }

    #[inline]
    fn wrapping_mul(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 * rhs.0)
    }

    #[inline]
    fn wrapping_div(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 / rhs.0)
    }

    #[inline]
    fn wrapping_rem(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0 % rhs.0)
    }

    #[inline]
    fn wrapping_shl(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0 << rhs.0)
    }

    #[inline]
    fn wrapping_shl_scalar(vector: Vec4A<i32>, rhs: u32) -> Vec4A<i32> {
        Vector(vector.0 << rhs)
    }

    #[inline]
    fn wrapping_shr(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0 >> rhs.0)
    }

    #[inline]
    fn wrapping_shr_scalar(vector: Vec4A<i32>, rhs: u32) -> Vec4A<i32> {
        Vector(vector.0 >> rhs)
    }

    #[inline]
    fn overflowing_add(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> (Vec4A<i32>, Mask4A<i32>) {
        let (result, overflow) = vector.0.overflowing_add(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_sub(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> (Vec4A<i32>, Mask4A<i32>) {
        let (result, overflow) = vector.0.overflowing_sub(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_mul(vector: Vec4A<i32>, rhs: Vec4A<i32>) -> (Vec4A<i32>, Mask4A<i32>) {
        let (result, overflow) = vector.0.overflowing_mul(rhs.0);
        (Vector(result), Mask(overflow))
    }
}

impl SignedVectorBackend<3, Aligned> for i32 {
    #[inline]
    fn wrapping_abs(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.abs())
    }

    #[inline]
    fn signum(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.signum())
    }

    #[inline]
    fn positive_mask(vector: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.is_positive())
    }

    #[inline]
    fn negative_mask(vector: Vec3A<i32>) -> Mask3A<i32> {
        Mask(vector.0.is_negative())
    }

    #[inline]
    fn saturating_neg(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_neg())
    }

    #[inline]
    fn saturating_abs(vector: Vec3A<i32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_abs())
    }

    #[inline]
    fn saturating_add_unsigned(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_add_unsigned(rhs.0))
    }

    #[inline]
    fn saturating_sub_unsigned(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> Vec3A<i32> {
        Vector(vector.0.saturating_sub_unsigned(rhs.0))
    }

    #[inline]
    fn overflowing_add_unsigned(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> (Vec3A<i32>, Mask3A<i32>) {
        let (result, overflow) = vector.0.overflowing_add_unsigned(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_sub_unsigned(vector: Vec3A<i32>, rhs: Vec3A<u32>) -> (Vec3A<i32>, Mask3A<i32>) {
        let (result, overflow) = vector.0.overflowing_sub_unsigned(rhs.0);
        (Vector(result), Mask(overflow))
    }
}

impl SignedVectorBackend<4, Aligned> for i32 {
    #[inline]
    fn wrapping_abs(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.abs())
    }

    #[inline]
    fn signum(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.signum())
    }

    #[inline]
    fn positive_mask(vector: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.is_positive())
    }

    #[inline]
    fn negative_mask(vector: Vec4A<i32>) -> Mask4A<i32> {
        Mask(vector.0.is_negative())
    }

    #[inline]
    fn saturating_neg(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_neg())
    }

    #[inline]
    fn saturating_abs(vector: Vec4A<i32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_abs())
    }

    #[inline]
    fn saturating_add_unsigned(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_add_unsigned(rhs.0))
    }

    #[inline]
    fn saturating_sub_unsigned(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> Vec4A<i32> {
        Vector(vector.0.saturating_sub_unsigned(rhs.0))
    }

    #[inline]
    fn overflowing_add_unsigned(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> (Vec4A<i32>, Mask4A<i32>) {
        let (result, overflow) = vector.0.overflowing_add_unsigned(rhs.0);
        (Vector(result), Mask(overflow))
    }

    #[inline]
    fn overflowing_sub_unsigned(vector: Vec4A<i32>, rhs: Vec4A<u32>) -> (Vec4A<i32>, Mask4A<i32>) {
        let (result, overflow) = vector.0.overflowing_sub_unsigned(rhs.0);
        (Vector(result), Mask(overflow))
    }
}
