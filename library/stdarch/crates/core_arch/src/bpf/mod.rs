// unsafe extern "llvm-intrinsic" {
//     #[link_name = "llvm.preserve.struct.access.index.p0.p0"]
//     fn preserve_struct_access_index_(base: *const (), gep_index: u32, di_index: u32) -> *const ();
//     #[link_name = "llvm.preserve.union.access.index.p0.p0"]
//     fn preserve_union_access_index_(base: *const (), di_index: u32) -> *const ();
//     #[link_name = "llvm.preserve.array.access.index.p0.p0"]
//     fn preserve_array_access_index_(base: *const (), dimension: u32, index: u32) -> *const ();
//     #[link_name = "llvm.bpf.preserve.field.info.p0"]
//     fn preserve_field_info_(field: *const (), kind: u64) -> u32;
// }

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_preserve_struct_access_index<
    Base,
    Field,
    const GEP_INDEX: u32,
    const DI_INDEX: u32,
>(
    base: *const Base,
) -> *const Field {
    preserve_struct_access_index_(base.cast(), GEP_INDEX, DI_INDEX).cast()
}

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_preserve_union_access_index<Base, Field, const DI_INDEX: u32>(
    base: *const Base,
) -> *const Field {
    preserve_union_access_index_(base.cast(), DI_INDEX).cast()
}

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_preserve_array_access_index<
    Base,
    Field,
    const DIMENSION: u32,
    const INDEX: u32,
>(
    base: *const Base,
) -> *const Field {
    preserve_array_access_index_(base.cast(), DIMENSION, INDEX).cast()
}

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_field_byte_offset<Field>(field: *const Field) -> u32 {
    const BTF_INFO_BYTE_OFFSET: u64 = 0;
    preserve_field_info_(field.cast(), BTF_INFO_BYTE_OFFSET)
}

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_field_byte_size<Field>(field: *const Field) -> u32 {
    const BTF_INFO_BYTE_SIZE: u64 = 1;
    preserve_field_info_(field.cast(), BTF_INFO_BYTE_SIZE)
}

#[inline]
#[unstable(feature = "stdarch_bpf_btf_relocations", issue = "none")]
pub unsafe fn btf_field_exists<Field>(field: *const Field) -> u32 {
    const BTF_INFO_EXISTS: u64 = 2;
    preserve_field_info_(field.cast(), BTF_INFO_EXISTS)
}
