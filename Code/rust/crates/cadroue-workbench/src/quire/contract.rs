use alloc::{string::String, vec::Vec};
use cadroue_application::mintage::MintageEntrance;

pub use crate::quire::QuireSession;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuireKind {
    QuireKindDivision,
    QuireKindEdit,
    QuireKindFix,
    QuireKindAudio,
    QuireKindConversion,
    QuireKindMerger,
    QuireKindChannel,
    QuireKindBatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuireTab {
    pub quire_identity: [u8; 16],
    pub quire_kind: QuireKind,
    pub quire_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuireSeed {
    pub quire_seed_kind: QuireKind,
    pub quire_seed_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuireTitle {
    pub quire_tab: QuireTab,
    pub quire_ordinal: Option<u32>,
    pub quire_selection: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuireRefusal {
    QuireRefusalAbsence,
    QuireRefusalUnavailability,
}

pub trait QuireContract {
    fn quire_create(&self, quire_mintage: MintageEntrance) -> QuireSession;

    fn quire_titles_read(&self, quire_session: &QuireSession) -> Vec<QuireTitle>;

    fn quire_selection_read(&self, quire_session: &QuireSession) -> Option<[u8; 16]>;

    fn quire_kind_read(
        &self,
        quire_session: &QuireSession,
        quire_identity: [u8; 16],
    ) -> Option<QuireKind>;

    fn quire_channels_read(&self, quire_session: &QuireSession) -> Vec<[u8; 16]>;

    fn quire_select(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
    ) -> Result<bool, QuireRefusal>;

    fn quire_add(
        &self,
        quire_session: &mut QuireSession,
        quire_kind: QuireKind,
    ) -> Result<[u8; 16], QuireRefusal>;

    fn quire_remove(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
    ) -> Result<QuireKind, QuireRefusal>;

    fn quire_name_change(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
        quire_input: Option<String>,
    ) -> Result<bool, QuireRefusal>;

    fn quire_tab_move(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
        quire_index: usize,
    ) -> Result<bool, QuireRefusal>;

    fn quire_tab_clear(&self, quire_session: &mut QuireSession) -> Vec<(QuireKind, [u8; 16])>;

    fn quire_tab_restore(
        &self,
        quire_session: &mut QuireSession,
        quire_seeds: &[QuireSeed],
        quire_index: usize,
    ) -> Result<Vec<[u8; 16]>, QuireRefusal>;
}
