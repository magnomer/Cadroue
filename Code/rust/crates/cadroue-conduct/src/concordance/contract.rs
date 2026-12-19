use crate::conduct::ConductStringItem;

#[repr(C)]
pub struct ConcordanceEntryItem {
    pub concordance_entry_action: u8,
    pub concordance_entry_scope: u8,
    pub concordance_entry_gesture: ConductStringItem,
}

#[repr(C)]
pub struct ConcordanceEntriesItem {
    pub concordance_entry_pointer: *const ConcordanceEntryItem,
    pub concordance_entry_count: usize,
}

pub type ConcordanceEntriesSink = unsafe extern "system" fn(isize, *const ConcordanceEntriesItem);
