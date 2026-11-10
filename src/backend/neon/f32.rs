use core::{arch::aarch64::*, mem::transmute};

#[allow(unused_imports, reason = "rustc incorrectly thinks this is unused")]
use crate::utils::PrimitiveFloatUtils;
use crate::{
    Aligned, Mask, Mask3A, Mask4A, Rotor, Rotor3A, Vec3A, Vec4A, Vector,
    backend::{AffineBackend, FloatVectorBackend, MaskBackend, RotorBackend, VectorBackend},
    utils::{Repr4, safe_target_feature},
};

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<3, Aligned> for f32 {
    type Inner = float32x4_t;

    safe_target_feature! {
        #[inline]
        fn eq_backend(vector: &Vec3A<f32>, other: &Vec3A<f32>) -> bool {
            vector.eq_mask(*other).all()
        }

        #[inline]
        fn ne_backend(vector: &Vec3A<f32>, other: &Vec3A<f32>) -> bool {
            !(vector == other)
        }

        #[inline]
        fn neg_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vnegq_f32(vector.0))
        }

        #[inline]
        fn not_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vreinterpretq_f32_u32(vmvnq_u32(vreinterpretq_u32_f32(vector.0))))
        }

        #[inline]
        fn add_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vaddq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn sub_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vsubq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn mul_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vmulq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn div_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vdivq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn rem_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(rem(vector.0, rhs.0))
        }

        #[inline]
        fn shl_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::<f32>::from_bits(vector.to_bits() << rhs.to_bits())
        }

        #[inline]
        fn shr_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::<f32>::from_bits(vector.to_bits() >> rhs.to_bits())
        }

        #[inline]
        fn bitand_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vreinterpretq_f32_u32(vandq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn bitor_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vreinterpretq_f32_u32(vorrq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn bitxor_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vreinterpretq_f32_u32(veorq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn element_sum_backend(vector: Vec3A<f32>) -> f32 {
            // Add `-0.0` to retain the sign of the left operand. Adding `+0.0`
            // would incorrectly reset the sign when `z` is `-0.0`.
            vaddvq_f32(vsetq_lane_f32(-0.0, vector.0, 3))
        }

        #[inline]
        fn element_product_backend(vector: Vec3A<f32>) -> f32 {
            vector.x * vector.y * vector.z
        }

        #[inline]
        fn eq_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(vceqq_f32(vector.0, other.0))
        }

        #[inline]
        fn ne_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            !vector.eq_mask(other)
        }

        #[inline]
        fn lt_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(vcltq_f32(vector.0, other.0))
        }

        #[inline]
        fn gt_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(vcgtq_f32(vector.0, other.0))
        }

        #[inline]
        fn le_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(vcleq_f32(vector.0, other.0))
        }

        #[inline]
        fn ge_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(vcgeq_f32(vector.0, other.0))
        }
    }
}

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<4, Aligned> for f32 {
    type Inner = float32x4_t;

    safe_target_feature! {
        #[inline]
        fn eq_backend(vector: &Vec4A<f32>, other: &Vec4A<f32>) -> bool {
            vector.eq_mask(*other).all()
        }

        #[inline]
        fn ne_backend(vector: &Vec4A<f32>, other: &Vec4A<f32>) -> bool {
            vector.ne_mask(*other).any()
        }

        #[inline]
        fn neg_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vnegq_f32(vector.0))
        }

        #[inline]
        fn not_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vreinterpretq_f32_u32(vmvnq_u32(vreinterpretq_u32_f32(vector.0))))
        }

        #[inline]
        fn add_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vaddq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn sub_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vsubq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn mul_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vmulq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn div_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vdivq_f32(vector.0, rhs.0))
        }

        #[inline]
        fn rem_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(rem(vector.0, rhs.0))
        }

        #[inline]
        fn shl_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::<f32>::from_bits(vector.to_bits() << rhs.to_bits())
        }

        #[inline]
        fn shr_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::<f32>::from_bits(vector.to_bits() >> rhs.to_bits())
        }

        #[inline]
        fn bitand_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vreinterpretq_f32_u32(vandq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn bitor_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vreinterpretq_f32_u32(vorrq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn bitxor_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vreinterpretq_f32_u32(veorq_u32(
                vreinterpretq_u32_f32(vector.0),
                vreinterpretq_u32_f32(rhs.0))),
            )
        }

        #[inline]
        fn element_sum_backend(vector: Vec4A<f32>) -> f32 {
            // (a + b) + (c + d)
            vaddv_f32(vpadd_f32(vget_low_f32(vector.0), vget_high_f32(vector.0)))
        }

        #[inline]
        fn element_product_backend(vector: Vec4A<f32>) -> f32 {
            let bcda = vextq_f32::<1>(vector.0, vector.0);
            let temp = vmulq_f32(vector.0, bcda);
            vgetq_lane_f32::<0>(temp) * vgetq_lane_f32::<2>(temp)
        }

        #[inline]
        fn eq_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(vceqq_f32(vector.0, other.0))
        }

        #[inline]
        fn ne_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            !vector.eq_mask(other)
        }

        #[inline]
        fn lt_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(vcltq_f32(vector.0, other.0))
        }

        #[inline]
        fn gt_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(vcgtq_f32(vector.0, other.0))
        }

        #[inline]
        fn le_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(vcleq_f32(vector.0, other.0))
        }

        #[inline]
        fn ge_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(vcgeq_f32(vector.0, other.0))
        }
    }
}

