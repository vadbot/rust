//@ compile-flags: -Cdebuginfo=2 -Copt-level=3 -Cpanic=abort
//@ needs-llvm-components: bpf
//@ only-bpf

#![feature(btf_relocations)]
#![no_main]
#![no_std]

use core::intrinsics::bpf::{btf_field_byte_offset, btf_preserve_struct_access_index};

#[btf_relocatable]
#[repr(C)]
pub struct Inner {
    pub x: u32,
    pub y: u64,
}

#[btf_relocatable]
#[repr(C)]
pub union Payload {
    pub word: u64,
    pub half: u32,
}

#[btf_relocatable]
#[repr(C)]
pub struct Outer {
    pub pad: u32,
    pub inner: Inner,
    pub payload: Payload,
}

#[unsafe(no_mangle)]
pub fn field_offset(base: *const Inner) -> u32 {
    unsafe {
        let field = btf_preserve_struct_access_index::<Inner, u32, 1, 1>(base);
        btf_field_byte_offset(field)
    }
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
