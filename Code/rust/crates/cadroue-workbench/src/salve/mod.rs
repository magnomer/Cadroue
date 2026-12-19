pub mod contract;
mod conversion;
mod course;
mod plan;
mod projection;
mod report;
mod retention;
mod session;
mod work;

use alloc::{string::String, sync::Arc, vec::Vec};
use cadroue_application::cache::contract::CacheContract;
use cadroue_application::marshal::contract::MarshalToken;
use cadroue_application::mender::contract::MenderContract as _;
use cadroue_application::preference::contract::PreferenceContract;
use cadroue_application::spoor::contract::SpoorContract;
use cadroue_application::supply::ApplicationSupply;
use cadroue_application::wayfinder::contract::{WayfinderBinary, WayfinderContract as _};
use core::sync::atomic::AtomicBool;

use crate::quire::contract::QuireKind;

use self::contract::*;

pub use self::session::{SalveDrain, SalveSession};

pub struct SalveEntrance;

impl SalveEntrance {
    pub fn salve_create(
        &self,
        salve_supply: Arc<ApplicationSupply>,
        salve_wake: SalveWakePort,
    ) -> SalveSession {
        session::salve_board_create(salve_supply, salve_wake)
    }
    fn salve_leaf_resolve(salve_supply: &ApplicationSupply, salve_path: &str) -> String {
        let salve_leaf = salve_supply
            .wayfinder_entrance
            .wayfinder_leaf_read(salve_path);
        conversion::salve_leaf_select(salve_leaf, salve_path)
    }
    fn salve_plan_load(
        salve_supply: &ApplicationSupply,
        salve_path: &str,
        salve_milliseconds: u64,
        salve_retention: &SalvePlan,
    ) -> Result<(session::SalveSeal, SalvePlan), work::SalveOpeningFault> {
        let salve_cache = &salve_supply.cache_entrance;
        let salve_stamp =
            CacheContract::cache_stamp_read(salve_cache, salve_path, salve_milliseconds)
                .map_err(work::SalveOpeningFault::SalveSealFault)?;
        let salve_base = conversion::salve_plan_parse(CacheContract::cache_plan_read(
            salve_cache,
            &salve_stamp,
        ))?;
        Ok((
            conversion::salve_stamp_convert(salve_stamp),
            retention::salve_plan_resolve(&salve_base, salve_retention),
        ))
    }
    fn salve_plan_save(
        salve_supply: &ApplicationSupply,
        salve_seal: &session::SalveSeal,
        salve_plan: &SalvePlan,
    ) -> Result<(), String> {
        CacheContract::cache_plan_save(
            &salve_supply.cache_entrance,
            &conversion::salve_stamp_build(salve_seal),
            &conversion::salve_plan_build(salve_plan),
        )
        .map_err(conversion::salve_failure_format)
    }
    fn salve_trace_write(salve_supply: &ApplicationSupply, salve_trace: Option<plan::SalveTrace>) {
        if let Some(salve_trace) = salve_trace {
            SpoorContract::spoor_record(
                &salve_supply.spoor_entrance,
                conversion::salve_severity_convert(salve_trace.salve_trace_severity),
                &salve_trace.salve_trace_summary,
                salve_trace.salve_trace_detail.as_deref(),
            );
        }
    }
    fn salve_scan_run(
        salve_supply: &ApplicationSupply,
        salve_tab: [u8; 16],
        salve_ticket: &work::SalveOrderTicket,
        salve_wake: &SalveWakePort,
    ) -> Result<(Arc<AtomicBool>, MarshalToken), String> {
        let salve_cancellation = Arc::new(AtomicBool::new(false));
        let salve_folder =
            PreferenceContract::preference_store_read(&salve_supply.preference_entrance)
                .map(|(salve_version, _)| salve_version.preference_snapshot.preference_media_folder)
                .unwrap_or_default();
        let salve_encoder = salve_supply
            .wayfinder_entrance
            .wayfinder_binary_resolve(&salve_folder, WayfinderBinary::WayfinderBinaryEncoder)
            .ok_or_else(|| String::from("FFmpeg binary is unavailable."))?;
        let salve_probe = salve_supply
            .wayfinder_entrance
            .wayfinder_binary_resolve(&salve_folder, WayfinderBinary::WayfinderBinaryProbe)
            .ok_or_else(|| String::from("FFprobe binary is unavailable."))?;
        let salve_order = &salve_ticket.salve_ticket_entry;
        let salve_scan_order =
            conversion::salve_order_build(salve_encoder, salve_probe, salve_order);
        let salve_scan_path = salve_order.salve_entry_path.clone();
        let salve_serial = salve_ticket.salve_ticket_serial;
        let salve_progress = Arc::clone(salve_wake);
        let salve_completion = conversion::salve_wake_build(
            Arc::clone(salve_wake),
            salve_tab,
            salve_serial,
            salve_scan_path.clone(),
        );
        let salve_reply = salve_supply.mender_entrance.mender_finding_scan(
            salve_scan_order,
            Arc::clone(&salve_cancellation),
            Arc::new(move |salve_fraction| {
                salve_progress(
                    salve_tab,
                    salve_serial,
                    conversion::salve_fraction_build(salve_scan_path.clone(), salve_fraction),
                );
            }),
            salve_completion,
        );
        salve_reply.map(|salve_token| (salve_cancellation, salve_token))
    }
    fn salve_order_start(&self, salve_session: &mut SalveSession, salve_tab: [u8; 16]) {
        let salve_supply = Arc::clone(&salve_session.salve_supply);
        let salve_wake = Arc::clone(&salve_session.salve_wake);
        let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
        while let Some(salve_ticket) = work::salve_order_prepare(salve_entry) {
            let salve_reply =
                Self::salve_scan_run(&salve_supply, salve_tab, &salve_ticket, &salve_wake);
            let salve_trace = work::salve_order_apply(
                salve_entry,
                salve_ticket.salve_ticket_serial,
                salve_ticket.salve_ticket_entry.salve_entry_path,
                salve_reply,
            );
            if salve_trace.is_none() {
                return;
            }
            SalveEntrance::salve_trace_write(salve_supply.as_ref(), salve_trace);
        }
    }
    fn salve_source_run(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_admission: Option<SalveAdmission>,
        salve_guard: Option<bool>,
        salve_paths: Option<Vec<String>>,
    ) {
        let salve_supply = Arc::clone(&salve_session.salve_supply);
        let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
        let (salve_opening, salve_advance) =
            session::salve_source_prepare(salve_entry, salve_admission, salve_guard, salve_paths);
        if let Some(salve_admission) = salve_opening {
            let salve_work = work::salve_opening_prepare(salve_entry, salve_admission);
            let salve_reply = Self::salve_plan_load(
                salve_supply.as_ref(),
                &salve_work.salve_opening_path,
                salve_work.salve_opening_milliseconds,
                &salve_work.salve_opening_retention,
            );
            let salve_trace = work::salve_opening_apply(salve_entry, &salve_work, salve_reply);
            SalveEntrance::salve_trace_write(salve_supply.as_ref(), salve_trace);
        }
        if salve_advance {
            self.salve_order_start(salve_session, salve_tab);
        }
    }
    pub fn salve_finish(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_serial: u64,
        salve_report: SalveReport,
    ) -> Option<SalveNotice> {
        let salve_supply = Arc::clone(&salve_session.salve_supply);
        let salve_entry = session::salve_entry_check(salve_session, salve_tab, salve_serial)?;
        if !matches!(&salve_report, SalveReport::SalveFractionNotice { .. })
            && let Some(salve_work) = &salve_entry.salve_tab_work
        {
            let _ = salve_supply
                .mender_entrance
                .mender_drain_run(&[salve_work.salve_active_token], 5_000);
        }
        let (salve_path, salve_arrival, salve_save_trace) =
            report::salve_arrival_build(salve_report);
        SalveEntrance::salve_trace_write(salve_supply.as_ref(), salve_save_trace);
        let salve_name = Self::salve_leaf_resolve(salve_supply.as_ref(), &salve_path);
        let salve_trace =
            report::salve_arrival_apply(salve_entry, &salve_path, &salve_name, salve_arrival);
        SalveEntrance::salve_trace_write(salve_supply.as_ref(), salve_trace);
        self.salve_order_start(salve_session, salve_tab);
        Some(SalveNotice)
    }
}

