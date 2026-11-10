#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

#[allow(unused_imports, reason = "rustc incorrectly thinks this is unused")]
use crate::utils::PrimitiveFloatUtils;
use crate::{
    Aligned, Mask, Mask3A, Mask4A, Rotor, Rotor3A, Vec3A, Vec4A, Vector,
    backend::{AffineBackend, FloatVectorBackend, MaskBackend, RotorBackend, VectorBackend},
    utils::safe_target_feature,
};

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<3, Aligned> for f32 {
    type Inner = __m128;

    safe_target_feature! {
        #[inline]
        fn eq_backend(vector: &Vec3A<f32>, other: &Vec3A<f32>) -> bool {
            _mm_movemask_ps(_mm_cmpeq_ps(vector.0, other.0)) as u32 & 0b111 == 0b111
        }

        #[inline]
        fn ne_backend(vector: &Vec3A<f32>, other: &Vec3A<f32>) -> bool {
            _mm_movemask_ps(_mm_cmpneq_ps(vector.0, other.0)) as u32 & 0b111 != 0
        }

        #[inline]
        fn neg_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(neg(vector.0))
        }

        #[inline]
        fn not_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_xor_ps(vector.0, _mm_set1_ps(f32::from_bits(!0))))
        }

        #[inline]
        fn add_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_add_ps(vector.0, rhs.0))
        }

        #[inline]
        fn sub_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_sub_ps(vector.0, rhs.0))
        }

        #[inline]
        fn mul_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_mul_ps(vector.0, rhs.0))
        }

        #[inline]
        fn div_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_div_ps(vector.0, rhs.0))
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
            Vector(_mm_and_ps(vector.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_or_ps(vector.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(vector: Vec3A<f32>, rhs: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_xor_ps(vector.0, rhs.0))
        }

        #[inline]
        fn element_sum_backend(vector: Vec3A<f32>) -> f32 {
            let vector = vector.0;
            // Add `-0.0` to retain the sign of the left operand. Adding `+0.0`
            // would incorrectly reset the sign when `z` is `-0.0`.
            let vector = _mm_add_ps(vector, _mm_shuffle_ps(vector, _mm_set1_ps(-0.0), 0b00_11_00_01));
            let vector = _mm_add_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_10));
            _mm_cvtss_f32(vector)
        }

        #[inline]
        fn element_product_backend(vector: Vec3A<f32>) -> f32 {
            let vector = vector.0;
            let vector = _mm_mul_ps(vector, _mm_shuffle_ps(vector, _mm_set1_ps(1.0), 0b00_11_00_01));
            let vector = _mm_mul_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_10));
            _mm_cvtss_f32(vector)
        }

        #[inline]
        fn eq_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmpeq_ps(vector.0, other.0))
        }

        #[inline]
        fn ne_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmpneq_ps(vector.0, other.0))
        }

        #[inline]
        fn lt_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmplt_ps(vector.0, other.0))
        }

        #[inline]
        fn gt_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmpgt_ps(vector.0, other.0))
        }

        #[inline]
        fn le_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmple_ps(vector.0, other.0))
        }

        #[inline]
        fn ge_mask_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Mask3A<f32> {
            Mask(_mm_cmpge_ps(vector.0, other.0))
        }
    }
}

// `Self::Inner` follows its requirements.
unsafe impl VectorBackend<4, Aligned> for f32 {
    type Inner = __m128;

    safe_target_feature! {
        #[inline]
        fn eq_backend(vector: &Vec4A<f32>, other: &Vec4A<f32>) -> bool {
            _mm_movemask_ps(_mm_cmpeq_ps(vector.0, other.0)) as u32 == 0xf
        }

        #[inline]
        fn ne_backend(vector: &Vec4A<f32>, other: &Vec4A<f32>) -> bool {
            _mm_movemask_ps(_mm_cmpneq_ps(vector.0, other.0)) as u32 != 0
        }

        #[inline]
        fn neg_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(neg(vector.0))
        }

