macro_rules! bench_for_types {
    // This is the only public arm. All other arms are internal helpers.
    (
        $name:ident,
        $f:expr
        $(, work_factor = $work_factor:expr)?
        $(, {$($library:ident),*}::{$($object:tt),*}::{$($element:tt),*})*
        $(,)?
    ) => {
        $crate::utils::bench_for_types!(
            args = ($name, $f $(, work_factor = $work_factor)?),
            $({$($library),*}::{$($object),*}::{$($element),*},)*
        );
    };

    (
        args = $args:tt,
        $({$($library:ident),*}::{$($object:tt),*}::{$($element:tt),*},)*
    ) => {
        $($crate::utils::bench_for_types!(
            libraries = [$($library),*],
            objects = [$($object),*],
            elements = [$($element),*],
            args = $args
        );)*
    };
    (
        libraries = [$($library:tt),*],
        objects = $objects:tt,
        elements = $elements:tt,
        args = $args:tt
    ) => {
        $($crate::utils::bench_for_types!(
            library = $library,
            objects = $objects,
            elements = $elements,
            args = $args
        );)*
    };
    (
        library = $library:tt,
        objects = [$($object:tt),*],
        elements = $elements:tt,
        args = $args:tt
    ) => {
        $($crate::utils::bench_for_types!(
            library = $library,
            object = $object,
            elements = $elements,
            args = $args
        );)*
    };
    (
        library = $library:tt,
        object = $object:tt,
        elements = [$($element:tt),*],
        args = $args:tt
    ) => {
        $($crate::utils::bench_for_types!(
            library = $library,
            object = $object,
            element = $element,
            args = $args
        );)*
    };

    (library = $library:tt, object = vector, element = $element:tt, args = $args:tt) => {
        bench_for_types!(library = $library, object = vec2, element = $element, args = $args);
        bench_for_types!(library = $library, object = vec3, element = $element, args = $args);
        bench_for_types!(library = $library, object = vec4, element = $element, args = $args);
    };
    (library = $library:tt, object = matrix, element = $element:tt, args = $args:tt) => {
        bench_for_types!(library = $library, object = mat2, element = $element, args = $args);
        bench_for_types!(library = $library, object = mat3, element = $element, args = $args);
        bench_for_types!(library = $library, object = mat4, element = $element, args = $args);
    };
    (library = $library:tt, object = affine, element = $element:tt, args = $args:tt) => {
        bench_for_types!(library = $library, object = affine2, element = $element, args = $args);
        bench_for_types!(library = $library, object = affine3, element = $element, args = $args);
    };
    (library = $library:tt, object = projective, element = $element:tt, args = $args:tt) => {
        bench_for_types!(library = $library, object = proj2, element = $element, args = $args);
        bench_for_types!(library = $library, object = proj3, element = $element, args = $args);
    };
    (library = $library:tt, object = rotor, element = $element:tt, args = $args:tt) => {
        bench_for_types!(library = $library, object = rotor3, element = $element, args = $args);
    };

    (library = ggmath, object = mat2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_mat2u_f32,
            Object = ggmath::Mat2<f32>,
            Vector = ggmath::Vec2<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat2a_f32,
            Object = ggmath::Mat2A<f32>,
            Vector = ggmath::Vec2A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat2u_f32x4,
            Object = ggmath::Mat2<wide::f32x4>,
            Vector = ggmath::Vec2<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat2u_f64,
            Object = ggmath::Mat2<f64>,
            Vector = ggmath::Vec2<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat2u_f64x2,
            Object = ggmath::Mat2<wide::f64x2>,
            Vector = ggmath::Vec2<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = mat3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_mat3u_f32,
            Object = ggmath::Mat3<f32>,
            Vector = ggmath::Vec3<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat3a_f32,
            Object = ggmath::Mat3A<f32>,
            Vector = ggmath::Vec3A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat3u_f32x4,
            Object = ggmath::Mat3<wide::f32x4>,
            Vector = ggmath::Vec3<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat3u_f64,
            Object = ggmath::Mat3<f64>,
            Vector = ggmath::Vec3<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat3u_f64x2,
            Object = ggmath::Mat3<wide::f64x2>,
            Vector = ggmath::Vec3<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = mat4, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_mat4u_f32,
            Object = ggmath::Mat4<f32>,
            Vector = ggmath::Vec4<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat4a_f32,
            Object = ggmath::Mat4A<f32>,
            Vector = ggmath::Vec4A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat4u_f32x4,
            Object = ggmath::Mat4<wide::f32x4>,
            Vector = ggmath::Vec4<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat4u_f64,
            Object = ggmath::Mat4<f64>,
            Vector = ggmath::Vec4<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_mat4u_f64x2,
            Object = ggmath::Mat4<wide::f64x2>,
            Vector = ggmath::Vec4<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = affine2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_affine2u_f32,
            Object = ggmath::Affine2<f32>,
            Vector = ggmath::Vec2<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine2a_f32,
            Object = ggmath::Affine2A<f32>,
            Vector = ggmath::Vec2A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine2u_f32x4,
            Object = ggmath::Affine2<wide::f32x4>,
            Vector = ggmath::Vec2<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine2u_f64,
            Object = ggmath::Affine2<f64>,
            Vector = ggmath::Vec2<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine2u_f64x2,
            Object = ggmath::Affine2<wide::f64x2>,
            Vector = ggmath::Vec2<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = affine3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_affine3u_f32,
            Object = ggmath::Affine3<f32>,
            Vector = ggmath::Vec3<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine3a_f32,
            Object = ggmath::Affine3A<f32>,
            Vector = ggmath::Vec3A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine3u_f32x4,
            Object = ggmath::Affine3<wide::f32x4>,
            Vector = ggmath::Vec3<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine3u_f64,
            Object = ggmath::Affine3<f64>,
            Vector = ggmath::Vec3<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_affine3u_f64x2,
            Object = ggmath::Affine3<wide::f64x2>,
            Vector = ggmath::Vec3<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = proj2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_proj2u_f32,
            Object = ggmath::Proj2<f32>,
            Vector = ggmath::Vec2<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj2a_f32,
            Object = ggmath::Proj2A<f32>,
            Vector = ggmath::Vec2A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj2u_f32x4,
            Object = ggmath::Proj2<wide::f32x4>,
            Vector = ggmath::Vec2<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj2u_f64,
            Object = ggmath::Proj2<f64>,
            Vector = ggmath::Vec2<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj2u_f64x2,
            Object = ggmath::Proj2<wide::f64x2>,
            Vector = ggmath::Vec2<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = proj3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_proj3u_f32,
            Object = ggmath::Proj3<f32>,
            Vector = ggmath::Vec3<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj3a_f32,
            Object = ggmath::Proj3A<f32>,
            Vector = ggmath::Vec3A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj3u_f32x4,
            Object = ggmath::Proj3<wide::f32x4>,
            Vector = ggmath::Vec3<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj3u_f64,
            Object = ggmath::Proj3<f64>,
            Vector = ggmath::Vec3<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_proj3u_f64x2,
            Object = ggmath::Proj3<wide::f64x2>,
            Vector = ggmath::Vec3<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = rot2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_rot2u_f32,
            Object = ggmath::Rot2<f32>,
            Vector = ggmath::Vec2<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rot2u_f32x4,
            Object = ggmath::Rot2<wide::f32x4>,
            Vector = ggmath::Vec2<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rot2u_f64,
            Object = ggmath::Rot2<f64>,
            Vector = ggmath::Vec2<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rot2u_f64x2,
            Object = ggmath::Rot2<wide::f64x2>,
            Vector = ggmath::Vec2<wide::f64x2>,
            args = $args
        );
    };
    (library = ggmath, object = rotor3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = ggmath_rotor3u_f32,
            Object = ggmath::Rotor3<f32>,
            Vector = ggmath::Vec3<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rotor3a_f32,
            Object = ggmath::Rotor3A<f32>,
            Vector = ggmath::Vec3A<f32>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rotor3u_f32x4,
            Object = ggmath::Rotor3<wide::f32x4>,
            Vector = ggmath::Vec3<wide::f32x4>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rotor3u_f64,
            Object = ggmath::Rotor3<f64>,
            Vector = ggmath::Vec3<f64>,
            args = $args
        );
        bench_for_types!(
            name_prefix = ggmath_rotor3u_f64x2,
            Object = ggmath::Rotor3<wide::f64x2>,
            Vector = ggmath::Vec3<wide::f64x2>,
            args = $args
        );
    };

    (library = glam, object = mat2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_mat2a_f32,
            Object = glam::Mat2,
            Vector = glam::Vec2,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_mat2u_f64,
            Object = glam::DMat2,
            Vector = glam::DVec2,
            args = $args
        );
    };
    (library = glam, object = mat3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_mat3u_f32,
            Object = glam::Mat3,
            Vector = glam::Vec3,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_mat3a_f32,
            Object = glam::Mat3A,
            Vector = glam::Vec3A,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_mat3u_f64,
            Object = glam::DMat3,
            Vector = glam::DVec3,
            args = $args
        );
    };
    (library = glam, object = mat4, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_mat4a_f32,
            Object = glam::Mat4,
            Vector = glam::Vec4,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_mat4u_f64,
            Object = glam::DMat4,
            Vector = glam::DVec4,
            args = $args
        );
    };
    (library = glam, object = affine2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_affine2a_f32,
            Object = glam::Affine2,
            Vector = glam::Vec2,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_affine2u_f64,
            Object = glam::DAffine2,
            Vector = glam::DVec2,
            args = $args
        );
    };
    (library = glam, object = affine3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_affine3u_f32,
            Object = glam::Affine3,
            Vector = glam::Vec3,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_affine3a_f32,
            Object = glam::Affine3A,
            Vector = glam::Vec3A,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_affine3u_f64,
            Object = glam::DAffine3,
            Vector = glam::DVec3,
            args = $args
        );
    };
    (library = glam, object = proj2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_proj2u_f32,
            Object = glam::Mat3,
            Vector = glam::Vec2,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_proj2a_f32,
            Object = glam::Mat3A,
            Vector = glam::Vec2,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_proj2u_f64,
            Object = glam::DMat3,
            Vector = glam::DVec2,
            args = $args
        );
    };
    (library = glam, object = proj3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_proj3a_f32,
            Object = glam::Mat4,
            Vector = glam::Vec3A,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_proj3u_f64,
            Object = glam::DMat4,
            Vector = glam::DVec3,
            args = $args
        );
    };
    (library = glam, object = rot2, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_rot2u_f32,
            Object = glam::Vec2,
            Vector = glam::Vec2,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_rot2u_f64,
            Object = glam::DVec2,
            Vector = glam::DVec2,
            args = $args
        );
    };
    (library = glam, object = rotor3, element = float, args = $args:tt) => {
        bench_for_types!(
            name_prefix = glam_rotor3a_f32,
            Object = glam::Quat,
            Vector = glam::Vec3A,
            args = $args
        );
        bench_for_types!(
            name_prefix = glam_rotor3u_f64,
            Object = glam::DQuat,
            Vector = glam::DVec3,
            args = $args
        );
    };

    (library = $_library:tt, object = $_object:tt, element = $_element:tt, args = $_args:tt) => {
        core::compile_error!("unsupported combination of `library`, `object` and `element`");
    };

    (
        name_prefix = $name_prefix:ident,
        Object = $Object:ty,
        Vector = $Vector:ty,
        args = ($name:ident, $f:expr $(, $($args:tt)*)?)
    ) => {
        pastey::paste! {
            $crate::utils::bench!(
                [<$name_prefix _ $name>],
                {
                    #[allow(dead_code)]
                    type Object = $Object;
                    #[allow(dead_code)]
                    type Vector = $Vector;

                    $f
                }
                $(, $($args)*)?
            );
        }
    };
}
pub(crate) use bench_for_types;