// SAFETY: The first `float32x4_t` represents the matrix, the first two elements
// of the second `float32x4_t` represent the vector, and the two remaining
// elements are padding. The padding satisfies the requirements of `Pod`.
// `Mat2A<f32>` is represented by `Vec4A<f32>` which is represented by
// `float32x4_t`, so we have the same alignment.
unsafe impl AffineBackend<2, Aligned> for f32 {
    type Inner = [float32x4_t; 2];
}

impl RotorBackend<3, Aligned> for f32 {
    #[inline]
    fn conjugate_backend(rotor: Rotor3A<f32>) -> Rotor3A<f32> {
        const SIGNS: Vec4A<u32> = Vec4A::<f32>::new(-0.0, -0.0, -0.0, 0.0).to_bits();

        Rotor3A::from_vector(Vec4A::<f32>::from_bits(rotor.0.to_bits() ^ SIGNS))
    }

    #[inline]
    fn mul_backend(rotor: Rotor3A<f32>, rhs: Rotor3A<f32>) -> Rotor3A<f32> {
        const PNPN: Vec4A<f32> = Vec4A::new(0.0, -0.0, 0.0, -0.0);
        const PPNN: Vec4A<f32> = Vec4A::new(0.0, 0.0, -0.0, -0.0);
        const NPPN: Vec4A<f32> = Vec4A::new(-0.0, 0.0, 0.0, -0.0);

        Rotor(
            rotor.0 * rhs.0.wwww()
                + Vec4A::<f32>::from_bits(
                    PNPN.to_bits() ^ (rotor.0.wzyx() * rhs.0.xxxx()).to_bits(),
                )
                + Vec4A::<f32>::from_bits(
                    PPNN.to_bits() ^ (rotor.0.zwxy() * rhs.0.yyyy()).to_bits(),
                )
                + Vec4A::<f32>::from_bits(
                    NPPN.to_bits() ^ (rotor.0.yxwz() * rhs.0.zzzz()).to_bits(),
                ),
        )
    }
}

// `Self::Inner` follows its requirements.
unsafe impl MaskBackend<3, Aligned> for f32 {
    type Inner = uint32x4_t;

