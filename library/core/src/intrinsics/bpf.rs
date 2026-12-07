/// Returns the offset of the given `field` in its BTF-relocatable base type.
#[rustc_intrinsic]
pub unsafe fn btf_field_byte_offset<Field>(field: *const Field) -> u32;

/// Returns the size of the given `field` in bytes.
#[rustc_intrinsic]
pub unsafe fn btf_field_byte_size<Field>(field: *const Field) -> u32;

/// Checks whether the given `field` exists in its BTF-relocatable base type.
#[rustc_intrinsic]
pub unsafe fn btf_field_exists<Field>(field: *const Field) -> bool;

/// Hints the compiler to emit the BTF relocation for the given `base` array
/// with the `DIMENSION`, `INDEX` and the `Field` type.
#[rustc_intrinsic]
pub unsafe fn btf_preserve_array_access_index<Base, Field, const DIMENSION: u32, const INDEX: u32>(
    base: *const Base,
) -> *const Field;

/// Hints the compiler to emit the BTF relocation for the given `base` struct
/// with the `FIELD_INDEX` in debug info and the `Field` type.
#[rustc_intrinsic]
pub unsafe fn btf_preserve_struct_access_index<Base, Field, const FIELD_INDEX: u32>(
    base: *const Base,
) -> *const Field;

/// Hints the compiler to emit the BTF relocation for the given `base` union
/// with the `FIELD_INDEX` in debug info and the `Field` type.
#[rustc_intrinsic]
pub unsafe fn btf_preserve_union_access_index<Base, Field, const FIELD_INDEX: u32>(
    base: *const Base,
) -> *const Field;
