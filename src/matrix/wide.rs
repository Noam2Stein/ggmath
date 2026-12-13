use wide::Select;

use crate::{
    Alignment, Dim, Element, Matrix, TwoThreeOrFour, Vector,
    utils::{WideTy, specialize},
};

/// Functionality for [SoA] (Structure of Arrays) matrices.
///
/// This is gated behind the `wide` feature flag.
///
/// This functionality is shown with generics to make it easier to read. This
/// works with all types from the [`wide`] crate.
///
/// [SoA]: crate#soa
/// [`wide`]: https://crates.io/crates/wide
#[expect(private_bounds)]
impl<const N: usize, Wide, T, const LANES: usize, A: Alignment> Matrix<N, Wide, A>
where
    Dim<N>: TwoThreeOrFour,
    Wide: WideTy<Array = [T; LANES]>,
    T: Element,
{
    /// Creates an SoA (Structure of Arrays) matrix from an array of lanes or
    /// scalar matrices.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::Mat2;
    /// # use wide::i32x4;
    /// #
    /// let lanes = [
    ///     Mat2::from_row_array(&[1, 2, 3, 4]),
    ///     Mat2::from_row_array(&[5, 6, 7, 8]),
    ///     Mat2::from_row_array(&[9, 10, 11, 12]),
    ///     Mat2::from_row_array(&[13, 14, 15, 16]),
    /// ];
    /// assert_eq!(
    ///     Mat2::<i32x4>::from_lanes(&lanes),
    ///     Mat2::from_row_array(&[
    ///         i32x4::from_array([1, 5, 9, 13]),
    ///         i32x4::from_array([2, 6, 10, 14]),
    ///         i32x4::from_array([3, 7, 11, 15]),
    ///         i32x4::from_array([4, 8, 12, 16]),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn from_lanes(lanes: &[Matrix<N, T, A>; LANES]) -> Self {
        specialize!(Matrix::<N, Wide, A>::from_lanes_backend(lanes))
    }

    /// Converts an SoA (Structure of Arrays) matrix to an array of lanes or
    /// scalar matrices.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::Mat2;
    /// # use wide::i32x4;
    /// #
    /// let matrix = Mat2::from_row_array(&[
    ///     i32x4::from_array([1, 5, 9, 13]),
    ///     i32x4::from_array([2, 6, 10, 14]),
    ///     i32x4::from_array([3, 7, 11, 15]),
    ///     i32x4::from_array([4, 8, 12, 16]),
    /// ]);
    /// assert_eq!(
    ///     matrix.to_lanes(),
    ///     [
    ///         Mat2::from_row_array(&[1, 2, 3, 4]),
    ///         Mat2::from_row_array(&[5, 6, 7, 8]),
    ///         Mat2::from_row_array(&[9, 10, 11, 12]),
    ///         Mat2::from_row_array(&[13, 14, 15, 16]),
    ///     ],
    /// );
    /// ```
    #[inline]
    #[must_use]
    pub fn to_lanes(&self) -> [Matrix<N, T, A>; LANES] {
        core::array::from_fn(|lane| self.lane(lane))
    }

    /// Creates an SoA (Structure of Arrays) matrix by calling function `f` for
    /// each lane index.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::Mat2;
    /// # use wide::i32x4;
    /// #
    /// let lanes = [
    ///     Mat2::from_row_array(&[1, 2, 3, 4]),
    ///     Mat2::from_row_array(&[5, 6, 7, 8]),
    ///     Mat2::from_row_array(&[9, 10, 11, 12]),
    ///     Mat2::from_row_array(&[13, 14, 15, 16]),
    /// ];
    /// assert_eq!(
    ///     Mat2::<i32x4>::from_lane_fn(|lane_index| lanes[lane_index]),
    ///     Mat2::from_row_array(&[
    ///         i32x4::from_array([1, 5, 9, 13]),
    ///         i32x4::from_array([2, 6, 10, 14]),
    ///         i32x4::from_array([3, 7, 11, 15]),
    ///         i32x4::from_array([4, 8, 12, 16]),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn from_lane_fn<F>(f: F) -> Self
    where
        F: FnMut(usize) -> Matrix<N, T, A>,
    {
        Self::from_lanes(&core::array::from_fn(f))
    }

    /// Takes an SoA (Structure of Arrays) matrix and returns the lane at the
    /// given index.
    ///
    /// # Panics
    ///
    /// Panics if `lane` is greater than or equal to the number of lanes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::Mat2;
    /// # use wide::i32x4;
    /// #
    /// let matrix = Mat2::from_row_array(&[
    ///     i32x4::from_array([1, 5, 9, 13]),
    ///     i32x4::from_array([2, 6, 10, 14]),
    ///     i32x4::from_array([3, 7, 11, 15]),
    ///     i32x4::from_array([4, 8, 12, 16]),
    /// ]);
    /// assert_eq!(matrix.lane(1), Mat2::from_row_array(&[5, 6, 7, 8]));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn lane(&self, lane: usize) -> Matrix<N, T, A> {
        specialize!(Matrix::<N, Wide, A>::lane_backend(self, lane))
    }

    /// Takes an SoA (Structure of Arrays) matrix and sets the lane at the given
    /// index to `value`.
    ///
    /// # Panics
    ///
    /// Panics if `lane` is greater than or equal to the number of
    /// lanes.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ggmath::Mat2;
    /// # use wide::i32x4;
    /// #
    /// let mut matrix = Mat2::from_row_array(&[
    ///     i32x4::from_array([1, 5, 9, 13]),
    ///     i32x4::from_array([2, 6, 10, 14]),
    ///     i32x4::from_array([3, 7, 11, 15]),
    ///     i32x4::from_array([4, 8, 12, 16]),
    /// ]);
    /// matrix.set_lane(1, Mat2::ZERO);
    /// assert_eq!(
    ///     matrix,
    ///     Mat2::from_row_array(&[
    ///         i32x4::from_array([1, 0, 9, 13]),
    ///         i32x4::from_array([2, 0, 10, 14]),
    ///         i32x4::from_array([3, 0, 11, 15]),
    ///         i32x4::from_array([4, 0, 12, 16]),
    ///     ]),
    /// );
    /// ```
    #[inline]
    #[track_caller]
    pub fn set_lane(&mut self, lane: usize, value: Matrix<N, T, A>) {
        specialize!(Matrix::<N, Wide, A>::set_lane_backend(self, lane, value))
    }

    /// For each lane, returns `true` if `self` is equal to `other`.
    ///
    /// Equivalent to
    /// `(self.lane(0) == other.lane(0), self.lane(1) == other.lane(1), ...)`.
    #[inline]
    #[must_use]
    pub fn simd_eq(&self, other: &Self) -> Wide {
        specialize!(Matrix::<N, Wide, A>::simd_eq_backend(self, other))
    }

    /// For each lane, returns `true` if `self` is not equal to `other`.
    ///
    /// Equivalent to
    /// `(self.lane(0) != other.lane(0), self.lane(1) != other.lane(1), ...)`.
    #[inline]
    #[must_use]
    pub fn simd_ne(&self, other: &Self) -> Wide {
        specialize!(Matrix::<N, Wide, A>::simd_ne_backend(self, other))
    }
}

