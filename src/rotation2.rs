use core::{
    fmt::Debug,
    hash::Hash,
    ops::{Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::{
    Aligned, Alignment, Element, One, Unaligned, Vector, Zero,
    utils::{transmute_mut, transmute_ref},
};

// These submodules have empty lines between them so that rustfmt does not
// incorrectly reorder them. The order is important since it impacts the order
// of `impl` blocks in rustdoc's output.
//
// The contents of the `generic` submodule *would* be simply put in this root
// module, but due to a rustdoc bug, that would cause functionality generic over
// `T` to be shown after all submodule functionality.

mod generic;

mod float;

#[cfg(feature = "wide")]
mod wide;

#[cfg(feature = "wide")]
mod wide_float;

/// A 2D rotation represented by a normalized complex number.
///
/// Use `vector * rotation` to transform vectors.
///
/// # Type aliases
///
/// - [`Rot2<T>`] for [`Rotation2<T, Unaligned>`]
/// - [`Rot2A<T>`] for [`Rotation2<T, Aligned>`]
///
/// # Fields
///
/// - `cos: T` The cosine of the angle.
/// - `sin: T` The sine of the angle rotating `+X` to `+Y`.
///
/// Fields are exposed by implementing [`Deref`] and [`DerefMut`].
///
/// # Memory layout
///
/// [`Rotation2<T, A>`] is a transparent wrapper around [`Vector<2, T, A>`].
#[repr(transparent)]
pub struct Rotation2<T, A: Alignment>(pub(crate) Vector<2, T, A>)
where
    T: Element;

/// A 2D rotation represented by a normalized complex number.
///
/// Use `vector * rotation` to transform vectors.
///
/// # Fields
///
/// - `cos: T` The cosine of the angle.
/// - `sin: T` The sine of the angle rotating `+X` to `+Y`.
///
/// Fields are exposed by implementing [`Deref`] and [`DerefMut`].
pub type Rot2<T> = Rotation2<T, Unaligned>;

/// A 2D rotation represented by a normalized complex number.
///
/// Use `vector * rotation` to transform vectors.
///
/// # Fields
///
/// - `cos: T` The cosine of the angle.
/// - `sin: T` The sine of the angle rotating `+X` to `+Y`.
///
/// Fields are exposed by implementing [`Deref`] and [`DerefMut`].
///
/// # SIMD storage
///
/// [`Rot2A<T>`] is a SIMD-backed type (see the
/// [crate-level documentation](crate#simd)). Currently, it does not use
/// specialized storage for any `T` type; it always uses the fallback storage
/// `[T; 2]`. This could change in the future.
pub type Rot2A<T> = Rotation2<T, Aligned>;

impl<T, A: Alignment> Clone for Rotation2<T, A>
where
    T: Element,
{
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, A: Alignment> Copy for Rotation2<T, A> where T: Element {}

#[doc(hidden)]
#[repr(C)]
pub struct Rot2Fields<T> {
    /// The cosine of the angle.
    pub cos: T,
    /// The sine of the angle rotating `+X` to `+Y`.
    pub sin: T,
}

impl<T, A: Alignment> Deref for Rotation2<T, A>
where
    T: Element,
{
    type Target = Rot2Fields<T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        // SAFETY: `Rotation2<T, A>` is guaranteed to begin with 2 consecutive
        // values of `T`, and so begin with `Rot2Fields<T>`.
        unsafe { transmute_ref::<Rotation2<T, A>, Rot2Fields<T>>(self) }
    }
}

impl<T, A: Alignment> DerefMut for Rotation2<T, A>
where
    T: Element,
{
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: `Rotation2<T, A>` is guaranteed to begin with 2 consecutive
        // values of `T`, and so begin with `Rot2Fields<T>`.
        unsafe { transmute_mut::<Rotation2<T, A>, Rot2Fields<T>>(self) }
    }
}

impl<T, A: Alignment> Debug for Rotation2<T, A>
where
    T: Element + Debug,
{
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Rot2")
            .field("cos", &self.cos)
            .field("sin", &self.sin)
            .finish()
    }
}

impl<T, A: Alignment> PartialEq for Rotation2<T, A>
where
    T: Element + PartialEq,
{
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    #[expect(clippy::partialeq_ne_impl)]
    #[inline]
    fn ne(&self, other: &Self) -> bool {
        self.0 != other.0
    }
}