        #[inline]
        fn not_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_xor_ps(vector.0, _mm_set1_ps(f32::from_bits(!0))))
        }

        #[inline]
        fn add_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_add_ps(vector.0, rhs.0))
        }

        #[inline]
        fn sub_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_sub_ps(vector.0, rhs.0))
        }

        #[inline]
        fn mul_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_mul_ps(vector.0, rhs.0))
        }

        #[inline]
        fn div_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_div_ps(vector.0, rhs.0))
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
            Vector(_mm_and_ps(vector.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_or_ps(vector.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(vector: Vec4A<f32>, rhs: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_xor_ps(vector.0, rhs.0))
        }

        #[cfg(not(target_feature = "ssse3"))]
        #[inline]
        fn element_sum_backend(vector: Vec4A<f32>) -> f32 {
            let vector = vector.0;
            let vector = _mm_add_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_11_00_01));
            let vector = _mm_add_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_10));
            _mm_cvtss_f32(vector)
        }

        #[cfg(target_feature = "ssse3")]
        #[inline]
        fn element_sum(vector: Vec4A<f32>) -> f32 {
            let reduce_2 = _mm_hadd_ps(vector.0, vector.0);
            let reduce_1 = _mm_hadd_ps(reduce_2, reduce_2);
            _mm_cvtss_f32(reduce_1)
        }

        #[inline]
        fn element_product_backend(vector: Vec4A<f32>) -> f32 {
            let vector = vector.0;
            let vector = _mm_mul_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_11_00_01));
            let vector = _mm_mul_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_10));
            _mm_cvtss_f32(vector)
        }

        #[inline]
        fn eq_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmpeq_ps(vector.0, other.0))
        }

        #[inline]
        fn ne_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmpneq_ps(vector.0, other.0))
        }

        #[inline]
        fn lt_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmplt_ps(vector.0, other.0))
        }

        #[inline]
        fn gt_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmpgt_ps(vector.0, other.0))
        }

        #[inline]
        fn le_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmple_ps(vector.0, other.0))
        }

        #[inline]
        fn ge_mask_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Mask4A<f32> {
            Mask(_mm_cmpge_ps(vector.0, other.0))
        }
    }
}

// SAFETY: The first `__m128` represents the matrix, the first two elements of
// the second `__m128` represent the vector, and the two remaining elements are
// padding. The padding satisfies the requirements of `Pod`. `Mat2A<f32>` is
// represented by `Vec4A<f32>` which is represented by `__m128`, so we have the
// same alignment.
unsafe impl AffineBackend<2, Aligned> for f32 {
    type Inner = [__m128; 2];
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
    type Inner = __m128;

    safe_target_feature! {
        #[inline]
        fn from_array_backend(array: [bool; 3]) -> Mask3A<f32> {
            Mask(_mm_castsi128_ps(_mm_set_epi32(
                -(array[2] as i32),
                -(array[2] as i32),
                -(array[1] as i32),
                -(array[0] as i32),
            )))
        }

        #[inline]
        fn splat_backend(value: bool) -> Mask3A<f32> {
            Mask(_mm_castsi128_ps(_mm_set1_epi32(-(value as i32))))
        }

        #[inline]
        fn to_array_backend(mask: Mask3A<f32>) -> [bool; 3] {
            let bits = _mm_movemask_ps(mask.0);
            [bits & 0x1 != 0, bits & 0x2 != 0, bits & 0x4 != 0]
        }

        #[inline]
        fn all_backend(mask: Mask3A<f32>) -> bool {
            _mm_movemask_ps(mask.0) & 0x7 == 0x7
        }

        #[inline]
        fn any_backend(mask: Mask3A<f32>) -> bool {
            _mm_movemask_ps(mask.0) & 0x7 != 0
        }

        #[inline]
        fn select_backend(mask: Mask3A<f32>, if_true: Vec3A<f32>, if_false: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_or_ps(
                _mm_andnot_ps(mask.0, if_false.0),
                _mm_and_ps(if_true.0, mask.0),
            ))
        }