#[expect(private_bounds)]
impl<Wide, T, const LANES: usize, A: Alignment> Matrix<2, Wide, A>
where
    Wide: WideTy<Array = [T; LANES]>,
    T: Element,
{
    #[inline(always)]
    fn from_lanes_backend(lanes: &[Matrix<2, T, A>; LANES]) -> Self {
        Self::from_row_array(&[
            <Wide as WideTy>::from_array(core::array::from_fn(|lane| lanes[lane].x_axis.x)),
            <Wide as WideTy>::from_array(core::array::from_fn(|lane| lanes[lane].x_axis.y)),
            <Wide as WideTy>::from_array(core::array::from_fn(|lane| lanes[lane].y_axis.x)),
            <Wide as WideTy>::from_array(core::array::from_fn(|lane| lanes[lane].y_axis.y)),
        ])
    }

    #[track_caller]
    #[inline(always)]
    fn lane_backend(&self, lane: usize) -> Matrix<2, T, A> {
        Matrix::from_rows(&[self.x_axis.lane(lane), self.y_axis.lane(lane)])
    }

    #[track_caller]
    #[inline(always)]
    fn set_lane_backend(&mut self, lane: usize, value: Matrix<2, T, A>) {
        self.x_axis.set_lane(lane, value.x_axis);
        self.y_axis.set_lane(lane, value.y_axis);
    }

    #[track_caller]
    #[inline(always)]
    fn simd_eq_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_eq(other.x_axis) & self.y_axis.simd_eq(other.y_axis)
    }

    #[track_caller]
    #[inline(always)]
    fn simd_ne_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_ne(other.x_axis) | self.y_axis.simd_ne(other.y_axis)
    }
}