impl<T, A: Alignment> Eq for Rotation2<T, A> where T: Element + Eq {}

impl<T, A: Alignment> Hash for Rotation2<T, A>
where
    T: Element + Hash,
{
    #[inline]
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<T, A: Alignment> Default for Rotation2<T, A>
where
    T: Element + Zero + One,
{
    /// Returns [`IDENTITY`].
    ///
    /// [`IDENTITY`]: Self::IDENTITY
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

macro_rules! impl_neg {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Neg for Rotation2<T, A>
        where
            T: Element + Neg<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn neg(self) -> Self::Output {
                Self(-self.0)
            }
        }

        impl<T, A: Alignment> Neg for &Rotation2<T, A>
        where
            T: Element + Neg<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn neg(self) -> Self::Output {
                Rotation2(-self.0)
            }
        }
    };
}
impl_neg!(
    /// Negates the elements of a complex number, offsetting the rotation by 180
    /// degrees.
);

macro_rules! impl_add {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Add for Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add(self, rhs: Self) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }

        impl<T, A: Alignment> Add<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add(self, rhs: &Rotation2<T, A>) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }

        impl<T, A: Alignment> Add<Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add(self, rhs: Rotation2<T, A>) -> Self::Output {
                Rotation2(self.0 + rhs.0)
            }
        }

        impl<T, A: Alignment> Add<&Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add(self, rhs: &Rotation2<T, A>) -> Self::Output {
                Rotation2(self.0 + rhs.0)
            }
        }

        impl<T, A: Alignment> AddAssign for Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add_assign(&mut self, rhs: Self) {
                *self = Self(self.0 + rhs.0);
            }
        }

        impl<T, A: Alignment> AddAssign<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Add<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn add_assign(&mut self, rhs: &Rotation2<T, A>) {
                *self = Self(self.0 + rhs.0);
            }
        }
    };
}
impl_add!(
    /// Adds the elements of two complex numbers.
    ///
    /// This usually does not result in a valid rotation. Only use this if you
    /// know what you are doing!
);

macro_rules! impl_sub {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Sub for Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub(self, rhs: Self) -> Self::Output {
                Self(self.0 - rhs.0)
            }
        }

        impl<T, A: Alignment> Sub<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub(self, rhs: &Rotation2<T, A>) -> Self::Output {
                Self(self.0 - rhs.0)
            }
        }

        impl<T, A: Alignment> Sub<Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub(self, rhs: Rotation2<T, A>) -> Self::Output {
                Rotation2(self.0 - rhs.0)
            }
        }

        impl<T, A: Alignment> Sub<&Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub(self, rhs: &Rotation2<T, A>) -> Self::Output {
                Rotation2(self.0 - rhs.0)
            }
        }

        impl<T, A: Alignment> SubAssign for Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub_assign(&mut self, rhs: Self) {
                *self = Self(self.0 - rhs.0);
            }
        }

        impl<T, A: Alignment> SubAssign<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Sub<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn sub_assign(&mut self, rhs: &Rotation2<T, A>) {
                *self = Self(self.0 - rhs.0);
            }
        }
    };
}
impl_sub!(
    /// Subtracts the elements of two complex numbers.
    ///
    /// This usually does not result in a valid rotation. Only use this if you
    /// know what you are doing!
);

macro_rules! impl_mul_scalar {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Mul<T> for Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: T) -> Self::Output {
                Self(self.0 * rhs)
            }
        }

        impl<T, A: Alignment> Mul<&T> for Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &T) -> Self::Output {
                Self(self.0 * rhs)
            }
        }

        impl<T, A: Alignment> Mul<T> for &Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: T) -> Self::Output {
                Rotation2(self.0 * rhs)
            }
        }

        impl<T, A: Alignment> Mul<&T> for &Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &T) -> Self::Output {
                Rotation2(self.0 * rhs)
            }
        }

        impl<T, A: Alignment> MulAssign<T> for Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: T) {
                *self = Self(self.0 * rhs);
            }
        }

        impl<T, A: Alignment> MulAssign<&T> for Rotation2<T, A>
        where
            T: Element + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: &T) {
                *self = Self(self.0 * rhs);
            }
        }
    };
}
impl_mul_scalar!(
    /// Multiplies the elements of a complex number by a scalar.
    ///
    /// This usually does not result in a valid rotation. Only use this if you
    /// know what you are doing!
);

