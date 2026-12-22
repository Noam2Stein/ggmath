extern crate std;

use std::{
    panic::{UnwindSafe, catch_unwind, resume_unwind},
    println,
};

// The implementation of this macro is quite unmaintainable, but it is the only
// way to support all parameter combinations without using macro recursion,
// which destroys compile times.

/// Calls the given expression multiple times based on the given type
/// parameters.
///
/// Accepted type parameters:
///
/// - `N`
/// - `T: PrimitiveNumber`
/// - `T: PrimitiveFloat`
/// - `T: PrimitiveInteger`
/// - `T: PrimitiveSigned`
/// - `T: PrimitiveUnsigned`
/// - `Wide`
/// - `Wide: WideFloat`
/// - `Wide: WideInteger`
/// - `A`
///
/// Note that this does not cover all types. Some types are excluded to reduce
/// testing time. Before adding things that could break for specific types,
/// double check that those types are covered by this macro.
///
/// # Examples
///
/// ```
/// for_types!(|T: PrimitiveFloat| {
///     assert_eq!((1.0 as T) + (1.0 as T), (2.0 as T));
/// });
/// ```
macro_rules! for_types {
    (|N| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            crate::test_utils::call_with_panic_message(|| $expr, Some(N), None, None, None);
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            crate::test_utils::call_with_panic_message(|| $expr, Some(N), None, None, None);
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|T: PrimitiveNumber| $expr:expr) => {{
        fn for_t<T>(t: &'static str)
        where
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(|| $expr, None, Some(t), None, None);
        }

        for_t::<f32>("f32");
        for_t::<f64>("f64");
        for_t::<i32>("i32");
        for_t::<i64>("i64");
        for_t::<isize>("isize");
        for_t::<u32>("u32");
        for_t::<u64>("u64");
        for_t::<usize>("usize");
    };};
    (|T: PrimitiveFloat| $expr:expr) => {{
        type T = f32;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f32"), None, None);
    };
    {
        type T = f64;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f64"), None, None);
    };};
    (|T: PrimitiveInteger| $expr:expr) => {{
        type T = i32;
        #[allow(dead_code)]
        type TUnsigned = u32;
        #[allow(dead_code)]
        type TSigned = i32;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i32"), None, None);
    };
    {
        type T = i64;
        #[allow(dead_code)]
        type TUnsigned = u64;
        #[allow(dead_code)]
        type TSigned = i64;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i64"), None, None);
    };
    {
        type T = isize;
        #[allow(dead_code)]
        type TUnsigned = usize;
        #[allow(dead_code)]
        type TSigned = isize;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("isize"), None, None);
    };
    {
        type T = u32;
        #[allow(dead_code)]
        type TUnsigned = u32;
        #[allow(dead_code)]
        type TSigned = i32;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u32"), None, None);
    };
    {
        type T = u64;
        #[allow(dead_code)]
        type TUnsigned = u64;
        #[allow(dead_code)]
        type TSigned = i64;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u64"), None, None);
    };
    {
        type T = usize;
        #[allow(dead_code)]
        type TUnsigned = usize;
        #[allow(dead_code)]
        type TSigned = isize;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("usize"), None, None);
    };};
    (|T: PrimitiveSigned| $expr:expr) => {{
        type T = i32;
        #[allow(dead_code)]
        type TUnsigned = u32;
        #[allow(dead_code)]
        type TSigned = i32;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i32"), None, None);
    };
    {
        type T = i64;
        #[allow(dead_code)]
        type TUnsigned = u64;
        #[allow(dead_code)]
        type TSigned = i64;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i64"), None, None);
    };
    {
        type T = isize;
        #[allow(dead_code)]
        type TUnsigned = usize;
        #[allow(dead_code)]
        type TSigned = isize;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("isize"), None, None);
    };};
    (|T: PrimitiveUnsigned| $expr:expr) => {{
        type T = u32;
        #[allow(dead_code)]
        type TUnsigned = u32;
        #[allow(dead_code)]
        type TSigned = i32;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u32"), None, None);
    };
    {
        type T = u64;
        #[allow(dead_code)]
        type TUnsigned = u64;
        #[allow(dead_code)]
        type TSigned = i64;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u64"), None, None);
    };
    {
        type T = usize;
        #[allow(dead_code)]
        type TUnsigned = usize;
        #[allow(dead_code)]
        type TSigned = isize;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("usize"), None, None);
    };};
    (|Wide| $expr:expr) => {{
        type Wide = wide::f32x4;
        #[allow(dead_code)]
        type T = f32;
        #[allow(dead_code)]
        const LANES: usize = 4;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f32"), Some(LANES), None);
    };
    {
        type Wide = wide::f64x8;
        #[allow(dead_code)]
        type T = f64;
        #[allow(dead_code)]
        const LANES: usize = 8;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f64"), Some(LANES), None);
    };
    {
        type Wide = wide::i32x4;
        #[allow(dead_code)]
        type T = i32;
        #[allow(dead_code)]
        const LANES: usize = 4;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i32"), Some(LANES), None);
    };
    {
        type Wide = wide::u64x8;
        #[allow(dead_code)]
        type T = u64;
        #[allow(dead_code)]
        const LANES: usize = 8;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u64"), Some(LANES), None);
    };};
    (|Wide: WideFloat| $expr:expr) => {{
        type Wide = wide::f32x4;
        #[allow(dead_code)]
        type T = f32;
        #[allow(dead_code)]
        const LANES: usize = 4;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f32"), Some(LANES), None);
    };
    {
        type Wide = wide::f64x8;
        #[allow(dead_code)]
        type T = f64;
        #[allow(dead_code)]
        const LANES: usize = 8;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("f64"), Some(LANES), None);
    };};
    (|Wide: WideInteger| $expr:expr) => {{
        type Wide = wide::i32x4;
        #[allow(dead_code)]
        type WideUnsigned = wide::u32x4;
        #[allow(dead_code)]
        type WideSigned = wide::i32x4;
        #[allow(dead_code)]
        type T = i32;
        #[allow(dead_code)]
        type TUnsigned = u32;
        #[allow(dead_code)]
        type TSigned = i32;
        #[allow(dead_code)]
        const LANES: usize = 4;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("i32"), Some(LANES), None);
    };
    {
        type Wide = wide::u64x8;
        #[allow(dead_code)]
        type WideUnsigned = wide::u64x8;
        #[allow(dead_code)]
        type WideSigned = wide::i64x8;
        #[allow(dead_code)]
        type T = u64;
        #[allow(dead_code)]
        type TUnsigned = u64;
        #[allow(dead_code)]
        type TSigned = i64;
        #[allow(dead_code)]
        const LANES: usize = 8;
        crate::test_utils::call_with_panic_message(|| $expr, None, Some("u64"), Some(LANES), None);
    };};
    (|N, T: PrimitiveNumber| $expr:expr) => {{
        fn for_nt<const N: usize, T>(t: &'static str)
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(|| $expr, Some(N), Some(t), None, None);
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_nt::<N, f32>("f32");
            for_nt::<N, f64>("f64");
            for_nt::<N, i32>("i32");
            for_nt::<N, i64>("i64");
            for_nt::<N, isize>("isize");
            for_nt::<N, u32>("u32");
            for_nt::<N, u64>("u64");
            for_nt::<N, usize>("usize");
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveNumber| $expr:expr) => {{
        fn for_nt<const N: usize, T>(t: &'static str)
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(|| $expr, Some(N), Some(t), None, None);
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_nt::<N, f32>("f32");
            for_nt::<N, f64>("f64");
            for_nt::<N, i32>("i32");
            for_nt::<N, i64>("i64");
            for_nt::<N, isize>("isize");
            for_nt::<N, u32>("u32");
            for_nt::<N, u64>("u64");
            for_nt::<N, usize>("usize");
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveFloat| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = f32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    None,
                    None,
                );
            };
            {
                type T = f64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveFloat| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = f32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    None,
                    None,
                );
            };
            {
                type T = f64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveInteger| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    None,
                );
            };
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    None,
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    None,
                );
            };
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    None,
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    None,
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveInteger| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    None,
                );
            };
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    None,
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    None,
                );
            };
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    None,
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    None,
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveSigned| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    None,
                );
            };
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    None,
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveSigned| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    None,
                );
            };
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    None,
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveUnsigned| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    None,
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    None,
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveUnsigned| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    None,
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    None,
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, Wide| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type Wide = wide::f32x4;
                #[allow(dead_code)]
                type T = f32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::f64x8;
                #[allow(dead_code)]
                type T = f64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::i32x4;
                #[allow(dead_code)]
                type T = i32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::u64x8;
                #[allow(dead_code)]
                type T = u64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, Wide| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type Wide = wide::f32x4;
                #[allow(dead_code)]
                type T = f32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::f64x8;
                #[allow(dead_code)]
                type T = f64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::i32x4;
                #[allow(dead_code)]
                type T = i32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::u64x8;
                #[allow(dead_code)]
                type T = u64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, Wide: WideFloat| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type Wide = wide::f32x4;
                #[allow(dead_code)]
                type T = f32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::f64x8;
                #[allow(dead_code)]
                type T = f64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, Wide: WideFloat| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type Wide = wide::f32x4;
                #[allow(dead_code)]
                type T = f32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::f64x8;
                #[allow(dead_code)]
                type T = f64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, Wide: WideInteger| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type Wide = wide::i32x4;
                #[allow(dead_code)]
                type WideUnsigned = wide::u32x4;
                #[allow(dead_code)]
                type WideSigned = wide::i32x4;
                #[allow(dead_code)]
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::u64x8;
                #[allow(dead_code)]
                type WideUnsigned = wide::u64x8;
                #[allow(dead_code)]
                type WideSigned = wide::i64x8;
                #[allow(dead_code)]
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, Wide: WideInteger| $expr:expr) => {{
        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type Wide = wide::i32x4;
                #[allow(dead_code)]
                type WideUnsigned = wide::u32x4;
                #[allow(dead_code)]
                type WideSigned = wide::i32x4;
                #[allow(dead_code)]
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                #[allow(dead_code)]
                const LANES: usize = 4;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    Some(LANES),
                    None,
                );
            };
            {
                type Wide = wide::u64x8;
                #[allow(dead_code)]
                type WideUnsigned = wide::u64x8;
                #[allow(dead_code)]
                type WideSigned = wide::i64x8;
                #[allow(dead_code)]
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                #[allow(dead_code)]
                const LANES: usize = 8;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    Some(LANES),
                    None,
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|A| $expr:expr) => {{
        fn for_a<A: crate::Alignment>() {
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                None,
                None,
                Some(A::IS_ALIGNED),
            );
        }

        for_a::<crate::Aligned>();
        for_a::<crate::Unaligned>();
    };};
    (|N, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            crate::test_utils::call_with_panic_message(
                || $expr,
                Some(N),
                None,
                None,
                Some(A::IS_ALIGNED),
            );
        }

        for_na::<2, crate::Unaligned>();
        for_na::<3, crate::Unaligned>();
        for_na::<4, crate::Unaligned>();
        for_na::<2, crate::Aligned>();
        for_na::<3, crate::Aligned>();
        for_na::<4, crate::Aligned>();
    };};
    (|N: TwoOrThree, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            crate::test_utils::call_with_panic_message(
                || $expr,
                Some(N),
                None,
                None,
                Some(A::IS_ALIGNED),
            );
        }

        for_na::<2, crate::Unaligned>();
        for_na::<3, crate::Unaligned>();
        for_na::<2, crate::Aligned>();
        for_na::<3, crate::Aligned>();
    };};
    (|T: PrimitiveNumber, A| $expr:expr) => {{
        fn for_ta<T, A: crate::Alignment>(t: &'static str)
        where
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some(t),
                None,
                Some(A::IS_ALIGNED),
            );
        }

        fn for_a<A: crate::Alignment>() {
            for_ta::<f32, A>("f32");
            for_ta::<f64, A>("f64");
            for_ta::<i32, A>("i32");
            for_ta::<u32, A>("u32");
        }

        for_a::<crate::Unaligned>();
        for_a::<crate::Aligned>();
        for_ta::<i64, crate::Aligned>("i64");
        for_ta::<isize, crate::Aligned>("isize");
        for_ta::<u64, crate::Aligned>("u64");
        for_ta::<usize, crate::Aligned>("usize");
    };};
    (|T: PrimitiveFloat, A| $expr:expr) => {{
        fn for_a<A: crate::Alignment>() {
            {
                type T = f32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("f32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = f64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("f64"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_a::<crate::Aligned>();
        for_a::<crate::Unaligned>();
    };};
    (|T: PrimitiveInteger, A| $expr:expr) => {{
        fn for_a<A: crate::Alignment>() {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_a::<crate::Unaligned>();
        for_a::<crate::Aligned>();
        {
            type T = i64;
            #[allow(dead_code)]
            type TUnsigned = u64;
            #[allow(dead_code)]
            type TSigned = i64;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("i64"),
                None,
                Some(true),
            );
        };
        {
            type T = isize;
            #[allow(dead_code)]
            type TUnsigned = usize;
            #[allow(dead_code)]
            type TSigned = isize;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("isize"),
                None,
                Some(true),
            );
        };
        {
            type T = u64;
            #[allow(dead_code)]
            type TUnsigned = u64;
            #[allow(dead_code)]
            type TSigned = i64;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("u64"),
                None,
                Some(true),
            );
        };
        {
            type T = usize;
            #[allow(dead_code)]
            type TUnsigned = usize;
            #[allow(dead_code)]
            type TSigned = isize;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("usize"),
                None,
                Some(true),
            );
        };
    };};
    (|T: PrimitiveSigned, A| $expr:expr) => {{
        fn for_a<A: crate::Alignment>() {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_a::<crate::Unaligned>();
        for_a::<crate::Aligned>();
        {
            type T = i64;
            #[allow(dead_code)]
            type TUnsigned = u64;
            #[allow(dead_code)]
            type TSigned = i64;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("i64"),
                None,
                Some(true),
            );
        };
        {
            type T = isize;
            #[allow(dead_code)]
            type TUnsigned = usize;
            #[allow(dead_code)]
            type TSigned = isize;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("isize"),
                None,
                Some(true),
            );
        };
    };};
    (|T: PrimitiveUnsigned, A| $expr:expr) => {{
        fn for_a<A: crate::Alignment>() {
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    None,
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_a::<crate::Aligned>();
        for_a::<crate::Unaligned>();
        {
            type T = u64;
            #[allow(dead_code)]
            type TUnsigned = u64;
            #[allow(dead_code)]
            type TSigned = i64;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("u64"),
                None,
                Some(true),
            );
        };
        {
            type T = usize;
            #[allow(dead_code)]
            type TUnsigned = usize;
            #[allow(dead_code)]
            type TSigned = isize;
            type A = crate::Aligned;
            crate::test_utils::call_with_panic_message(
                || $expr,
                None,
                Some("usize"),
                None,
                Some(true),
            );
        };
    };};
    (|N, T: PrimitiveNumber, A| $expr:expr) => {{
        fn for_nta<const N: usize, T, A: crate::Alignment>(t: &'static str)
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Vector<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Matrix<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Affine<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(
                || $expr,
                Some(N),
                Some(t),
                None,
                Some(A::IS_ALIGNED),
            );
        }

        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_nta::<N, f32, A>("f32");
            for_nta::<N, f64, A>("f64");
            for_nta::<N, i32, A>("i32");
            for_nta::<N, u32, A>("u32");
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            for_nta::<N, i64, crate::Aligned>("i64");
            for_nta::<N, isize, crate::Aligned>("isize");
            for_nta::<N, u64, crate::Aligned>("u64");
            for_nta::<N, usize, crate::Aligned>("usize");
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveNumber, A| $expr:expr) => {{
        fn for_nta<const N: usize, T, A: crate::Alignment>(t: &'static str)
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
            T: crate::test_utils::Number
                + crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Vector<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Matrix<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
            crate::Affine<N, T, A>: crate::test_utils::Random<Input = crate::test_utils::Category>,
        {
            crate::test_utils::call_with_panic_message(
                || $expr,
                Some(N),
                Some(t),
                None,
                Some(A::IS_ALIGNED),
            );
        }

        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_nta::<N, f32, A>("f32");
            for_nta::<N, f64, A>("f64");
            for_nta::<N, i32, A>("i32");
            for_nta::<N, u32, A>("u32");
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            for_nta::<N, i64, crate::Aligned>("i64");
            for_nta::<N, isize, crate::Aligned>("isize");
            for_nta::<N, u64, crate::Aligned>("u64");
            for_nta::<N, usize, crate::Aligned>("usize");
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveFloat, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = f32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = f64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_na::<2, crate::Aligned>();
        for_na::<3, crate::Aligned>();
        for_na::<4, crate::Aligned>();
        for_na::<2, crate::Unaligned>();
        for_na::<3, crate::Unaligned>();
        for_na::<4, crate::Unaligned>();
    };};
    (|N: TwoOrThree, T: PrimitiveFloat, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = f32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = f64;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("f64"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        for_na::<2, crate::Aligned>();
        for_na::<3, crate::Aligned>();
        for_na::<2, crate::Unaligned>();
        for_na::<3, crate::Unaligned>();
    };};
    (|N, T: PrimitiveInteger, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    Some(true),
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveInteger, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    Some(true),
                );
            };
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveSigned, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveSigned, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = i32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = i64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("i64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = isize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("isize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
    (|N, T: PrimitiveUnsigned, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::TwoThreeOrFour,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
        for_n::<4>();
    };};
    (|N: TwoOrThree, T: PrimitiveUnsigned, A| $expr:expr) => {{
        fn for_na<const N: usize, A: crate::Alignment>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            {
                type T = u32;
                #[allow(dead_code)]
                type TUnsigned = u32;
                #[allow(dead_code)]
                type TSigned = i32;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u32"),
                    None,
                    Some(A::IS_ALIGNED),
                );
            };
        }

        fn for_n<const N: usize>()
        where
            crate::Dim<N>: crate::dim::TwoOrThree,
        {
            for_na::<N, crate::Unaligned>();
            for_na::<N, crate::Aligned>();
            {
                type T = u64;
                #[allow(dead_code)]
                type TUnsigned = u64;
                #[allow(dead_code)]
                type TSigned = i64;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("u64"),
                    None,
                    Some(true),
                );
            };
            {
                type T = usize;
                #[allow(dead_code)]
                type TUnsigned = usize;
                #[allow(dead_code)]
                type TSigned = isize;
                type A = crate::Aligned;
                crate::test_utils::call_with_panic_message(
                    || $expr,
                    Some(N),
                    Some("usize"),
                    None,
                    Some(true),
                );
            };
        }

        for_n::<2>();
        for_n::<3>();
    };};
}
pub(crate) use for_types;

use crate::{Element, One, Zero, test_utils::TestEq};

#[doc(hidden)]
pub trait Number: Element + Zero + One + TestEq + num_primitive::PrimitiveNumber {}

impl Number for f32 {}
impl Number for f64 {}
impl Number for i8 {}
impl Number for i16 {}
impl Number for i32 {}
impl Number for i64 {}
impl Number for i128 {}
impl Number for isize {}
impl Number for u8 {}
impl Number for u16 {}
impl Number for u32 {}
impl Number for u64 {}
impl Number for u128 {}
impl Number for usize {}

#[doc(hidden)]
pub fn call_with_panic_message(
    f: impl FnOnce() + UnwindSafe,
    n: Option<usize>,
    t: Option<&'static str>,
    lanes: Option<usize>,
    a: Option<bool>,
) {
    match catch_unwind(f) {
        Ok(_) => {}
        Err(payload) => {
            if let Some(n) = n {
                println!("N: {n}");
            };
            if let Some(t) = t {
                println!("T: {t}");
            };
            if let Some(lanes) = lanes {
                println!("LANES: {lanes}");
            };
            if let Some(a) = a {
                println!("A: {}", if a { "Aligned" } else { "Unaligned" });
            };

            resume_unwind(payload);
        }
    }
}