#[expect(private_bounds)]
impl<Wide, T, const LANES: usize, A: Alignment> Matrix<3, Wide, A>
where
    Wide: WideTy<Array = [T; LANES]>,
    T: Element,
{
    #[inline(always)]
    fn from_lanes_backend(lanes: &[Matrix<3, T, A>; LANES]) -> Self {
        Self::from_rows(&[
            Vector::from_lane_fn(|lane| lanes[lane].x_axis),
            Vector::from_lane_fn(|lane| lanes[lane].y_axis),
            Vector::from_lane_fn(|lane| lanes[lane].z_axis),
        ])
    }

    #[track_caller]
    #[inline(always)]
    fn lane_backend(&self, lane: usize) -> Matrix<3, T, A> {
        Matrix::from_rows(&[
            self.x_axis.lane(lane),
            self.y_axis.lane(lane),
            self.z_axis.lane(lane),
        ])
    }

    #[track_caller]
    #[inline(always)]
    fn set_lane_backend(&mut self, lane: usize, value: Matrix<3, T, A>) {
        self.x_axis.set_lane(lane, value.x_axis);
        self.y_axis.set_lane(lane, value.y_axis);
        self.z_axis.set_lane(lane, value.z_axis);
    }

    #[track_caller]
    #[inline(always)]
    fn simd_eq_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_eq(other.x_axis)
            & self.y_axis.simd_eq(other.y_axis)
            & self.z_axis.simd_eq(other.z_axis)
    }

    #[track_caller]
    #[inline(always)]
    fn simd_ne_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_ne(other.x_axis)
            | self.y_axis.simd_ne(other.y_axis)
            | self.z_axis.simd_ne(other.z_axis)
    }
}

#[expect(private_bounds)]
impl<Wide, T, const LANES: usize, A: Alignment> Matrix<4, Wide, A>
where
    Wide: WideTy<Array = [T; LANES]>,
    T: Element,
{
    #[inline(always)]
    fn from_lanes_backend(lanes: &[Matrix<4, T, A>; LANES]) -> Self {
        Self::from_rows(&[
            Vector::from_lane_fn(|lane| lanes[lane].x_axis),
            Vector::from_lane_fn(|lane| lanes[lane].y_axis),
            Vector::from_lane_fn(|lane| lanes[lane].z_axis),
            Vector::from_lane_fn(|lane| lanes[lane].w_axis),
        ])
    }

    #[track_caller]
    #[inline(always)]
    fn lane_backend(&self, lane: usize) -> Matrix<4, T, A> {
        Matrix::from_rows(&[
            self.x_axis.lane(lane),
            self.y_axis.lane(lane),
            self.z_axis.lane(lane),
            self.w_axis.lane(lane),
        ])
    }

    #[track_caller]
    #[inline(always)]
    fn set_lane_backend(&mut self, lane: usize, value: Matrix<4, T, A>) {
        self.x_axis.set_lane(lane, value.x_axis);
        self.y_axis.set_lane(lane, value.y_axis);
        self.z_axis.set_lane(lane, value.z_axis);
        self.w_axis.set_lane(lane, value.w_axis);
    }

    #[track_caller]
    #[inline(always)]
    fn simd_eq_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_eq(other.x_axis)
            & self.y_axis.simd_eq(other.y_axis)
            & self.z_axis.simd_eq(other.z_axis)
            & self.w_axis.simd_eq(other.w_axis)
    }

    #[track_caller]
    #[inline(always)]
    fn simd_ne_backend(&self, other: &Self) -> Wide {
        self.x_axis.simd_ne(other.x_axis)
            | self.y_axis.simd_ne(other.y_axis)
            | self.z_axis.simd_ne(other.z_axis)
            | self.w_axis.simd_ne(other.w_axis)
    }
}