macro_rules! impl_vector_mul {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Mul<Rotation2<T, A>> for Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: Rotation2<T, A>) -> Self::Output {
                Self::new(
                    self.x * rhs.cos - self.y * rhs.sin,
                    self.y * rhs.cos + self.x * rhs.sin,
                )
            }
        }

        impl<T, A: Alignment> Mul<&Rotation2<T, A>> for Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &Rotation2<T, A>) -> Self::Output {
                self * *rhs
            }
        }

        impl<T, A: Alignment> Mul<Rotation2<T, A>> for &Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Vector<2, T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: Rotation2<T, A>) -> Self::Output {
                *self * rhs
            }
        }

        impl<T, A: Alignment> Mul<&Rotation2<T, A>> for &Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Vector<2, T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &Rotation2<T, A>) -> Self::Output {
                *self * *rhs
            }
        }

        impl<T, A: Alignment> MulAssign<Rotation2<T, A>> for Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: Rotation2<T, A>) {
                *self = *self * rhs;
            }
        }

        impl<T, A: Alignment> MulAssign<&Rotation2<T, A>> for Vector<2, T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: &Rotation2<T, A>) {
                *self = *self * *rhs;
            }
        }
    };
}
impl_vector_mul!(
    /// Transforms a 2D vector by a 2D rotation.
    ///
    /// If the complex number is not normalized, the vector gets scaled by its
    /// length.
);

macro_rules! impl_mul {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Mul for Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: Self) -> Self::Output {
                Self::from_cos_sin(
                    self.cos * rhs.cos - self.sin * rhs.sin,
                    self.sin * rhs.cos + self.cos * rhs.sin,
                )
            }
        }

        impl<T, A: Alignment> Mul<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &Rotation2<T, A>) -> Self::Output {
                self * *rhs
            }
        }

        impl<T, A: Alignment> Mul<Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: Rotation2<T, A>) -> Self::Output {
                *self * rhs
            }
        }

        impl<T, A: Alignment> Mul<&Rotation2<T, A>> for &Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul(self, rhs: &Rotation2<T, A>) -> Self::Output {
                *self * *rhs
            }
        }

        impl<T, A: Alignment> MulAssign for Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: Self) {
                *self = *self * rhs;
            }
        }

        impl<T, A: Alignment> MulAssign<&Rotation2<T, A>> for Rotation2<T, A>
        where
            T: Element + Neg<Output = T> + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn mul_assign(&mut self, rhs: &Rotation2<T, A>) {
                *self = *self * *rhs;
            }
        }
    };
}
impl_mul!(
    /// Multiplies two 2D rotations, returning a 2D rotation equivalent to
    /// applying them both.
);

