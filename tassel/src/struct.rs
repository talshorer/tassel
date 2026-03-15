use crate::Tassel;

unsafe impl Tassel for () {
    const TASSEL: u128 = 0xfada8397178a41c9bc373299402fe2fe;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    macro_rules! test_tassel_struct {
        ($name: ident, $t1: ty, $op: tt, $t2: ty) => {
            #[expect(dead_code)]
            const $name: () = const {
                assert!(<$t1 as Tassel>::TASSEL $op <$t2 as Tassel>::TASSEL)
            };
        };
    }

    macro_rules! test_tassel_eq {
        ($name: ident, $t1: ty, $t2: ty) => {
            test_tassel_struct!($name, $t1, ==, $t2);
        };
    }

    macro_rules! test_tassel_ne {
        ($name: ident, $t1: ty, $t2: ty) => {
            test_tassel_struct!($name, $t1, !=, $t2);
        };
    }

    #[derive(Tassel)]
    struct Unit1;

    test_tassel_eq!(NAMED_UNIT_EQUALS_UNIT, (), Unit1);

    #[derive(Tassel)]
    struct Unit2;

    test_tassel_eq!(ALL_UNITS_EQUAL, Unit1, Unit2);

    #[repr(transparent)]
    #[derive(Tassel)]
    struct OneU32X1 {
        x: u32,
    }

    test_tassel_eq!(SINGLE_FIELD_SAME_AS_THE_FIELD, OneU32X1, u32);

    #[repr(transparent)]
    #[derive(Tassel)]
    struct OneU32X2 {
        x: u32,
    }

    test_tassel_eq!(SINGLE_SAME_FIELD_SAME_NAME_TRANSPARENT, OneU32X1, OneU32X2);

    #[repr(C)]
    #[derive(Tassel)]
    struct OneU32X3 {
        x: u32,
    }

    test_tassel_eq!(SINGLE_SAME_FIELD_SAME_NAME_C, OneU32X1, OneU32X3);

    #[repr(transparent)]
    #[derive(Tassel)]
    struct OneU32Y {
        y: u32,
    }

    test_tassel_eq!(
        SINGLE_SAME_FIELD_DIFFERENT_NAME_TRANSPARENT,
        OneU32X1,
        OneU32Y
    );

    #[repr(transparent)]
    #[derive(Tassel)]
    struct OneU32Tuple1(u32);

    test_tassel_eq!(SINGLE_SAME_FIELD_TUPLE_TRANSPARENT, OneU32X1, OneU32Tuple1);

    #[repr(C)]
    #[derive(Tassel)]
    struct OneU32Tuple2(u32);

    test_tassel_eq!(SINGLE_SAME_FIELD_TUPLE_C, OneU32X1, OneU32Tuple2);

    #[repr(transparent)]
    #[derive(Tassel)]
    struct OneU64T {
        x: u64,
    }

    test_tassel_ne!(SINGLE_DIFFERENT_FIELD_TRANSPARENT, OneU32X1, OneU64T);

    #[repr(C)]
    #[derive(Tassel)]
    struct OneU64C {
        x: u64,
    }

    test_tassel_ne!(SINGLE_DIFFERENT_FIELD_C, OneU32X1, OneU64C);

    #[repr(C)]
    #[derive(Tassel)]
    struct U32U64XY1 {
        x: u32,
        y: u64,
    }

    #[repr(C)]
    #[derive(Tassel)]
    struct U32U64XY2 {
        x: u32,
        y: u64,
    }

    test_tassel_eq!(MULTI_SAME_FIELDS_SAME_NAMES, U32U64XY1, U32U64XY2);

    #[repr(C)]
    #[derive(Tassel)]
    struct U32U64XZ {
        x: u32,
        z: u64,
    }

    test_tassel_eq!(MULTI_SAME_FIELDS_DIFFERENT_NAMES, U32U64XY1, U32U64XZ);

    #[repr(C)]
    #[derive(Tassel)]
    struct U32U64Tuple(u32, u64);

    test_tassel_eq!(MULTI_SAME_FIELDS_TUPLE, U32U64XY1, U32U64Tuple);

    #[repr(C)]
    #[derive(Tassel)]
    struct U64U32XY {
        x: u64,
        y: u32,
    }

    test_tassel_ne!(
        MULTI_SAME_FIELDS_DIFFERENT_ORDER_STRUCT,
        U32U64XY1,
        U64U32XY
    );

    #[repr(C)]
    #[derive(Tassel)]
    struct U64U32Tuple(u64, u32);

    test_tassel_ne!(
        MULTI_SAME_FIELDS_DIFFERENT_ORDER_TUPLE,
        U32U64XY1,
        U64U32Tuple
    );

    #[repr(C)]
    #[derive(Tassel)]
    struct Composite1 {
        x: U32U64XY1,
        y: U64U32XY,
    }

    #[repr(C)]
    #[derive(Tassel)]
    struct Composite2 {
        x: U32U64XY2,
        y: U64U32Tuple,
    }

    test_tassel_eq!(COMPOSITE_STRUCT, Composite1, Composite2);

    #[repr(C)]
    #[derive(Tassel)]
    struct CompositeTuple(U32U64Tuple, U64U32XY);

    test_tassel_eq!(COMPOSITE_TUPLE, Composite1, CompositeTuple);

    #[repr(C)]
    #[derive(Tassel)]
    struct CompositeDifferent {
        x: U32U64XY2,
        y: U32U64XY2,
    }

    test_tassel_ne!(COMPOSITE_DIFFERENT, Composite1, CompositeDifferent);

    #[repr(C)]
    #[derive(Tassel)]
    struct Twou32 {
        x: u32,
        y: u32,
    }

    test_tassel_ne!(TWO_INTEGERS_DIFFERENT_THAN_ONE, OneU64C, Twou32);
}
