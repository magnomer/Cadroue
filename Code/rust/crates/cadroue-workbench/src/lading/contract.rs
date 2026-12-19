use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::depot::DepotEntrance;
use cadroue_application::lading::LadingEntrance as LadingFolder;
use cadroue_application::mintage::MintageEntrance;
use cadroue_application::picket::PicketEntrance;
use cadroue_application::wayfinder::WayfinderEntrance;

pub use crate::lading::LadingRack;

pub type LadingNoticePort = Box<dyn Fn(u64) + Send>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LadingRefusal {
    LadingRefusalUnavailability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LadingRelayRefusal {
    LadingRelayAbsence,
    LadingRelayRejection,
    LadingRelayConflict,
    LadingRelayOmission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LadingRelayLevel {
    LadingRelayInfo,
    LadingRelayCaution,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LadingRelayEvent {
    LadingRelayAddition {
        lading_event_name: String,
        lading_event_title: String,
    },
    LadingRelayTakeover {
        lading_event_name: String,
        lading_event_title: String,
    },
    LadingRelayConflict {
        lading_event_name: String,
        lading_event_title: String,
    },
    LadingRelayRejection {
        lading_event_name: String,
    },
    LadingRelayAbsence {
        lading_event_name: String,
    },
    LadingRelayDischarge {
        lading_event_count: usize,
    },
    LadingRelaySource {
        lading_event_count: usize,
        lading_event_title: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LadingRelayTrace {
    pub lading_trace_level: LadingRelayLevel,
    pub lading_trace_event: LadingRelayEvent,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingRelaySummary {
    pub lading_summary_count: usize,
    pub lading_summary_trace: Vec<LadingRelayTrace>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingRelayComposition {
    pub lading_relay_title: BTreeMap<[u8; 16], String>,
    pub lading_relay_item: Vec<([u8; 16], Vec<String>, [u8; 16])>,
    pub lading_relay_source: Vec<([u8; 16], Vec<String>, bool)>,
    pub lading_relay_output: Vec<([u8; 16], [u8; 16], [u8; 16], String)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingRelayState {
    pub lading_relay_receipt: BTreeSet<[u8; 16]>,
    pub lading_relay_omission: BTreeSet<[u8; 16]>,
    pub lading_relay_notice: BTreeMap<[u8; 16], LadingRelayRefusal>,
    pub lading_relay_batch: BTreeSet<[u8; 16]>,
    pub lading_relay_trail: BTreeMap<([u8; 16], String), BTreeSet<[u8; 16]>>,
    pub lading_relay_provenance: BTreeMap<[u8; 16], Vec<Option<[u8; 16]>>>,
    pub lading_relay_discharge: BTreeSet<[u8; 16]>,
    pub lading_relay_activity: bool,
    pub lading_relay_backlog: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingSelection {
    pub lading_selection: Vec<u64>,
    pub lading_preview: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LadingEntry {
    pub lading_entry_number: u64,
    pub lading_entry_path: String,
    pub lading_entry_batch: [u8; 16],
    pub lading_entry_seal: bool,
    pub lading_entry_delivery: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingSnapshot {
    pub lading_snapshot_entries: Vec<LadingEntry>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LadingReading {
    pub lading_reading_number: Option<u64>,
    pub lading_reading_entries: Vec<LadingEntry>,
    pub lading_reading_removal: Vec<String>,
}

pub struct LadingWatcher {
    pub lading_picket: PicketEntrance,
}

pub trait LadingContract {
    fn lading_create(
        &self,
        wayfinder_entrance: WayfinderEntrance,
        lading_folder: LadingFolder,
        lading_depot: DepotEntrance,
        mintage_entrance: MintageEntrance,
    ) -> LadingRack;

    fn lading_attachment_start(
        &self,
        lading_rack: &mut LadingRack,
        lading_watcher: LadingWatcher,
        lading_notice: LadingNoticePort,
    ) -> bool;

    fn lading_origin_read(
        &self,
        lading_rack: &LadingRack,
    ) -> BTreeMap<[u8; 16], BTreeMap<String, [u8; 16]>>;

    fn lading_tab_add(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]);

    fn lading_tab_remove(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]);

    fn lading_read(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
    ) -> Result<Option<LadingReading>, LadingRefusal>;

    fn lading_pending_clear(&self, lading_rack: &mut LadingRack, lading_tab: [u8; 16]);

    fn lading_selection_read(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
    ) -> LadingSelection;

    fn lading_selection_save(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_selection: LadingSelection,
    );

    fn lading_dispatch_read<'rack>(
        &self,
        lading_rack: &'rack LadingRack,
        lading_tab: [u8; 16],
    ) -> (LadingSnapshot, Option<&'rack str>);

    fn lading_add(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> Result<Option<(LadingReading, bool)>, LadingRefusal>;

    fn lading_remove(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_numbers: &[u64],
    ) -> Result<Option<LadingReading>, LadingRefusal>;

    fn lading_clear(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
    ) -> Result<Option<LadingReading>, LadingRefusal>;

    fn lading_drop_check(
        &self,
        lading_rack: &LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> bool;

    fn lading_relay_run(
        &self,
        lading_rack: &mut LadingRack,
        lading_relay_composition: &LadingRelayComposition,
    ) -> LadingRelaySummary;

    fn lading_delivery_apply(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_path: &str,
        lading_batch: [u8; 16],
    ) -> Result<bool, LadingRelayRefusal>;

    fn lading_source_remove(
        &self,
        lading_rack: &mut LadingRack,
        lading_tab: [u8; 16],
        lading_paths: &[String],
    ) -> usize;

    fn lading_cohort_read(&self, lading_rack: &LadingRack) -> Vec<([u8; 16], [u8; 16])>;

    fn lading_path_check(&self, lading_rack: &LadingRack, lading_path: &str) -> bool;
}