    safe_target_feature! {
        #[inline]
        fn from_array_backend(array: [bool; 3]) -> Mask3A<f32> {
            // SAFETY: Both types accept all bit-patterns.
            Mask(unsafe {
                transmute::<Repr4<i32>, uint32x4_t>(Repr4(
                    -(array[0] as i32),
                    -(array[1] as i32),
                    -(array[2] as i32),
                    -(array[2] as i32),
                ))
            })
        }

        #[inline]
        fn splat_backend(value: bool) -> Mask3A<f32> {
            Mask(vdupq_n_u32(-(value as i32) as u32))
        }

        #[inline]
        fn to_array_backend(mask: Mask3A<f32>) -> [bool; 3] {
            [
                vgetq_lane_u32::<0>(mask.0) != 0,
                vgetq_lane_u32::<1>(mask.0) != 0,
                vgetq_lane_u32::<2>(mask.0) != 0,
            ]
        }

        #[inline]
        fn all_backend(mask: Mask3A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0]) };

            let masked = vandq_u32(mask.0, MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask == 0b111
        }

        #[inline]
        fn any_backend(mask: Mask3A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0]) };

            let masked = vandq_u32(mask.0, MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask != 0
        }

        #[inline]
        fn select_backend(mask: Mask3A<f32>, if_true: Vec3A<f32>, if_false: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vbslq_f32(mask.0, if_true.0, if_false.0))
        }

        #[inline]
        fn get_backend(mask: Mask3A<f32>, index: usize) -> bool {
            match index {
                0 => vgetq_lane_u32::<0>(mask.0) != 0,
                1 => vgetq_lane_u32::<1>(mask.0) != 0,
                2 => vgetq_lane_u32::<2>(mask.0) != 0,
                _ => panic!("index out of bounds"),
            }
        }

        #[inline]
        fn set_backend(mask: &mut Mask3A<f32>, index: usize, value: bool) {
            let value = -(value as i32) as u32;
            mask.0 = match index {
                0 => vsetq_lane_u32::<0>(value, mask.0),
                1 => vsetq_lane_u32::<1>(value, mask.0),
                2 => vsetq_lane_u32::<2>(value, mask.0),
                _ => panic!("index out of bounds"),
            };
        }

        #[inline]
        fn eq_backend(mask: &Mask3A<f32>, other: &Mask3A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b001, 0b010, 0b100, 0]) };

            let masked = vandq_u32(vceqq_u32(mask.0, other.0), MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask == 0b111
        }

        #[inline]
        fn ne_backend(mask: &Mask3A<f32>, other: &Mask3A<f32>) -> bool {
            !(mask == other)
        }

        #[inline]
        fn not_backend(mask: Mask3A<f32>) -> Mask3A<f32> {
            Mask(vmvnq_u32(mask.0))
        }

        #[inline]
        fn bitand_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(vandq_u32(mask.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(vorrq_u32(mask.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(veorq_u32(mask.0, rhs.0))
        }
    }
}

// `Self::Inner` follows its requirements.
unsafe impl MaskBackend<4, Aligned> for f32 {
    type Inner = uint32x4_t;

    safe_target_feature! {
        #[inline]
        fn from_array_backend(array: [bool; 4]) -> Mask4A<f32> {
            // SAFETY: Both types accept all bit-patterns.
            Mask(unsafe {
                transmute::<Repr4<i32>, uint32x4_t>(Repr4(
                    -(array[0] as i32),
                    -(array[1] as i32),
                    -(array[2] as i32),
                    -(array[3] as i32),
                ))
            })
        }

        #[inline]
        fn splat_backend(value: bool) -> Mask4A<f32> {
            Mask(vdupq_n_u32(-(value as i32) as u32))
        }

        #[inline]
        fn to_array_backend(mask: Mask4A<f32>) -> [bool; 4] {
            [
                vgetq_lane_u32::<0>(mask.0) != 0,
                vgetq_lane_u32::<1>(mask.0) != 0,
                vgetq_lane_u32::<2>(mask.0) != 0,
                vgetq_lane_u32::<3>(mask.0) != 0,
            ]
        }

        #[inline]
        fn all_backend(mask: Mask4A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b0001, 0b0010, 0b0100, 0b1000]) };

            let masked = vandq_u32(mask.0, MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask == 0b1111
        }

        #[inline]
        fn any_backend(mask: Mask4A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b0001, 0b0010, 0b0100, 0b1000]) };

            let masked = vandq_u32(mask.0, MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask != 0
        }

        #[inline]
        fn select_backend(mask: Mask4A<f32>, if_true: Vec4A<f32>, if_false: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vbslq_f32(mask.0, if_true.0, if_false.0))
        }

        #[inline]
        fn get_backend(mask: Mask4A<f32>, index: usize) -> bool {
            match index {
                0 => vgetq_lane_u32::<0>(mask.0) != 0,
                1 => vgetq_lane_u32::<1>(mask.0) != 0,
                2 => vgetq_lane_u32::<2>(mask.0) != 0,
                3 => vgetq_lane_u32::<3>(mask.0) != 0,
                _ => panic!("index out of bounds"),
            }
        }

        #[inline]
        fn set_backend(mask: &mut Mask4A<f32>, index: usize, value: bool) {
            let value = -(value as i32) as u32;
            mask.0 = match index {
                0 => vsetq_lane_u32::<0>(value, mask.0),
                1 => vsetq_lane_u32::<1>(value, mask.0),
                2 => vsetq_lane_u32::<2>(value, mask.0),
                3 => vsetq_lane_u32::<3>(value, mask.0),
                _ => panic!("index out of bounds"),
            };
        }

        #[inline]
        fn eq_backend(mask: &Mask4A<f32>, other: &Mask4A<f32>) -> bool {
            // SAFETY: Both types accept all bit-patterns.
            const MASK: uint32x4_t = unsafe { transmute::<[u32; 4], uint32x4_t>([0b0001, 0b0010, 0b0100, 0b1000]) };

            let masked = vandq_u32(vceqq_u32(mask.0, other.0), MASK);
            let reduce_2 = vorr_u32(vget_low_u32(masked), vget_high_u32(masked));
            let bitmask = vget_lane_u32::<0>(reduce_2) | vget_lane_u32::<1>(reduce_2);

            bitmask == 0b1111
        }

        #[inline]
        fn ne_backend(mask: &Mask4A<f32>, other: &Mask4A<f32>) -> bool {
            !(mask == other)
        }

        #[inline]
        fn not_backend(mask: Mask4A<f32>) -> Mask4A<f32> {
            Mask(vmvnq_u32(mask.0))
        }

        #[inline]
        fn bitand_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(vandq_u32(mask.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(vorrq_u32(mask.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(veorq_u32(mask.0, rhs.0))
        }
    }
}

impl FloatVectorBackend<3, Aligned> for f32 {
    safe_target_feature! {
        #[inline]
        fn nan_mask_backend(vector: Vec3A<f32>) -> Mask3A<f32> {
            Mask(nan_mask(vector.0))
        }

        #[inline]
        fn finite_mask_backend(vector: Vec3A<f32>) -> Mask3A<f32> {
            Mask(finite_mask(vector.0))
        }

        #[inline]
        fn sign_positive_mask_backend(vector: Vec3A<f32>) -> Mask3A<f32> {
            Mask(sign_positive_mask(vector.0))
        }

        #[inline]
        fn sign_negative_mask_backend(vector: Vec3A<f32>) -> Mask3A<f32> {
            Mask(sign_negative_mask(vector.0))
        }

        #[inline]
        fn max_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vmaxq_f32(vector.0, other.0))
        }

        #[inline]
        fn min_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vminq_f32(vector.0, other.0))
        }

        #[inline]
        fn abs_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vabsq_f32(vector.0))
        }

        #[inline]
        fn signum_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(signum(vector.0))
        }

        #[inline]
        fn copysign_backend(vector: Vec3A<f32>, sign: Vec3A<f32>) -> Vec3A<f32> {
            Vector(copysign(vector.0, sign.0))
        }

        #[inline]
        fn max_element_backend(vector: Vec3A<f32>) -> f32 {
            vmaxvq_f32(vsetq_lane_f32::<3>(f32::NEG_INFINITY, vector.0))
        }

        #[inline]
        fn min_element_backend(vector: Vec3A<f32>) -> f32 {
            vminvq_f32(vsetq_lane_f32::<3>(f32::INFINITY, vector.0))
        }

        #[inline(always)]
        fn floor_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vrndmq_f32(vector.0))
        }

        #[inline(always)]
        fn ceil_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vrndpq_f32(vector.0))
        }

        #[inline(always)]
        fn round_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vrndaq_f32(vector.0))
        }

        #[inline(always)]
        fn trunc_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vrndq_f32(vector.0))
        }

        #[inline(always)]
        fn mul_add_backend(vector: Vec3A<f32>, a: Vec3A<f32>, b: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vfmaq_f32(b.0, vector.0, a.0))
        }

        #[inline(always)]
        fn div_euclid_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(
                vector.x.div_euclid(rhs.x),
                vector.y.div_euclid(rhs.y),
                vector.z.div_euclid(rhs.z),
            )
        }

        #[inline(always)]
        fn rem_euclid_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(
                vector.x.rem_euclid(rhs.x),
                vector.y.rem_euclid(rhs.y),
                vector.z.rem_euclid(rhs.z),
            )
        }

        #[inline(always)]
        fn powf_backend(vector: Vec3A<f32>, n: f32) -> Vec3A<f32> {
            Vec3A::new(vector.x.powf(n), vector.y.powf(n), vector.z.powf(n))
        }

        #[inline(always)]
        fn sqrt_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(vsqrtq_f32(vector.0))
        }

        #[inline(always)]
        fn exp_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.exp(), vector.y.exp(), vector.z.exp())
        }

        #[inline(always)]
        fn exp2_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.exp2(), vector.y.exp2(), vector.z.exp2())
        }

        #[inline(always)]
        fn ln_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.ln(), vector.y.ln(), vector.z.ln())
        }

        #[inline(always)]
        fn log2_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.log2(), vector.y.log2(), vector.z.log2())
        }

        #[inline(always)]
        fn sin_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.sin(), vector.y.sin(), vector.z.sin())
        }

        #[inline(always)]
        fn cos_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.cos(), vector.y.cos(), vector.z.cos())
        }

        #[inline(always)]
        fn tan_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.tan(), vector.y.tan(), vector.z.tan())
        }

        #[inline(always)]
        fn asin_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.asin(), vector.y.asin(), vector.z.asin())
        }

        #[inline(always)]
        fn acos_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.acos(), vector.y.acos(), vector.z.acos())
        }

        #[inline(always)]
        fn atan_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(vector.x.atan(), vector.y.atan(), vector.z.atan())
        }

        #[inline(always)]
        fn sin_cos_backend(vector: Vec3A<f32>) -> (Vec3A<f32>, Vec3A<f32>) {
            let x_sin_cos = vector.x.sin_cos();
            let y_sin_cos = vector.y.sin_cos();
            let z_sin_cos = vector.z.sin_cos();
            (
                Vec3A::new(x_sin_cos.0, y_sin_cos.0, z_sin_cos.0),
                Vec3A::new(x_sin_cos.1, y_sin_cos.1, z_sin_cos.1),
            )
        }
    }
}

