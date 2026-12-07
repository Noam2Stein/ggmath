macro_rules! operation_benches {
    (
        $operation_name:ident,
        libraries = [$($library:tt),* $(,)?],
        objects = $objects:tt,
        element_types = $element_types:tt,
        $f:expr $(,)?
    ) => {
        $($crate::utils::operation_benches!(
            $operation_name,
            library = $library,
            objects = $objects,
            element_types = $element_types,
            $f
        );)*
    };
    (
        $operation_name:ident,
        library = $library:tt,
        objects = [$($object:tt),* $(,)?],
        element_types = $element_types:tt,
        $f:expr $(,)?
    ) => {
        $($crate::utils::operation_benches!(
            $operation_name,
            library = $library,
            object = $object,
            element_types = $element_types,
            $f
        );)*
    };
    (
        $operation_name:ident,
        library = $library:tt,
        object = $object:tt,
        element_types = [$($element_type:tt),* $(,)?],
        $f:expr $(,)?
    ) => {
        $($crate::utils::operation_benches!(
            $operation_name,
            library = $library,
            object = $object,
            element_type = $element_type,
            $f
        );)*
    };

    (
        $operation_name:ident,
        library = $library:tt,
        object = "matrix",
        element_type = $element_type:tt,
        $f:expr
    ) => {
        operation_benches!(
            $operation_name,
            library = $library,
            object = "mat2",
            element_type = $element_type,
            $f
        );
        operation_benches!(
            $operation_name,
            library = $library,
            object = "mat3",
            element_type = $element_type,
            $f
        );
        operation_benches!(
            $operation_name,
            library = $library,
            object = "mat4",
            element_type = $element_type,
            $f
        );
    };
    (
        $operation_name:ident,
        library = $library:tt,
        object = "affine",
        element_type = $element_type:tt,
        $f:expr
    ) => {
        operation_benches!(
            $operation_name,
            library = $library,
            object = "affine2",
            element_type = $element_type,
            $f
        );
        operation_benches!(
            $operation_name,
            library = $library,
            object = "affine3",
            element_type = $element_type,
            $f
        );
    };
    (
        $operation_name:ident,
        library = $library:tt,
        object = "projective",
        element_type = $element_type:tt,
        $f:expr
    ) => {
        operation_benches!(
            $operation_name,
            library = $library,
            object = "proj2",
            element_type = $element_type,
            $f
        );
        operation_benches!(
            $operation_name,
            library = $library,
            object = "proj3",
            element_type = $element_type,
            $f
        );
    };
    (
        $operation_name:ident,
        library = $library:tt,
        object = "rotor",
        element_type = $element_type:tt,
        $f:expr
    ) => {
        operation_benches!(
            $operation_name,
            library = $library,
            object = "rotor3",
            element_type = $element_type,
            $f
        );
    };

    ($operation_name:ident, library = "ggmath", object = "mat2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat2u_f32,
            Object = ggmath::Mat2<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat2a_f32,
            Object = ggmath::Mat2A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat2u_f32x4,
            Object = ggmath::Mat2<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat2u_f64,
            Object = ggmath::Mat2<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat2u_f64x2,
            Object = ggmath::Mat2<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "mat3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat3u_f32,
            Object = ggmath::Mat3<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat3a_f32,
            Object = ggmath::Mat3A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat3u_f32x4,
            Object = ggmath::Mat3<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat3u_f64,
            Object = ggmath::Mat3<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat3u_f64x2,
            Object = ggmath::Mat3<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "mat4", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat4u_f32,
            Object = ggmath::Mat4<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat4a_f32,
            Object = ggmath::Mat4A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat4u_f32x4,
            Object = ggmath::Mat4<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat4u_f64,
            Object = ggmath::Mat4<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_mat4u_f64x2,
            Object = ggmath::Mat4<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "affine2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine2u_f32,
            Object = ggmath::Affine2<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine2a_f32,
            Object = ggmath::Affine2A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine2u_f32x4,
            Object = ggmath::Affine2<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine2u_f64,
            Object = ggmath::Affine2<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine2u_f64x2,
            Object = ggmath::Affine2<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "affine3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine3u_f32,
            Object = ggmath::Affine3<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine3a_f32,
            Object = ggmath::Affine3A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine3u_f32x4,
            Object = ggmath::Affine3<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine3u_f64,
            Object = ggmath::Affine3<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_affine3u_f64x2,
            Object = ggmath::Affine3<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "proj2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj2u_f32,
            Object = ggmath::Proj2<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj2a_f32,
            Object = ggmath::Proj2A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj2u_f32x4,
            Object = ggmath::Proj2<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj2u_f64,
            Object = ggmath::Proj2<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj2u_f64x2,
            Object = ggmath::Proj2<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "proj3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj3u_f32,
            Object = ggmath::Proj3<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj3a_f32,
            Object = ggmath::Proj3A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj3u_f32x4,
            Object = ggmath::Proj3<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj3u_f64,
            Object = ggmath::Proj3<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_proj3u_f64x2,
            Object = ggmath::Proj3<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "rot2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rot2u_f32,
            Object = ggmath::Rot2<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rot2u_f32x4,
            Object = ggmath::Rot2<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rot2u_f64,
            Object = ggmath::Rot2<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rot2u_f64x2,
            Object = ggmath::Rot2<wide::f64x2>,
            $f
        );
    };
    ($operation_name:ident, library = "ggmath", object = "rotor3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rotor3u_f32,
            Object = ggmath::Rotor3<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rotor3a_f32,
            Object = ggmath::Rotor3A<f32>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rotor3u_f32x4,
            Object = ggmath::Rotor3<wide::f32x4>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rotor3u_f64,
            Object = ggmath::Rotor3<f64>,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = ggmath_rotor3u_f64x2,
            Object = ggmath::Rotor3<wide::f64x2>,
            $f
        );
    };

    ($operation_name:ident, library = "glam", object = "mat2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat2a_f32,
            Object = glam::Mat2,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat2u_f64,
            Object = glam::DMat2,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "mat3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat3u_f32,
            Object = glam::Mat3,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat3a_f32,
            Object = glam::Mat3A,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat3u_f64,
            Object = glam::DMat3,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "mat4", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat4a_f32,
            Object = glam::Mat4,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_mat4u_f64,
            Object = glam::DMat4,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "affine2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_affine2a_f32,
            Object = glam::Affine2,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_affine2u_f64,
            Object = glam::DAffine2,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "affine3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_affine3u_f32,
            Object = glam::Affine3,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_affine3a_f32,
            Object = glam::Affine3A,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_affine3u_f64,
            Object = glam::DAffine3,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "proj2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_proj2u_f32,
            Object = glam::Mat3,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_proj2a_f32,
            Object = glam::Mat3A,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_proj2u_f64,
            Object = glam::DMat3,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "proj3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_proj3a_f32,
            Object = glam::Mat4,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_proj3u_f64,
            Object = glam::DMat4,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "rot2", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_rot2u_f32,
            Object = glam::Vec2,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_rot2u_f64,
            Object = glam::DVec2,
            $f
        );
    };
    ($operation_name:ident, library = "glam", object = "rotor3", element_type = "float", $f:expr) => {
        operation_benches!(
            $operation_name,
            name_prefix = glam_rotor3a_f32,
            Object = glam::Quat,
            $f
        );
        operation_benches!(
            $operation_name,
            name_prefix = glam_rotor3u_f64,
            Object = glam::DQuat,
            $f
        );
    };

    (
        $operation_name:ident,
        library = $library:tt,
        object = $object:tt,
        element_type = $element_type:tt,
        $f:expr $(,)?
    ) => {
        core::compile_error!("unsupported combination of `library`, `object` and `element_type`");
    };

    (
        $operation_name:ident,
        name_prefix = $name_prefix:ident,
        Object = $Object:ty,
        $f:expr $(,)?
    ) => {
        pastey::paste! {
            $crate::utils::bench!(
                [<$name_prefix _ $operation_name>],
                {
                    type Object = $Object;

                    $f
                }
            );
        }
    };
}
pub(crate) use operation_benches;
