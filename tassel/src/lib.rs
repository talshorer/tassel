mod integer;
mod r#struct;

extern crate self as tassel;

/// A stable hash of a type that's guaranteed to change if and only if the type's ABI changes.
/// Can be used in static asserts with a previously-calculated value to ensure a type's ABI can't change without failing a build.
///
/// # Safety
///
/// A tassel can only be trusted if it is derived by this crate.
pub unsafe trait Tassel {
    const TASSEL: u128;
}

pub use tassel_derive::Tassel;

const fn tassel_digest64(a: u64, b: u64) -> u64 {
    let abytes = a.to_le_bytes();
    let bbytes = b.to_le_bytes();
    let data = [
        abytes[0], bbytes[0], abytes[1], bbytes[1], abytes[2], bbytes[2], abytes[3], bbytes[3],
        abytes[4], bbytes[4], abytes[5], bbytes[5], abytes[6], bbytes[6], abytes[7], bbytes[7],
    ];
    rapidhash::v3::rapidhash_v3(&data)
}

pub const fn __tassel_digest(a: u128, b: u128) -> u128 {
    let lo = tassel_digest64((a & 0xffffffffffffffff) as _, (b & 0xffffffffffffffff) as _);
    let hi = tassel_digest64((a >> 64) as _, (b >> 64) as _);
    (lo as u128) | ((hi as u128) << 64)
}