impl FloatVectorBackend<4, Aligned> for f32 {
    safe_target_feature! {
        #[inline]
        fn nan_mask_backend(vector: Vec4A<f32>) -> Mask4A<f32> {
            Mask(nan_mask(vector.0))
        }

        #[inline]
        fn finite_mask_backend(vector: Vec4A<f32>) -> Mask4A<f32> {
            Mask(finite_mask(vector.0))
        }

        #[inline]
        fn sign_positive_mask_backend(vector: Vec4A<f32>) -> Mask4A<f32> {
            Mask(sign_positive_mask(vector.0))
        }

        #[inline]
        fn sign_negative_mask_backend(vector: Vec4A<f32>) -> Mask4A<f32> {
            Mask(sign_negative_mask(vector.0))
        }

        #[inline]
        fn max_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vmaxq_f32(vector.0, other.0))
        }

        #[inline]
        fn min_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vminq_f32(vector.0, other.0))
        }

        #[inline]
        fn abs_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vabsq_f32(vector.0))
        }

        #[inline]
        fn signum_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(signum(vector.0))
        }

        #[inline]
        fn copysign_backend(vector: Vec4A<f32>, sign: Vec4A<f32>) -> Vec4A<f32> {
            Vector(copysign(vector.0, sign.0))
        }

        #[inline]
        fn max_element_backend(vector: Vec4A<f32>) -> f32 {
            vmaxvq_f32(vector.0)
        }

        #[inline]
        fn min_element_backend(vector: Vec4A<f32>) -> f32 {
            vminvq_f32(vector.0)
        }

        #[inline(always)]
        fn floor_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vrndmq_f32(vector.0))
        }

        #[inline(always)]
        fn ceil_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vrndpq_f32(vector.0))
        }

        #[inline(always)]
        fn round_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vrndaq_f32(vector.0))
        }

        #[inline(always)]
        fn trunc_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vrndq_f32(vector.0))
        }

        #[inline(always)]
        fn mul_add_backend(vector: Vec4A<f32>, a: Vec4A<f32>, b: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vfmaq_f32(b.0, vector.0, a.0))
        }

        #[inline(always)]
        fn div_euclid_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(
                vector.x.div_euclid(rhs.x),
                vector.y.div_euclid(rhs.y),
                vector.z.div_euclid(rhs.z),
                vector.w.div_euclid(rhs.w),
            )
        }

        #[inline(always)]
        fn rem_euclid_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(
                vector.x.rem_euclid(rhs.x),
                vector.y.rem_euclid(rhs.y),
                vector.z.rem_euclid(rhs.z),
                vector.w.rem_euclid(rhs.w),
            )
        }

        #[inline(always)]
        fn powf_backend(vector: Vec4A<f32>, n: f32) -> Vec4A<f32> {
            Vec4A::new(vector.x.powf(n), vector.y.powf(n), vector.z.powf(n), vector.w.powf(n))
        }

        #[inline(always)]
        fn sqrt_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(vsqrtq_f32(vector.0))
        }

        #[inline(always)]
        fn exp_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.exp(), vector.y.exp(), vector.z.exp(), vector.w.exp())
        }

        #[inline(always)]
        fn exp2_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.exp2(), vector.y.exp2(), vector.z.exp2(), vector.w.exp2())
        }

        #[inline(always)]
        fn ln_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.ln(), vector.y.ln(), vector.z.ln(), vector.w.ln())
        }

        #[inline(always)]
        fn log2_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.log2(), vector.y.log2(), vector.z.log2(), vector.w.log2())
        }

        #[inline(always)]
        fn sin_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.sin(), vector.y.sin(), vector.z.sin(), vector.w.sin())
        }

        #[inline(always)]
        fn cos_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.cos(), vector.y.cos(), vector.z.cos(), vector.w.cos())
        }

        #[inline(always)]
        fn tan_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.tan(), vector.y.tan(), vector.z.tan(), vector.w.tan())
        }

        #[inline(always)]
        fn asin_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.asin(), vector.y.asin(), vector.z.asin(), vector.w.asin())
        }

        #[inline(always)]
        fn acos_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.acos(), vector.y.acos(), vector.z.acos(), vector.w.acos())
        }

        #[inline(always)]
        fn atan_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(vector.x.atan(), vector.y.atan(), vector.z.atan(), vector.w.atan())
        }

        #[inline(always)]
        fn sin_cos_backend(vector: Vec4A<f32>) -> (Vec4A<f32>, Vec4A<f32>) {
            let x_sin_cos = vector.x.sin_cos();
            let y_sin_cos = vector.y.sin_cos();
            let z_sin_cos = vector.z.sin_cos();
            let w_sin_cos = vector.w.sin_cos();
            (
                Vec4A::new(x_sin_cos.0, y_sin_cos.0, z_sin_cos.0, w_sin_cos.0),
                Vec4A::new(x_sin_cos.1, y_sin_cos.1, z_sin_cos.1, w_sin_cos.1),
            )
        }
    }
}

