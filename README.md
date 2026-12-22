# `ggmath`

A linear algebra library for games and graphics supporting SIMD and generics.

- Vectors: [`Vec2<T>`], [`Vec3<T>`], [`Vec4<T>`]
- Square Matrices: [`Mat2<T>`], [`Mat3<T>`], [`Mat4<T>`]
- Affine Transforms: [`Affine2<T>`], [`Affine3<T>`]
- Projective Transforms: [`Proj2<T>`], [`Proj3<T>`]
- Rotations: [`Rot2<T>`], [`Rotor3<T>`]
- Vector Masks: [`Mask2<T>`], [`Mask3<T>`], [`Mask4<T>`]

SIMD variants:

- Vectors: [`Vec2A<T>`], [`Vec3A<T>`], [`Vec4A<T>`]
- Square Matrices: [`Mat2A<T>`], [`Mat3A<T>`], [`Mat4A<T>`]
- Affine Transforms: [`Affine2A<T>`], [`Affine3A<T>`]
- Projective Transforms: [`Proj2A<T>`], [`Proj3A<T>`]
- Rotations: [`Rot2A<T>`], [`Rotor3A<T>`]
- Vector Masks: [`Mask2A<T>`], [`Mask3A<T>`], [`Mask4A<T>`]

Underlying generic types:

- [`Vector<N, T, A>`]
- [`Matrix<N, T, A>`]
- [`Affine<N, T, A>`]
- [`Projective<N, T, A>`]
- [`Rotation2<T, A>`]
- [`Rotor<N, T, A>`]
- [`Mask<N, T, A>`]

## Type overview

`ggmath` provides types for vectors, and common vector transformations. There
are also vector-mask types, which represent vectors of booleans, but those only
exist for SIMD optimization purposes.

### Linear, affine and projective transformations

[`Mat2`] and [`Mat3`] represent 2D and 3D linear transformations, that is,
rotation, scale and shear. [`Mat4`] is mainly used for raw 4x4 matrix
operations.

[`Affine2`] and [`Affine3`] represent 2D and 3D affine transformations, that is,
linear transformations and translation. They are composed of a matrix and a
translation vector. They are commonly used for object transforms in games.

[`Proj2`] and [`Proj3`] represent 2D and 3D projective transformations, that is,
affine transformations and projections. They are wrappers over [`Mat3`] and
[`Mat4`]. Traditional APIs commonly use [`Mat3`] and [`Mat4`] directly; however,
having dedicated types heavily simplifies the API by disambiguating between 2D
and 3D operations.

Typically, projective transforms are more expensive than affine transforms,
which are more expensive than linear transformation matrices. This applies to
both storage size and performance of operations. For maximum efficiency, use the
smallest type necessary.

### 2D rotations

[`Rot2`] represents a 2D rotation using a normalized complex number.

Compared to storing an angle, the advantage of [`Rot2`] is that applying a
rotation on a vector is much cheaper. The disadvantages are that it stores 2
elements instead of 1, and that manipulating rotations (chaining, interpolating)
is more expensive. When using angles, consider converting to [`Rot2`] before
rotating a batch of vectors.

Compared to [`Mat2`], [`Rot2`] typically performs better. [`Mat2`] performs the
same arithmetic as [`Rot2`] when applying rotations on vectors, but stores 4
elements instead of 2, and performs unnecessary work for operations such as
chaining and inverting rotations.

### Rotors

[`Rotor3`] represents a 3D rotation, such that manipulating rotations (chaining,
interpolating, inverting) is efficient.

Rotors are a generalization of **quaternions**, which you may be familiar with,
from 3D rotations to rotations in arbitrary dimensions. They tend to be easier
to understand, and they open up the future possibility of adding `Rotor4`, which
may be useful in *4D games*. Apart from that, [`Rotor3`] has the same API,
storage, capabilities and semantics as traditional `Quat` types.

Compared to [`Mat3`], the advantages of [`Rotor3`] are that it stores 4 elements
instead of 9, and that manipulating rotations (chaining, interpolating,
inverting) is much cheaper (typically, the best way to interpolate between
rotation matrices is to convert them to rotors/quaternions). The disadvantage is
that applying a rotation on a vector is more expensive. When using [`Rotor3`],
consider converting to [`Mat3`] before rotating a batch of vectors.

Note that [`Rot2`] exists rather than `Rotor2`. This is because 2D rotation can
be represented by complex numbers, which are more efficient than rotors. 2D is a
special case in this context.

## SIMD

`ggmath` supports SIMD optimizations. All types have SIMD variants that when
possible, use SIMD vectors for their storage and implementation. SIMD variants
are named with an `A` suffix (e.g., [`Vec3A<T>`] for [`Vec3<T>`]), which stands
for "aligned". The use of SIMD typically enables better performance than using
scalar operations.

