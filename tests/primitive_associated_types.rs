use ggmath::{PrimitiveSigned, Vec3};

fn _test_associated_type_cycle<T: PrimitiveSigned>(x: Vec3<T>) -> Vec3<T> {
    x.cast_unsigned().cast_signed()
}