impl SalveContract for SalveEntrance {
    fn salve_source_sync(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_admission: Option<SalveAdmission>,
        salve_guard: Option<bool>,
        salve_paths: Option<Vec<String>>,
    ) -> SalveSourceReply {
        self.salve_source_run(
            salve_session,
            salve_tab,
            salve_admission,
            salve_guard,
            salve_paths,
        );
        let salve_supply = Arc::clone(&salve_session.salve_supply);
        let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
        if let Some((salve_path, salve_duration)) = course::salve_lookup_seek(salve_entry)
            && let Some(salve_findings) =
                salve_supply
                    .mender_entrance
                    .mender_finding_read(&salve_path, salve_duration, &[])
        {
            course::salve_result_set(
                salve_entry,
                &salve_path,
                course::salve_result_build(conversion::salve_findings_convert(salve_findings)),
            );
        }
        course::salve_reply_build()
    }
    fn salve_edit_commit(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_edit_order: SalveEditOrder<'_>,
    ) -> Result<SalveEditReply, SalveRefusal> {
        let (salve_edit_target, salve_edit) = projection::salve_edit_resolve(salve_edit_order)?;
        let salve_supply = Arc::clone(&salve_session.salve_supply);
        let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
        let Some((salve_edit_plan, salve_edit_seal)) =
            plan::salve_edit_prepare(salve_entry, &salve_edit)?
        else {
            return Ok(course::salve_edit_build(salve_edit_target, false));
        };
        Self::salve_plan_save(salve_supply.as_ref(), &salve_edit_seal, &salve_edit_plan)
            .map_err(SalveRefusal::SalveRefusalFailure)?;
        plan::salve_edit_accept(salve_entry, salve_edit_plan, &salve_edit);
        Ok(course::salve_edit_build(salve_edit_target, true))
    }
    fn salve_sources_remove(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_removed_paths: &[String],
        salve_remaining_paths: Option<Vec<String>>,
    ) -> Option<SalveNotice> {
        let salve_start_flag = session::salve_remove_prepare(
            salve_session,
            salve_tab,
            salve_removed_paths,
            salve_remaining_paths,
        )?;
        if salve_start_flag {
            self.salve_order_start(salve_session, salve_tab);
        }
        Some(SalveNotice)
    }
    fn salve_run(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
    ) -> Result<Option<SalveNotice>, SalveRefusal> {
        let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
        if !course::salve_order_add(salve_entry)? {
            return Ok(None);
        }
        self.salve_order_start(salve_session, salve_tab);
        Ok(Some(SalveNotice))
    }
    fn salve_cancel(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalveNotice> {
        let (salve_running_flag, salve_change_flag) =
            session::salve_cancel_prepare(salve_session, salve_tab)?;
        if salve_running_flag {
            self.salve_order_start(salve_session, salve_tab);
        }
        salve_change_flag.then_some(SalveNotice)
    }
    fn salve_guard_check(
        &self,
        salve_tab_kind: Option<QuireKind>,
        salve_opening: Option<u64>,
        salve_rack_opening: Option<u64>,
    ) -> Result<(), SalveRefusal> {
        projection::salve_guard_check(salve_tab_kind, salve_opening, salve_rack_opening)
    }
    fn salve_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
        salve_stage: &str,
    ) -> Result<SalveReading, SalveRefusal> {
        let salve_view =
            course::salve_view_build(session::salve_tab_read(salve_session, salve_tab));
        projection::salve_reading_build(&salve_view, salve_stage)
    }
    fn salve_intent_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalvePlan> {
        retention::salve_intent_read(salve_session, salve_tab)
    }
    fn salve_persistence_read(
        &self,
        salve_session: &SalveSession,
        salve_tab: [u8; 16],
    ) -> Option<SalvePersistence> {
        retention::salve_persistence_read(salve_session, salve_tab)
    }
    fn salve_persistence_write(
        &self,
        salve_session: &mut SalveSession,
        salve_tab: [u8; 16],
        salve_persistence: SalvePersistence,
    ) {
        retention::salve_persistence_write(salve_session, salve_tab, salve_persistence);
    }
    fn salve_tab_remove(&self, salve_session: &mut SalveSession, salve_tab: [u8; 16]) {
        session::salve_tab_delete(salve_session, salve_tab);
    }
    fn salve_close(&self, salve_session: &mut SalveSession) -> SalveDrain {
        SalveDrain {
            salve_drain_supply: Arc::clone(&salve_session.salve_supply),
            salve_drain_tokens: session::salve_barriers_remove(salve_session),
        }
    }
    fn salve_drain_run(&self, salve_drain: SalveDrain) {
        let _ = salve_drain
            .salve_drain_supply
            .mender_entrance
            .mender_drain_run(&salve_drain.salve_drain_tokens, 5_000);
    }
}