#[expect(private_bounds)]
impl<Wide, A: Alignment> Matrix<2, Wide, A>
where
    Wide: WideTy,
{
    #[inline(always)]
    fn scalar_select_backend<Mask>(mask: Mask, if_true: Self, if_false: Self) -> Self
    where
        Mask: Copy + Select<Wide> + Select<Vector<2, Wide, A>>,
    {
        Self::from_rows(&[
            mask.select(if_true.x_axis, if_false.x_axis),
            mask.select(if_true.y_axis, if_false.y_axis),
        ])
    }
}

#[expect(private_bounds)]
impl<Wide, A: Alignment> Matrix<3, Wide, A>
where
    Wide: WideTy,
{
    #[inline(always)]
    fn scalar_select_backend<Mask>(mask: Mask, if_true: Self, if_false: Self) -> Self
    where
        Mask: Copy + Select<Wide> + Select<Vector<3, Wide, A>>,
    {
        Self::from_rows(&[
            mask.select(if_true.x_axis, if_false.x_axis),
            mask.select(if_true.y_axis, if_false.y_axis),
            mask.select(if_true.z_axis, if_false.z_axis),
        ])
    }
}

#[expect(private_bounds)]
impl<Wide, A: Alignment> Matrix<4, Wide, A>
where
    Wide: WideTy,
{
    #[inline(always)]
    fn scalar_select_backend<Mask>(mask: Mask, if_true: Self, if_false: Self) -> Self
    where
        Mask: Copy + Select<Wide> + Select<Vector<4, Wide, A>>,
    {
        Self::from_rows(&[
            mask.select(if_true.x_axis, if_false.x_axis),
            mask.select(if_true.y_axis, if_false.y_axis),
            mask.select(if_true.z_axis, if_false.z_axis),
            mask.select(if_true.w_axis, if_false.w_axis),
        ])
    }
}

/// Unfortunately this cannot be done with a generic `Mask` type due to orphan
/// rules.
macro_rules! impl_select {
    ($Mask:ident) => {
        impl<const N: usize, Wide, A: Alignment> Select<Matrix<N, Wide, A>> for wide::$Mask
        where
            Dim<N>: TwoThreeOrFour,
            wide::$Mask: Select<Wide>,
            Wide: WideTy,
        {
            #[inline]
            fn select(
                self,
                if_true: Matrix<N, Wide, A>,
                if_false: Matrix<N, Wide, A>,
            ) -> Matrix<N, Wide, A> {
                specialize!(Matrix::<N, Wide, A>::scalar_select_backend::<wide::$Mask>(
                    self, if_true, if_false
                ))
            }
        }
    };
}
impl_select!(f32x4);
impl_select!(f32x8);
impl_select!(f32x16);
impl_select!(f64x2);
impl_select!(f64x4);
impl_select!(f64x8);
impl_select!(i8x16);
impl_select!(i8x32);
impl_select!(i8x64);
impl_select!(i16x8);
impl_select!(i16x16);
impl_select!(i16x32);
impl_select!(i32x4);
impl_select!(i32x8);
impl_select!(i32x16);
impl_select!(i64x2);
impl_select!(i64x4);
impl_select!(i64x8);
impl_select!(u8x16);
impl_select!(u8x32);
impl_select!(u8x64);
impl_select!(u16x8);
impl_select!(u16x16);
impl_select!(u16x32);
impl_select!(u32x4);
impl_select!(u32x8);
impl_select!(u32x16);
impl_select!(u64x2);
impl_select!(u64x4);
impl_select!(u64x8);