safe_target_feature! {
    #[inline]
    fn rem(vector: float32x4_t, rhs: float32x4_t) -> float32x4_t {
        let result = vsubq_f32(vector, vmulq_f32(vrndq_f32(vdivq_f32(vector, rhs)), rhs));

        let inf_mask = vceqq_f32(vabsq_f32(rhs), vdupq_n_f32(f32::INFINITY));
        let zero_mask = vceqq_f32(rhs, vdupq_n_f32(0.0));
        let result = vbslq_f32(
            vreinterpretq_u32_f32(vnegq_f32(vreinterpretq_f32_u32(inf_mask))),
            vector,
            result,
        );

        vbslq_f32(zero_mask, vdupq_n_f32(f32::NAN), result)
    }

    #[inline]
    fn nan_mask(vector: float32x4_t) -> uint32x4_t {
        vmvnq_u32(vceqq_f32(vector, vector))
    }

    #[inline]
    fn finite_mask(vector: float32x4_t) -> uint32x4_t {
        vcltq_f32(vabsq_f32(vector), vdupq_n_f32(f32::INFINITY))
    }

    #[inline]
    fn sign_positive_mask(vector: float32x4_t) -> uint32x4_t {
        vceqq_u32(
            vreinterpretq_u32_f32(vector),
            vreinterpretq_u32_f32(vabsq_f32(vector)),
        )
    }

    #[inline]
    fn sign_negative_mask(vector: float32x4_t) -> uint32x4_t {
        vmvnq_u32(vceqq_u32(
            vreinterpretq_u32_f32(vector),
            vreinterpretq_u32_f32(vabsq_f32(vector)),
        ))
    }

    #[inline]
    fn signum(vector: float32x4_t) -> float32x4_t {
        vreinterpretq_f32_u32(vorrq_u32(
            vorrq_u32(vdupq_n_u32(1f32.to_bits()), nan_mask(vector)),
            vandq_u32(vreinterpretq_u32_f32(vector), vdupq_n_u32((-0.0f32).to_bits())),
        ))
    }

    #[inline]
    fn copysign(vector: float32x4_t, sign: float32x4_t) -> float32x4_t {
        vbslq_f32(vdupq_n_u32((-0.0f32).to_bits()), sign, vector)
    }
}
