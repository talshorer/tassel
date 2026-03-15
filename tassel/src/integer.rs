const INTEGER_SALT: u128 = 0x177d74b9209f44dbbfcf5175d54c674b;

const fn integer_tassel<I>(max: u128, min: u128, signed: bool) -> u128 {
    let mut tassel = INTEGER_SALT;
    tassel = crate::__tassel_digest(tassel, std::mem::size_of::<I>() as _);
    tassel = crate::__tassel_digest(tassel, std::mem::align_of::<I>() as _);
    tassel = crate::__tassel_digest(tassel, max);
    tassel = crate::__tassel_digest(tassel, min);
    tassel = crate::__tassel_digest(tassel, signed as u128);
    tassel
}

macro_rules! integer_tassel {
    ($ty: ty) => {
        unsafe impl $crate::Tassel for $ty {
            const TASSEL: u128 =
                integer_tassel::<$ty>(<$ty>::MAX as _, <$ty>::MIN as _, <$ty>::MIN != 0);
        }
    };
}

integer_tassel!(i8);
integer_tassel!(u8);
integer_tassel!(i16);
integer_tassel!(u16);
integer_tassel!(i32);
integer_tassel!(u32);
integer_tassel!(i64);
integer_tassel!(u64);
integer_tassel!(i128);
integer_tassel!(u128);

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::Tassel;

    #[test]
    fn unique_integer_tassel() {
        const INTEGER_TASSLES: &[u128] = &[
            i8::TASSEL,
            u8::TASSEL,
            i16::TASSEL,
            u16::TASSEL,
            i32::TASSEL,
            u32::TASSEL,
            i64::TASSEL,
            u64::TASSEL,
            i128::TASSEL,
            u128::TASSEL,
        ];
        let as_set: HashSet<u128> = HashSet::from_iter(INTEGER_TASSLES.iter().map(|p| *p));
        assert_eq!(as_set.len(), INTEGER_TASSLES.len());
    }
}