For `T = f32, i32, u32`, appropriate types use 128-bit SIMD storage and
operations. This means they have an increased alignment of 16 bytes. These types
are [`Vec3A`], [`Vec4A`], [`Mat2A`], [`Mat3A`], [`Mat4A`], [`Affine2A`],
[`Affine3A`], [`Proj2A`], [`Proj3A`], [`Rotor3A`], [`Mask3A`] and [`Mask4A`]
(everything but [`Vec2A`], [`Rot2A`] and [`Mask2A`]).

For unsupported element types, and on unsupported target configurations, SIMD
types fall back to unaligned storage without padding. See the documentation on
each SIMD type for precise layout information.

Internally, appropriate functions have handwritten SIMD-optimized
implementations. [`wide`] is used to implement most SIMD code (it is `ggmath`'s
only mandatory dependency). [`core::arch`] intrinsics are used when
functionality is missing from [`wide`].

For storage in memory, SIMD alignment is a tradeoff. Alignment usually makes
loading values into SIMD registers faster. Alignment usually results in padding;
for example, 16-byte alignment pads [`Vec3A<f32>`] from 12 to 16 bytes, and
[`Mat3A<f32>`] from 36 to 48 bytes. You can convert between unaligned and
aligned types using the
[`align`](https://docs.rs/ggmath/latest/ggmath/struct.Vector.html#method.align)
and
[`unalign`](https://docs.rs/ggmath/latest/ggmath/struct.Vector.html#method.unalign)
methods.

Currently, SIMD is only supported on target architectures `x86`, `x86_64`,
`aarch64` and `wasm32`.

## Generics

`ggmath` supports generics. This is useful for avoiding duplicating code, or
using macros, when defining functionality that should work for multiple variants
of a math type. For example, for defining downstream types such as AABBs.

For regular code, concrete types such as [`Vec3<f32>`] can be used without
worrying about generics nor traits. Functionality is never placed in traits in
order to keep the API simple.

Underlying types are generic over:

- `N`: The dimension
- `T`: The element type
- `A`: The SIMD-alignment mode (aligned or unaligned)

The marker traits [`PrimitiveFloat`], [`PrimitiveInteger`], [`PrimitiveSigned`]
and [`PrimitiveUnsigned`] give generic contexts access to most functionality
specific to primitive types. These traits do not expose functionality directly,
they only enable functionality for `ggmath` types. For complete primitive
generics, combine this with a crate such as [`num-primitive`].

## SoA

SoA (Structure of Arrays) is an advanced feature that potentially enables much
greater performance gains than "scalar" SIMD types, but requires code to be
carefully designed around it.

SoA refers to math types where each element is a SIMD vector representing
multiple values. Whereas scalar SIMD makes an entire [`Vector`] a SIMD vector,
as in [`Vec3A<f32>`], SoA makes each element a SIMD vector, as in
[`Vec3<f32x4>`], which represents four 3D vectors. This approach is typically
faster because it avoids both using SIMD shuffle, insert and extract operations,
and having unused SIMD lanes, which are two frequent inefficiencies in scalar
SIMD code.

SoA is supported through an optional dependency for the [`wide`] crate, which
provides SIMD-vector types. All appropriate functionality that exists where `T`
is a primitive scalar type also exists where `T` is a [`wide`] SIMD-vector type.
See [`wide` documentation](https://docs.rs/wide) for information about using
SIMD vectors, then using them in `ggmath` types extends naturally.

Note that SoA has common performance pitfalls. The overhead of converting
between SoA and AoS storage can diminish the benefits of SoA. Using too many
values can result in all SIMD registers being occupied, causing values to spill
onto the stack.

## Math conventions

- **Most functionality is coordinate-system agnostic**. Currently, there are
  some functions (`look_to_*`, `look_at_*` and [`Proj3`] projection
  constructors) that rely on `X=right` and `Y=up` and have multiple variants for
  specific conventions. It is planned to replace these with new functions that
  are generic over the coordinate system in the future.

- **Left-multiplication syntax** is used when transforming a vector by an
  object, meaning you write `vector * t1 * t2`, not `t2 * t1 * vector`. This
  decision is similar to using method syntax `v.f().g()` rather than function
  syntax `g(f(v))`. Naturally because of left-multiplication, **vectors are
  interpreted as row matrices**, and **matrices are stored in row-major order**.

- **Angles are passed in radians**. Rust primitive floats provide
  [`to_degrees`](https://doc.rust-lang.org/core/primitive.f32.html#method.to_degrees)
  and
  [`to_radians`](https://doc.rust-lang.org/core/primitive.f32.html#method.to_radians)
  methods to convert between units.

## Design goals

`ggmath` aims to be suitable for general-purpose game engines; thus, its
overarching goals are supporting as many use cases as possible and retaining
simplicity.

- **Support all features that games may need, even advanced/niche ones.**
  These include:

  - SIMD (the "vector3 is a SIMD vector" kind)
  - Generics (for avoiding duplicating code or using macros)
  - SoA
  - Alternative element types (such as fixed-point numbers)

- **Prioritize performance.** Design around SIMD. Only provide types that have
  an optimal representation for their intended purpose; for example, providing
  [`Rot2`] rather than `Rotor2`.

- **Intuitive math API for inexperienced users, even at the cost of diverging
  from popular conventions.** Examples are, (of course these things are
  subjective, but) providing rotors rather than quaternions, providing a
  dedicated [`Proj3`] type rather than using a raw [`Mat4`], and using
  left-multiplication (row vectors) rather than right-multiplication (column
  vectors).

- **Minimal number of newtypes.** Only provide newtypes that simplify usage for
  most users. For example, [`Rot2`], [`Rotor3`] and [`Proj3`], but not points,
  bivectors, rotation matrices nor unit vectors. Niche newtypes can always be
  defined downstream.

- **No functionality in traits.** Expose all functionality through inherent
  `impl` blocks. There are still marker traits, but those do not expose any
  functionality; they are only used for trait bounds in generic contexts.

- **No type duplication.** In order to keep the API small and comprehensible,
  type aliases are generic over `T`, rather than there being a separate alias
  per element type (`Vec3`, `DVec3`, `IVec3`, `UVec3`, etc).

## Usage

Rust must be updated to version `1.100.1` or later.

Add this to your Cargo.toml:

```toml
[dependencies]
ggmath = "0.18.3"
```

For [`no_std`] support, enable the [`libm`] feature:

```toml
[dependencies]
ggmath = { version = "0.18.3", features = ["libm"] }
```

## Cargo features

- [`bytemuck`]: Implements [`bytemuck`] traits for `ggmath` types.

- [`fixed`]: Implements element traits for fixed-point numbers.

- [`half`]: Implements element traits for
  [`f16`](https://docs.rs/half/latest/half/struct.f16.html) and
  [`bf16`](https://docs.rs/half/latest/half/struct.bf16.html).

- [`libm`]: Uses [`libm`] instead of [`std`] as the backend for floating-point
  functions. This makes the crate [`no_std`].

- [`mint`]: Implements conversions between `ggmath` and [`mint`] types.

- [`rand`]: Implements [`rand`] traits for `ggmath` types.

- [`serde`]: Implements [`Serialize`] and [`Deserialize`] for `ggmath` types.

- [`wide`]: Enables SoA functionality. (Note that even if the [`wide`] Cargo
  feature is disabled, [`wide`] may still be used as an internal dependency.)

## Inspirations

`ggmath` took inspiration from similar Rust crates, primarily [`glam`] and
[`ultraviolet`], and the learning resources [From Zero to Geo] and
[Scratchapixel].

## License

Licensed under either Apache License Version 2.0 or MIT license at your option.

## Contribution

Contributions in any form (issues, pull requests, etc.) to this project must
adhere to Rust's
[Code of Conduct](https://rust-lang.org/policies/code-of-conduct/).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Attribution

`ggmath` ports code from [`glam`], some of which is itself ported from other
projects (see the [`glam` attribution section]).

[`Vec2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec2.html
[`Vec3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3.html
[`Vec4<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec4.html
[`Mat2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat2.html
[`Mat3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat3.html
[`Mat4<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat4.html
[`Affine2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Affine2.html
[`Affine3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Affine3.html
[`Proj2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Proj2.html
[`Proj3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Proj3.html
[`Rot2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Rot2.html
[`Rotor3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Rotor3.html
[`Mask2<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask2.html
[`Mask3<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask3.html
[`Mask4<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask4.html

[`Vec2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec2A.html
[`Vec3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3A.html
[`Vec4A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec4A.html
[`Mat2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat2A.html
[`Mat3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat3A.html
[`Mat4A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat4A.html
[`Affine2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Affine2A.html
[`Affine3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Affine3A.html
[`Proj2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Proj2A.html
[`Proj3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Proj3A.html
[`Rot2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Rot2A.html
[`Rotor3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Rotor3A.html
[`Mask2A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask2A.html
[`Mask3A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask3A.html
[`Mask4A<T>`]: https://docs.rs/ggmath/latest/ggmath/type.Mask4A.html

[`Vector<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Vector.html
[`Matrix<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Matrix.html
[`Affine<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Affine.html
[`Projective<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Projective.html
[`Rotation2<T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Rotation2.html
[`Rotor<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Rotor.html
[`Mask<N, T, A>`]: https://docs.rs/ggmath/latest/ggmath/struct.Mask.html

[`Mat2`]: https://docs.rs/ggmath/latest/ggmath/type.Mat2.html
[`Mat3`]: https://docs.rs/ggmath/latest/ggmath/type.Mat3.html
[`Mat4`]: https://docs.rs/ggmath/latest/ggmath/type.Mat4.html
[`Affine2`]: https://docs.rs/ggmath/latest/ggmath/type.Affine2.html
[`Affine3`]: https://docs.rs/ggmath/latest/ggmath/type.Affine3.html
[`Proj2`]: https://docs.rs/ggmath/latest/ggmath/type.Proj2.html
[`Proj3`]: https://docs.rs/ggmath/latest/ggmath/type.Proj3.html
[`Rot2`]: https://docs.rs/ggmath/latest/ggmath/type.Rot2.html
[`Rotor3`]: https://docs.rs/ggmath/latest/ggmath/type.Rotor3.html

[`Vec2A`]: https://docs.rs/ggmath/latest/ggmath/type.Vec2A.html
[`Vec3A`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3A.html
[`Vec4A`]: https://docs.rs/ggmath/latest/ggmath/type.Vec4A.html
[`Mat2A`]: https://docs.rs/ggmath/latest/ggmath/type.Mat2A.html
[`Mat3A`]: https://docs.rs/ggmath/latest/ggmath/type.Mat3A.html
[`Mat4A`]: https://docs.rs/ggmath/latest/ggmath/type.Mat4A.html
[`Affine2A`]: https://docs.rs/ggmath/latest/ggmath/type.Affine2A.html
[`Affine3A`]: https://docs.rs/ggmath/latest/ggmath/type.Affine3A.html
[`Proj2A`]: https://docs.rs/ggmath/latest/ggmath/type.Proj2A.html
[`Proj3A`]: https://docs.rs/ggmath/latest/ggmath/type.Proj3A.html
[`Rot2A`]: https://docs.rs/ggmath/latest/ggmath/type.Rot2A.html
[`Rotor3A`]: https://docs.rs/ggmath/latest/ggmath/type.Rotor3A.html
[`Mask2A`]: https://docs.rs/ggmath/latest/ggmath/type.Mask2A.html
[`Mask3A`]: https://docs.rs/ggmath/latest/ggmath/type.Mask3A.html
[`Mask4A`]: https://docs.rs/ggmath/latest/ggmath/type.Mask4A.html
[`core::arch`]: https://doc.rust-lang.org/stable/core/arch/
[`Vec3A<f32>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3A.html
[`Mat3A<f32>`]: https://docs.rs/ggmath/latest/ggmath/type.Mat3A.html

[`Vec3<f32>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3.html
[`PrimitiveFloat`]: https://docs.rs/ggmath/latest/ggmath/trait.PrimitiveFloat.html
[`PrimitiveInteger`]: https://docs.rs/ggmath/latest/ggmath/trait.PrimitiveInteger.html
[`PrimitiveSigned`]: https://docs.rs/ggmath/latest/ggmath/trait.PrimitiveSigned.html
[`PrimitiveUnsigned`]: https://docs.rs/ggmath/latest/ggmath/trait.PrimitiveUnsigned.html
[`num-primitive`]: https://crates.io/crates/num-primitive

[`Vector`]: https://docs.rs/ggmath/latest/ggmath/struct.Vector.html
[`Vec3<f32x4>`]: https://docs.rs/ggmath/latest/ggmath/type.Vec3.html
[`wide`]: https://crates.io/crates/wide

[`no_std`]: https://docs.rust-embedded.org/book/intro/no-std.html
[`libm`]: https://crates.io/crates/libm

[`bytemuck`]: https://crates.io/crates/bytemuck
[`fixed`]: https://crates.io/crates/fixed
[`half`]: https://crates.io/crates/half
[`std`]: https://doc.rust-lang.org/std
[`mint`]: https://crates.io/crates/mint
[`rand`]: https://crates.io/crates/rand
[`serde`]: https://crates.io/crates/serde
[`Serialize`]: https://docs.rs/serde/latest/serde/trait.Serialize.html
[`Deserialize`]: https://docs.rs/serde/latest/serde/trait.Deserialize.html

[`glam`]: https://crates.io/crates/glam
[`ultraviolet`]: https://crates.io/crates/ultraviolet
[From Zero to Geo]: https://www.youtube.com/playlist?list=PLVuwZXwFua-0Ks3rRS4tIkswgUmDLqqRy
[Scratchapixel]: https://www.scratchapixel.com/

[`glam` attribution section]: https://github.com/bitshifter/glam-rs#attribution