        #[inline]
        fn get_backend(mask: Mask3A<f32>, index: usize) -> bool {
            match index {
                0 => _mm_movemask_ps(mask.0) & 0x1 != 0,
                1 => _mm_movemask_ps(mask.0) & 0x2 != 0,
                2 => _mm_movemask_ps(mask.0) & 0x4 != 0,
                _ => panic!("index out of bounds"),
            }
        }

        #[inline]
        fn set_backend(mask: &mut Mask3A<f32>, index: usize, value: bool) {
            if index < 3 {
                // SAFETY: `*mut __m128` is valid as `*mut i32` for 4 values. Adding
                // `index` is valid because it was just checked to be less then 3,
                // and the result is a pointer to a valid `i32`.
                let slot = unsafe {
                    core::ptr::from_mut::<__m128>(&mut mask.0)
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
        fn eq_backend(mask: &Mask3A<f32>, other: &Mask3A<f32>) -> bool {
            _mm_movemask_ps(mask.0) & 0x7 == _mm_movemask_ps(other.0) & 0x7
        }

        #[inline]
        fn ne_backend(mask: &Mask3A<f32>, other: &Mask3A<f32>) -> bool {
            !(mask == other)
        }

        #[inline]
        fn not_backend(mask: Mask3A<f32>) -> Mask3A<f32> {
            Mask(_mm_xor_ps(mask.0, _mm_set1_ps(f32::from_bits(!0))))
        }

        #[inline]
        fn bitand_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(_mm_and_ps(mask.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(_mm_or_ps(mask.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(mask: Mask3A<f32>, rhs: Mask3A<f32>) -> Mask3A<f32> {
            Mask(_mm_xor_ps(mask.0, rhs.0))
        }
    }
}

// `Self::Inner` follows its requirements.
unsafe impl MaskBackend<4, Aligned> for f32 {
    type Inner = __m128;

    safe_target_feature! {
        #[inline]
        fn from_array_backend(array: [bool; 4]) -> Mask4A<f32> {
            Mask(_mm_castsi128_ps(_mm_set_epi32(
                -(array[3] as i32),
                -(array[2] as i32),
                -(array[1] as i32),
                -(array[0] as i32),
            )))
        }

        #[inline]
        fn splat_backend(value: bool) -> Mask4A<f32> {
            Mask(_mm_castsi128_ps(_mm_set1_epi32(-(value as i32))))
        }

        #[inline]
        fn to_array_backend(mask: Mask4A<f32>) -> [bool; 4] {
            let bits = _mm_movemask_ps(mask.0);
            [
                bits & 0x1 != 0,
                bits & 0x2 != 0,
                bits & 0x4 != 0,
                bits & 0x8 != 0,
            ]
        }

        #[inline]
        fn all_backend(mask: Mask4A<f32>) -> bool {
            _mm_movemask_ps(mask.0) == 0xf
        }

        #[inline]
        fn any_backend(mask: Mask4A<f32>) -> bool {
            _mm_movemask_ps(mask.0) != 0
        }

        #[inline]
        fn select_backend(mask: Mask4A<f32>, if_true: Vec4A<f32>, if_false: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_or_ps(
                _mm_andnot_ps(mask.0, if_false.0),
                _mm_and_ps(if_true.0, mask.0),
            ))
        }

        #[inline]
        fn get_backend(mask: Mask4A<f32>, index: usize) -> bool {
            match index {
                0 => _mm_movemask_ps(mask.0) & 0x1 != 0,
                1 => _mm_movemask_ps(mask.0) & 0x2 != 0,
                2 => _mm_movemask_ps(mask.0) & 0x4 != 0,
                3 => _mm_movemask_ps(mask.0) & 0x8 != 0,
                _ => panic!("index out of bounds"),
            }
        }

        #[inline]
        fn set_backend(mask: &mut Mask4A<f32>, index: usize, value: bool) {
            if index < 4 {
                // SAFETY: `*mut __m128` is valid as `*mut i32` for 4 values. Adding
                // `index` is valid because it was just checked to be less then 4,
                // and the result is a pointer to a valid `i32`.
                let slot = unsafe {
                    core::ptr::from_mut::<__m128>(&mut mask.0)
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
        fn eq_backend(mask: &Mask4A<f32>, other: &Mask4A<f32>) -> bool {
            _mm_movemask_ps(mask.0) == _mm_movemask_ps(other.0)
        }

        #[inline]
        fn ne_backend(mask: &Mask4A<f32>, other: &Mask4A<f32>) -> bool {
            !(mask == other)
        }

        #[inline]
        fn not_backend(mask: Mask4A<f32>) -> Mask4A<f32> {
            Mask(_mm_xor_ps(mask.0, _mm_set1_ps(f32::from_bits(!0))))
        }

        #[inline]
        fn bitand_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(_mm_and_ps(mask.0, rhs.0))
        }

        #[inline]
        fn bitor_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(_mm_or_ps(mask.0, rhs.0))
        }

        #[inline]
        fn bitxor_backend(mask: Mask4A<f32>, rhs: Mask4A<f32>) -> Mask4A<f32> {
            Mask(_mm_xor_ps(mask.0, rhs.0))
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
            Vector(_mm_max_ps(vector.0, other.0))
        }

        #[inline]
        fn min_backend(vector: Vec3A<f32>, other: Vec3A<f32>) -> Vec3A<f32> {
            Vector(_mm_min_ps(vector.0, other.0))
        }

        #[inline]
        fn abs_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(abs(vector.0))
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
            let vector = vector.0;
            let vector = _mm_max_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_10_10));
            let vector = _mm_max_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_01));
            _mm_cvtss_f32(vector)
        }

        #[inline]
        fn min_element_backend(vector: Vec3A<f32>) -> f32 {
            let vector = vector.0;
            let vector = _mm_min_ps(vector, _mm_shuffle_ps(vector, vector, 0b01_01_10_10));
            let vector = _mm_min_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_01));
            _mm_cvtss_f32(vector)
        }