#[cfg(test)]
mod tests {
    extern crate std;

    use wide::{f32x4, i32x4};

    use crate::{
        Mat2A, Matrix, Unaligned,
        test_utils::{assert_panic, assert_test_eq, for_types, random_iter},
    };

    #[test]
    fn test_from_lanes() {
        assert_eq!(
            Mat2A::<i32x4>::from_lanes(&[
                Mat2A::from_row_array(&[1, 2, 3, 4]),
                Mat2A::from_row_array(&[5, 6, 7, 8]),
                Mat2A::from_row_array(&[9, 10, 11, 12]),
                Mat2A::from_row_array(&[13, 14, 15, 16]),
            ]),
            Mat2A::from_row_array(&[
                i32x4::from_array([1, 5, 9, 13]),
                i32x4::from_array([2, 6, 10, 14]),
                i32x4::from_array([3, 7, 11, 15]),
                i32x4::from_array([4, 8, 12, 16]),
            ]),
        );
    }

    #[test]
    fn test_from_lane_fn() {
        assert_eq!(
            Mat2A::<i32x4>::from_lane_fn(|i| [
                Mat2A::from_row_array(&[1, 2, 3, 4]),
                Mat2A::from_row_array(&[5, 6, 7, 8]),
                Mat2A::from_row_array(&[9, 10, 11, 12]),
                Mat2A::from_row_array(&[13, 14, 15, 16]),
            ][i]),
            Mat2A::from_row_array(&[
                i32x4::from_array([1, 5, 9, 13]),
                i32x4::from_array([2, 6, 10, 14]),
                i32x4::from_array([3, 7, 11, 15]),
                i32x4::from_array([4, 8, 12, 16]),
            ]),
        );
    }

    #[test]
    fn test_to_lanes() {
        assert_eq!(
            Mat2A::from_row_array(&[
                i32x4::from_array([1, 5, 9, 13]),
                i32x4::from_array([2, 6, 10, 14]),
                i32x4::from_array([3, 7, 11, 15]),
                i32x4::from_array([4, 8, 12, 16]),
            ])
            .to_lanes(),
            [
                Mat2A::from_row_array(&[1, 2, 3, 4]),
                Mat2A::from_row_array(&[5, 6, 7, 8]),
                Mat2A::from_row_array(&[9, 10, 11, 12]),
                Mat2A::from_row_array(&[13, 14, 15, 16]),
            ],
        );
    }

    #[test]
    fn test_lane() {
        let matrix = Mat2A::from_row_array(&[
            i32x4::from_array([1, 5, 9, 13]),
            i32x4::from_array([2, 6, 10, 14]),
            i32x4::from_array([3, 7, 11, 15]),
            i32x4::from_array([4, 8, 12, 16]),
        ]);

        assert_eq!(matrix.lane(0), Mat2A::from_row_array(&[1, 2, 3, 4]));
        assert_eq!(matrix.lane(1), Mat2A::from_row_array(&[5, 6, 7, 8]));
        assert_eq!(matrix.lane(2), Mat2A::from_row_array(&[9, 10, 11, 12]));
        assert_eq!(matrix.lane(3), Mat2A::from_row_array(&[13, 14, 15, 16]));
        assert_panic!(matrix.lane(4));
    }

