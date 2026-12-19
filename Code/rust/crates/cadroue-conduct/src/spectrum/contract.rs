use crate::conduct::ConductStringItem;

#[repr(C)]
pub struct SpectrumEntryItem {
    pub spectrum_entry_key: ConductStringItem,
    pub spectrum_stock_flag: u8,
    pub spectrum_removable_flag: u8,
    pub spectrum_color_pointer: *const ConductStringItem,
    pub spectrum_color_count: usize,
}

#[repr(C)]
pub struct SpectrumCollectionItem {
    pub spectrum_collection_folder: ConductStringItem,
    pub spectrum_entry_pointer: *const SpectrumEntryItem,
    pub spectrum_entry_count: usize,
}

#[repr(C)]
pub struct SpectrumColorsItem {
    pub spectrum_color_pointer: *const ConductStringItem,
    pub spectrum_color_count: usize,
}

pub type SpectrumCollectionSink = unsafe extern "system" fn(isize, *const SpectrumCollectionItem);
pub type SpectrumColorsSink = unsafe extern "system" fn(isize, *const SpectrumColorsItem);
