use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicUsize};

use crate::cantle::contract::CantlePiece;
use crate::chandler::contract::{ChandlerDrain, ChandlerMode, ChandlerNotice, ChandlerReport};
use crate::footage::contract::{FootageDrain, FootageReport, FootageSourceAnswer, FootageStream};
use crate::foreman::contract::{ForemanDrain, ForemanRunnerNotice};
use crate::milestone::contract::{MilestoneDrain, MilestoneNotice, MilestoneReport};
use crate::roundsman::contract::{RoundsmanDrain, RoundsmanReading, RoundsmanReport};
use crate::salve::contract::{SalveDrain, SalveNotice, SalveReport};
use crate::seismograph::contract::{SeismographDrain, SeismographNotice, SeismographReport};
use crate::sortie::contract::{SortieDrain, SortieWorkReceipt};
use crate::watchman::contract::{WatchmanDrain, WatchmanExit, WatchmanReport};

use super::AtelierNoticePort;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtelierTrack {
    pub atelier_track_index: u32,
    pub atelier_track_stream: FootageStream,
    pub atelier_track_coding: Option<String>,
    pub atelier_track_selection: bool,
    pub atelier_track_availability: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtelierTrackReading {
    pub atelier_track_opening: u64,
    pub atelier_track_inheritance: bool,
    pub atelier_track_list: Vec<AtelierTrack>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtelierTrackAnswer {
    AtelierTrackAcceptance(AtelierTrackReading),
    AtelierTrackRejection(AtelierTrackReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtelierTrackReason {
    AtelierTrackEmptiness,
    AtelierTrackExclusion,
    AtelierTrackStasis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtelierRefusal {
    AtelierRefusalAbsence,
    AtelierRefusalStaleness,
    AtelierRefusalRule,
}

pub struct AtelierCell {
    pub(in crate::atelier) atelier_occupancy: AtomicBool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WatchmanWakeEvent {
    WatchmanWakeFraction(u64),
    WatchmanWakeCancellation(u64),
    WatchmanWakeCeiling(u64),
    WatchmanWakeFailure(u64, Option<WatchmanExit>, String),
    WatchmanWakeCompletion(u64, Vec<CantlePiece>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AtelierNotice {
    AtelierNoticeStartup,
    AtelierNoticeAdvisory(String),
    AtelierNoticeTab(Option<[u8; 16]>),
    AtelierNoticeBatch([u8; 16], [u8; 16], String),
    AtelierNoticeIntake([u8; 16], u64),
    FootageWakeNotice([u8; 16], FootageSourceAnswer),
    RoundsmanWakeNotice(RoundsmanReading),
    RegimenWakeNotice,
    BlueprintWakeNotice(crate::roundsman::contract::RoundsmanCaseNotice),
    SortieWakeNotice,
    ForemanWakeNotice,
    MilestoneWakeNotice(MilestoneNotice),
    SalveWakeNotice(SalveNotice),
    WatchmanWakeNotice([u8; 16], WatchmanWakeEvent),
    SeismographWakeNotice(SeismographNotice),
    ChandlerWakeNotice(ChandlerNotice),
}

pub struct AtelierGate {
    pub(in crate::atelier) atelier_gate_closure: AtomicBool,
    pub(in crate::atelier) atelier_gate_count: AtomicUsize,
    pub(in crate::atelier) atelier_notice_port: Arc<dyn AtelierNoticePort>,
}

pub enum AtelierWake {
    FootageWake([u8; 16], u64, FootageReport),
    RoundsmanWake(u64, RoundsmanReport),
    ForemanRunnerWake([u8; 16], u64, ForemanRunnerNotice),
    SortieWorkWake([u8; 16], u64, SortieWorkReceipt),
    SortieWake([u8; 16], [u8; 16], String),
    MilestoneWake([u8; 16], u64, MilestoneReport),
    SalveWake([u8; 16], u64, SalveReport),
    WatchmanWake([u8; 16], u64, WatchmanReport),
    SeismographWake([u8; 16], u64, SeismographReport),
    ChandlerWake(ChandlerMode, u64, ChandlerReport),
    LadingWake(u64),
    WeirWake(Vec<[u8; 16]>),
}

pub type AtelierWakeRelay = Arc<dyn Fn(AtelierWake) + Send + Sync>;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AtelierWakeSummary {
    pub atelier_wake_count: usize,
    pub atelier_notice_list: Vec<AtelierNotice>,
}

pub struct AtelierDeferral {
    pub(in crate::atelier) atelier_wake_list: Vec<AtelierWake>,
}

pub struct AtelierDrain {
    pub foreman_drain: Option<ForemanDrain>,
    pub roundsman_drain: Option<RoundsmanDrain>,
    pub milestone_drain: Option<MilestoneDrain>,
    pub salve_drain: Option<SalveDrain>,
    pub watchman_drain: Option<WatchmanDrain>,
    pub seismograph_drain: Option<SeismographDrain>,
    pub chandler_drain: Option<ChandlerDrain>,
    pub sortie_drain: Option<SortieDrain>,
    pub footage_drains: Vec<FootageDrain>,
    pub formulary_drains: Vec<RoundsmanDrain>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AtelierCloseAnswer {
    AtelierCloseAcceptance,
    AtelierCloseOccupancy,
}