    #[test]
    fn test_set_lane() {
        let mut matrix = Mat2A::from_row_array(&[
            i32x4::from_array([1, 5, 9, 13]),
            i32x4::from_array([2, 6, 10, 14]),
            i32x4::from_array([3, 7, 11, 15]),
            i32x4::from_array([4, 8, 12, 16]),
        ]);

        matrix.set_lane(0, Mat2A::from_row_array(&[-1, -2, -3, -4]));
        assert_eq!(
            matrix,
            Mat2A::from_row_array(&[
                i32x4::from_array([-1, 5, 9, 13]),
                i32x4::from_array([-2, 6, 10, 14]),
                i32x4::from_array([-3, 7, 11, 15]),
                i32x4::from_array([-4, 8, 12, 16]),
            ])
        );
        matrix.set_lane(1, Mat2A::from_row_array(&[-5, -6, -7, -8]));
        assert_eq!(
            matrix,
            Mat2A::from_row_array(&[
                i32x4::from_array([-1, -5, 9, 13]),
                i32x4::from_array([-2, -6, 10, 14]),
                i32x4::from_array([-3, -7, 11, 15]),
                i32x4::from_array([-4, -8, 12, 16]),
            ])
        );
        matrix.set_lane(2, Mat2A::from_row_array(&[-9, -10, -11, -12]));
        assert_eq!(
            matrix,
            Mat2A::from_row_array(&[
                i32x4::from_array([-1, -5, -9, 13]),
                i32x4::from_array([-2, -6, -10, 14]),
                i32x4::from_array([-3, -7, -11, 15]),
                i32x4::from_array([-4, -8, -12, 16]),
            ])
        );
        matrix.set_lane(3, Mat2A::from_row_array(&[-13, -14, -15, -16]));
        assert_eq!(
            matrix,
            Mat2A::from_row_array(&[
                i32x4::from_array([-1, -5, -9, -13]),
                i32x4::from_array([-2, -6, -10, -14]),
                i32x4::from_array([-3, -7, -11, -15]),
                i32x4::from_array([-4, -8, -12, -16]),
            ])
        );
        assert_panic!(matrix.clone().set_lane(4, Matrix::ZERO));
    }

    #[test]
    fn test_simd_eq() {
        for_types!(|N, Wide: WideFloat| {
            for [a, b, mask] in random_iter::<[Matrix<N, Wide, Unaligned>; 3]>() {
                let mask = Matrix::from_row_fn(|r| mask[r].sign_negative_mask());
                let b = Matrix::from_row_fn(|r| mask[r].select(a[r], b[r]));

                assert_test_eq!(
                    a.simd_eq(&b),
                    Wide::from_array(std::array::from_fn(
                        |lane| if a.lane(lane) == b.lane(lane) {
                            T::from_bits(!0)
                        } else {
                            0.0
                        }
                    ))
                );
            }
        });
    }

    #[test]
    fn test_simd_ne() {
        for_types!(|N, Wide: WideFloat| {
            for [a, b, mask] in random_iter::<[Matrix<N, Wide, Unaligned>; 3]>() {
                let mask = Matrix::from_row_fn(|r| mask[r].sign_negative_mask());
                let b = Matrix::from_row_fn(|r| mask[r].select(a[r], b[r]));

                assert_test_eq!(
                    a.simd_ne(&b),
                    Wide::from_array(std::array::from_fn(
                        |lane| if a.lane(lane) != b.lane(lane) {
                            T::from_bits(!0)
                        } else {
                            0.0
                        }
                    ))
                );
            }
        });
    }

    #[test]
    fn test_scalar_select() {
        for_types!(|N| {
            for (mask, [if_true, if_false]) in
                random_iter::<(i32x4, [Matrix<N, f32x4, Unaligned>; 2])>()
            {
                let mask = mask.is_negative();

                assert_test_eq!(
                    mask.select(if_true, if_false),
                    Matrix::from_lane_fn(|lane| if mask.as_array()[lane].is_negative() {
                        if_true.lane(lane)
                    } else {
                        if_false.lane(lane)
                    })
                );
            }
        });
    }
}
