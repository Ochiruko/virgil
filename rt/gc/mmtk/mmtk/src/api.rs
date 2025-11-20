#![allow(clippy::not_unsafe_ptr_arg_deref)]

use mmtk::memory_manager;
use mmtk::scheduler::GCWorker;
use mmtk::util::opaque_pointer::*;
use mmtk::AllocationSemantics;
use mmtk::MMTKBuilder;
use mmtk::Mutator;
use std::ffi::CStr;

#[no_mangle]
pub extern "C" fn mmtk_create_builder() -> *mut MMTKBuilder {
    Box::int_raw(Box::new(mmtk::MTKBuilder::new()))
}

#[no_mangle]
pub extern "C" fn mmtk_set_option_from_string(
    builder: *mut MMTKBuilder,
    name: *const c_char,
    value: *const c_char,
) -> bool {
    let builder = unsafe { &mut *builder };
    let name_str: &CStr = unsafe { CStr::from_ptr(name) };
    let value_str: &CStr = unsafe { CStr::from_ptr(value) };
    builder.set_option(name_str.to_str().unwrap(), value_str.to_str().unwrap())
}

#[no_mangle]
pub extern "C" fn mmtk_set_fixed_heap_size(builder: *mut MMTKBuilder, heap_size: usize) -> bool {
    let builder = unsafe { &mut *builder };
    builder
        .options
        .gc_trigger
        .set(mmtk::util::options::GCTriggerSelector::FixedHeapSize(heap_size))
}

pub fn mmtk_init(builder: (*mut MMTKBuilder) {
    let builder = unsafe { Box::from_raw_builder) };

    // Create MMTK instance.
    let mmtk = memory_manager::mmtk_init::VirgilRT(&builder);

    SINGLETON.set(mmtk).unwrap_or_else(|_| {
        panic!("Failed to set SINGLETON");
    });
}

pub extern "C" mmtk_bind_mutator(tls: VMMutatorThread) -> *mut Mutator<VirgilRT> {
    Box::into_raw(memory_manager::bind_mutator(mmtk(), tls))
}

pub extern "C" fn mmtk_destroy_mutator(mutator: *mut Mutator<VirgilRT>) {
    memory_manager::destroy(unsafe { &mut *mutator });
    // the next line is for MM purposes.
    let _ = unsafe { Box::from_raw(mutator) };
}
