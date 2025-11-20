use std::sync::OnceLock;

use mmtk::vm:VMBinding;
use mmtk::MMTK;
use mmtk::util::opaque_pointer::*;

mod api;

pub struct VirgilRT;
struct Scanning;
struct Collection;
struct ActivePlan;
struct ReferenceGlue;

impl VMBinding for VirgilRT {
    type VMObjectModel = ObjectModel;
    type VMScanning = Scanning;
    type VMCollection = Collection;
    type VMActivePlan = ActivePlan;
    type VMReferenceGlue = ReferenceGlue;
    type VMSlot = mmtk::vm::slot::SimpleSlot;
    type VMMemorySlice = mmtk::vm::slot::UnimplementedMemorySlice;

    const MAX_ALIGNMENT: usize = todo!("get this from Pointer.SIZE");
}

impl ActivePlan<VirgilRT> for VMActivePlan {
    fn number_of_mutators() -> usize {
        unimplemented!()
    }

    fn is_mutator(_tls: VMThread) -> bool {
        // FIXME somehow actually check that the thread is a mutator. For now, it might be
        // easier to just treat all threads that we have access to as mutators.
        true
    }

    fn mutator(_tls: VMMutatorThread) -> &'static mut Mutator<VirgilRT> {
        unimplemented!()
    }

    fn mutators<'a>() -> Box<dyn Iterator<Item = &'a mut Mutator<VirgilRT>> + 'a> {
        unimplemented!()
    }
}

static OBJECT_REF_OFFSET = todo!("not sure what this is yet, TODO: check docs");

impl VirgilRT {
    pub fn object_start_to_ref(start: Address) -> ObjectReference {
        unsafe {
            ObjectReference::from_raw_address_unchecked(
                start + OBJECT_REF_OFFSET,
            )
        }
    }
}

pub static SINGLETON: OnceLock<Box<MMTK<VirgilRT>>> = OnceLock::new();
fn mmtk() -> &'static MMTK<VirgilRT> { SINGLETON.get().unwrap() }