        #[inline(always)]
        fn floor_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(floor(vector.0))
        }

        #[inline(always)]
        fn ceil_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(ceil(vector.0))
        }

        #[inline(always)]
        fn round_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(round(vector.0))
        }

        #[inline(always)]
        fn trunc_backend(vector: Vec3A<f32>) -> Vec3A<f32> {
            Vector(trunc(vector.0))
        }

        #[inline(always)]
        fn mul_add_backend(vector: Vec3A<f32>, a: Vec3A<f32>, b: Vec3A<f32>) -> Vec3A<f32> {
            Vec3A::new(
                vector.x.mul_add(a.x, b.x),
                vector.y.mul_add(a.y, b.y),
                vector.z.mul_add(a.z, b.z),
            )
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
            Vector(_mm_sqrt_ps(vector.0))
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
            Vector(_mm_max_ps(vector.0, other.0))
        }

        #[inline]
        fn min_backend(vector: Vec4A<f32>, other: Vec4A<f32>) -> Vec4A<f32> {
            Vector(_mm_min_ps(vector.0, other.0))
        }

        #[inline]
        fn abs_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(abs(vector.0))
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
            let vector = vector.0;
            let vector = _mm_max_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_11_10));
            let vector = _mm_max_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_01));
            _mm_cvtss_f32(vector)
        }

        #[inline]
        fn min_element_backend(vector: Vec4A<f32>) -> f32 {
            let vector = vector.0;
            let vector = _mm_min_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_11_10));
            let vector = _mm_min_ps(vector, _mm_shuffle_ps(vector, vector, 0b00_00_00_01));
            _mm_cvtss_f32(vector)
        }

        #[inline(always)]
        fn floor_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(floor(vector.0))
        }

        #[inline(always)]
        fn ceil_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(ceil(vector.0))
        }

        #[inline(always)]
        fn round_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(round(vector.0))
        }

        #[inline(always)]
        fn trunc_backend(vector: Vec4A<f32>) -> Vec4A<f32> {
            Vector(trunc(vector.0))
        }

        #[inline(always)]
        fn mul_add_backend(vector: Vec4A<f32>, a: Vec4A<f32>, b: Vec4A<f32>) -> Vec4A<f32> {
            Vec4A::new(
                vector.x.mul_add(a.x, b.x),
                vector.y.mul_add(a.y, b.y),
                vector.z.mul_add(a.z, b.z),
                vector.w.mul_add(a.w, b.w),
            )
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
            Vector(_mm_sqrt_ps(vector.0))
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
    fn neg(vector: __m128) -> __m128 {
        _mm_xor_ps(vector, _mm_set1_ps(-0.0))
    }

    #[inline]
    fn rem(vector: __m128, rhs: __m128) -> __m128 {
        let result = _mm_sub_ps(vector, _mm_mul_ps(trunc(_mm_div_ps(vector, rhs)), rhs));

        let inf_mask = _mm_cmpeq_ps(abs(rhs), _mm_set1_ps(f32::INFINITY));
        let zero_mask = _mm_cmpeq_ps(rhs, _mm_set1_ps(0.0));
        let result = select(_mm_or_ps(inf_mask, _mm_set1_ps(-0.0)), vector, result);

        select(zero_mask, _mm_set1_ps(f32::NAN), result)
    }

    #[inline]
    fn nan_mask(vector: __m128) -> __m128 {
        _mm_cmpneq_ps(vector, vector)
    }

    #[inline]
    fn finite_mask(vector: __m128) -> __m128 {
        _mm_cmplt_ps(abs(vector), _mm_set1_ps(f32::INFINITY))
    }

    #[inline]
    fn sign_positive_mask(vector: __m128) -> __m128 {
        _mm_castsi128_ps(_mm_cmpeq_epi32(
            _mm_castps_si128(vector),
            _mm_castps_si128(abs(vector)),
        ))
    }

    #[inline]
    fn sign_negative_mask(vector: __m128) -> __m128 {
        _mm_castsi128_ps(_mm_cmpeq_epi32(
            _mm_castps_si128(vector),
            _mm_castps_si128(_mm_or_ps(_mm_set1_ps(-0.0), vector)),
        ))
    }

    #[inline]
    fn abs(vector: __m128) -> __m128 {
        _mm_and_ps(_mm_set1_ps(f32::from_bits(0x7fffffff)), vector)
    }

    #[inline]
    fn signum(vector: __m128) -> __m128 {
        let result = _mm_or_ps(_mm_set1_ps(1.0), _mm_and_ps(vector, _mm_set1_ps(-0.0)));
        let nan_mask = _mm_cmpneq_ps(vector, vector);

        select(nan_mask, vector, result)
    }

    #[inline]
    fn copysign(vector: __m128, sign: __m128) -> __m128 {
        select(_mm_set1_ps(-0.0), sign, vector)
    }

    #[inline]
    fn select(mask: __m128, if_true: __m128, if_false: __m128) -> __m128 {
        _mm_or_ps(_mm_and_ps(mask, if_true), _mm_andnot_ps(mask, if_false))
    }

    #[cfg(not(target_feature = "sse4.1"))]
    #[inline]
    fn floor(vector: __m128) -> __m128 {
        let trunc = _mm_cvtepi32_ps(_mm_cvttps_epi32(vector));
        let greater_mask = _mm_cmpgt_ps(trunc, vector);
        // 0 -> 0, 0xffffffff -> -1.0f
        let offset = _mm_cvtepi32_ps(_mm_castps_si128(greater_mask));
        let result = _mm_add_ps(trunc, offset);

        // Handle large values, inf, and NaN
        let bounds_mask = _mm_castsi128_ps(_mm_cmplt_epi32(
            _mm_castps_si128(abs(vector)),
            _mm_set1_epi32(8388608.0_f32.to_bits() as i32),
        ));

        select(abs(bounds_mask), result, vector)
    }

    #[cfg(target_feature = "sse4.1")]
    #[inline]
    fn floor(vector: __m128) -> __m128 {
        _mm_floor_ps(vector)
    }

    #[cfg(not(target_feature = "sse4.1"))]
    #[inline]
    fn ceil(vector: __m128) -> __m128 {
        let trunc = _mm_cvtepi32_ps(_mm_cvttps_epi32(vector));
        let less_mask = _mm_cmplt_ps(trunc, vector);
        // 0 -> 0, 0xffffffff -> -1.0f
        let neg_offset = _mm_cvtepi32_ps(_mm_castps_si128(less_mask));
        let result = _mm_sub_ps(trunc, neg_offset);

        // Handle large values, inf, and NaN
        let bounds_mask = _mm_castsi128_ps(_mm_cmplt_epi32(
            _mm_castps_si128(abs(vector)),
            _mm_set1_epi32(8388608.0_f32.to_bits() as i32),
        ));

        select(abs(bounds_mask), result, vector)
    }

    #[cfg(target_feature = "sse4.1")]
    #[inline]
    fn ceil(vector: __m128) -> __m128 {
        _mm_ceil_ps(vector)
    }

    #[cfg(not(target_feature = "sse4.1"))]
    #[inline]
    fn round(vector: __m128) -> __m128 {
        let vector_abs = abs(vector);
        let result_abs = _mm_cvtepi32_ps(_mm_cvttps_epi32(_mm_add_ps(vector_abs, _mm_set1_ps(0.5))));

        // The addition breaks for `0.5.next_down()` which incorrectly rounds to
        // `1.0`. This resets `result` to `0.0`.
        let result_abs = _mm_and_ps(
            result_abs,
            _mm_cmpneq_ps(vector_abs, _mm_set1_ps(0.5_f32.next_down())),
        );

        // Large value, infinity and NaN need special handling.
        let bounds_mask = _mm_castsi128_ps(_mm_cmplt_epi32(
            _mm_castps_si128(vector_abs),
            _mm_set1_epi32(8388608.0_f32.to_bits() as i32),
        ));

        // `abs` keeps the original sign.
        select(abs(bounds_mask), result_abs, vector)
    }

    #[cfg(target_feature = "sse4.1")]
    #[inline]
    fn round(vector: __m128) -> __m128 {
        let vector_abs = abs(vector);
        let result_abs = _mm_round_ps::<_MM_FROUND_TO_ZERO>(_mm_add_ps(vector_abs, _mm_set1_ps(0.5)));

        // The addition breaks for `0.5.next_down()` which incorrectly rounds to
        // `1.0`. This resets `result` to `0.0`.
        let result_abs = _mm_and_ps(
            result_abs,
            _mm_cmpneq_ps(vector_abs, _mm_set1_ps(0.5_f32.next_down())),
        );

        // Large value, infinity and NaN need special handling.
        let bounds_mask = _mm_castsi128_ps(_mm_cmplt_epi32(
            _mm_castps_si128(vector_abs),
            _mm_set1_epi32(8388608.0_f32.to_bits() as i32),
        ));

        // `abs` keeps the original sign.
        select(abs(bounds_mask), result_abs, vector)
    }

    #[cfg(not(target_feature = "sse4.1"))]
    #[inline]
    fn trunc(vector: __m128) -> __m128 {
        let result = _mm_cvtepi32_ps(_mm_cvttps_epi32(vector));

        // Large value, infinity, and NaN need special handling.
        let bounds_mask = _mm_castsi128_ps(_mm_cmplt_epi32(
            _mm_castps_si128(abs(vector)),
            _mm_set1_epi32(8388608.0_f32.to_bits() as i32),
        ));

        select(abs(bounds_mask), result, vector)
    }

    #[cfg(target_feature = "sse4.1")]
    #[inline]
    fn trunc(vector: __m128) -> __m128 {
        _mm_round_ps::<_MM_FROUND_TO_ZERO>(vector)
    }
}
