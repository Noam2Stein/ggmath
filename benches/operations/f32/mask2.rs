use ggmath::{Mask2, Vec2};
use wide::f32x4;

use crate::bench;

bench!(
    all,
    (unaligned, Mask2::<f32>::all),
    (unaligned_glam, glam::BVec2::all),
    (x4_unaligned, Vec2::<f32x4>::all),
);

bench!(
    any,
    (unaligned, Mask2::<f32>::any),
    (unaligned_glam, glam::BVec2::any),
    (x4_unaligned, Vec2::<f32x4>::any),
);

bench!(
    select,
    (unaligned, Mask2::<f32>::select),
    (unaligned_glam, glam::Vec2::select),
    (x4_unaligned, Vec2::<f32x4>::select::<f32x4>),
);