macro_rules! impl_div_scalar {
    ($(#[$doc:meta])*) => {
        impl<T, A: Alignment> Div<T> for Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div(self, rhs: T) -> Self::Output {
                Self(self.0 / rhs)
            }
        }

        impl<T, A: Alignment> Div<&T> for Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            type Output = Self;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div(self, rhs: &T) -> Self::Output {
                Self(self.0 / rhs)
            }
        }

        impl<T, A: Alignment> Div<T> for &Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div(self, rhs: T) -> Self::Output {
                Rotation2(self.0 / rhs)
            }
        }

        impl<T, A: Alignment> Div<&T> for &Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            type Output = Rotation2<T, A>;

            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div(self, rhs: &T) -> Self::Output {
                Rotation2(self.0 / rhs)
            }
        }

        impl<T, A: Alignment> DivAssign<T> for Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div_assign(&mut self, rhs: T) {
                *self = Self(self.0 / rhs);
            }
        }

        impl<T, A: Alignment> DivAssign<&T> for Rotation2<T, A>
        where
            T: Element + Div<Output = T>,
        {
            $(#[$doc])*
            #[inline]
            #[track_caller]
            fn div_assign(&mut self, rhs: &T) {
                *self = Self(self.0 / rhs);
            }
        }
    };
}
impl_div_scalar!(
    /// Divides the elements of a complex number by a scalar.
    ///
    /// This usually does not result in a valid rotation. Only use this if you
    /// know what you are doing!
);

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use crate::{
        Matrix, Projective, Rotation2, Vector,
        test_utils::{assert_test_eq, for_types, random_iter},
    };

    #[test]
    fn test_from_matrix() {
        for_types!(|T: PrimitiveFloat, A| {
            for (vector, angle) in
                random_iter::<(Vector<2, T, A>, T)>().filter(|(_, angle)| angle.is_finite())
            {
                let matrix = Matrix::<2, T, A>::from_angle(angle);

                assert_test_eq!(
                    vector * Rotation2::<T, A>::from_matrix(&matrix),
                    vector * matrix
                );
            }
        });
    }

    #[test]
    fn test_from_projective() {
        for_types!(|T: PrimitiveFloat, A| {
            for (vector, angle, translation) in
                random_iter::<(Vector<2, T, A>, T, Vector<2, T, A>)>()
                    .filter(|(_, angle, _)| angle.is_finite())
            {
                let projective = Projective::<2, T, A>::from_angle_translation(angle, translation);

                assert_test_eq!(
                    vector * Rotation2::<T, A>::from_projective(&projective),
                    projective.transform_vector(vector),
                    0.0 = -0.0
                );
            }
        });
    }

    #[test]
    fn test_from_rotation_arc() {
        for_types!(|T: PrimitiveFloat, A| {
            for [from, to] in random_iter::<[Vector<2, T, A>; 2]>() {
                let [from, to] =
                    [from, to].map(|v| v.normalize_or(Vector::<2, T, A>::X).normalize());

                assert_test_eq!(
                    from * Rotation2::<T, A>::from_rotation_arc(from, to),
                    to,
                    abs <= 1e-5,
                    0.0 = -0.0
                );
            }
        });
    }

    #[test]
    fn test_inverse() {
        for_types!(|T: PrimitiveFloat, A| {
            for rotation in random_iter::<Rotation2<T, A>>() {
                let rotation = rotation.normalize_or(Rotation2::IDENTITY).normalize();

                assert_test_eq!(
                    rotation * rotation.inverse(),
                    Rotation2::IDENTITY,
                    abs <= 1e-4,
                    0.0 = -0.0
                );
            }
        });
    }

    #[test]
    fn test_deref() {
        for_types!(|T: PrimitiveNumber, A| {
            let cos = T::as_from(7);
            let sin = T::as_from(5);
            let rotation = Rotation2::<T, A>::from_cos_sin(cos, sin);

            assert_eq!(rotation.cos, cos);
            assert_eq!(rotation.sin, sin);
        });
    }

    #[test]
    fn test_deref_mut() {
        for_types!(|T: PrimitiveNumber, A| {
            let mut cos = T::as_from(7);
            let mut sin = T::as_from(5);
            let mut rotation = Rotation2::<T, A>::from_cos_sin(cos, sin);

            assert_eq!(&mut rotation.cos, &mut cos);
            assert_eq!(&mut rotation.sin, &mut sin);
        });
    }

    #[test]
    fn test_debug() {
        for_types!(|T: PrimitiveNumber, A| {
            for rotation in random_iter::<Rotation2<T, A>>() {
                assert_eq!(
                    format!("{rotation:?}"),
                    format!(
                        "Rot2 {{ cos: {:?}, sin: {:?} }}",
                        rotation.cos, rotation.sin
                    )
                );
            }
        });
    }

    #[test]
    fn test_vector_mul() {
        for_types!(|T: PrimitiveFloat, A| {
            for vector in random_iter::<Vector<2, T, A>>().filter(|v| v.length() <= 1e5) {
                assert_test_eq!(vector * Rotation2::IDENTITY, vector, 0.0 = -0.0);
            }
            for (vector, angle) in random_iter::<(Vector<2, T, A>, T)>() {
                assert_test_eq!(
                    vector * Rotation2::<T, A>::from_angle(angle),
                    vector.rotate(angle)
                );
            }
        });
    }

    #[test]
    fn test_mul() {
        for_types!(|T: PrimitiveFloat, A| {
            for (vector, [a, b]) in random_iter::<(Vector<2, T, A>, [Rotation2<T, A>; 2])>() {
                let [a, b] = [a, b].map(|r| r.normalize_or(Rotation2::IDENTITY).normalize());

                assert_test_eq!(
                    vector * (a * b),
                    vector * a * b,
                    abs <= vector.length() * 1e-5,
                    0.0 = -0.0,
                    INFINITY = NAN
                );
            }
        });
    }
}
