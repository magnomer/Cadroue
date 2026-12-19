pub mod contract;
mod course;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use cadroue_application::mintage::{MintageEntrance, contract::MintageContract};
use cadroue_application::wayfinder::{WayfinderEntrance, contract::WayfinderContract};

use crate::convoy::contract::{ConvoyContract, ConvoyPlan, ConvoyRack, ConvoyRunResult};
use crate::covey::CoveyEntrance;
use crate::covey::contract::{CoveyContract, CoveyEvaluation, CoveySession, CoveySetting};
use crate::formulary::contract::FormularySession;
use crate::lading::LadingEntrance;
use crate::lading::contract::{LadingContract, LadingRack, LadingReading};
use crate::quire::QuireEntrance as Quire;
use crate::quire::contract::{QuireContract as _, QuireKind, QuireSession};
use crate::sortie::SortieEntrance as Sortie;
use crate::sortie::contract::{
    SortieAction, SortieCohortGroup, SortieCohortOrder, SortieContract as _, SortieGesture,
    SortieRefusal, SortieSession, SortieStartState, SortieWakePort, SortieWorkReceipt,
};

pub struct ConvoyEntrance;

impl ConvoyContract for ConvoyEntrance {
    fn convoy_cohort_run(
        &self,
        convoy_rack: &ConvoyRack<'_>,
        (convoy_tab, convoy_batch): ([u8; 16], [u8; 16]),
        convoy_evaluation: Result<CoveyEvaluation, SortieRefusal>,
    ) -> ConvoyRunResult {
        let convoy_evaluation = match convoy_evaluation {
            Ok(convoy_evaluation) => convoy_evaluation,
            Err(convoy_reason) => {
                return course::convoy_result_resolve(Err(convoy_reason), Vec::new(), convoy_tab);
            }
        };
        let convoy_trace = course::convoy_skip_format(&convoy_evaluation.covey_evaluation_skip);
        if convoy_evaluation.covey_evaluation_group.is_empty() {
            return ConvoyRunResult {
                convoy_run_count: 0,
                convoy_run_trace: convoy_trace,
            };
        }
        let Some(formulary_session) = convoy_rack.convoy_formulary else {
            return course::convoy_result_resolve(
                Err(SortieRefusal::SortieRefusalVacancy),
                convoy_trace,
                convoy_tab,
            );
        };
        let convoy_title = course::convoy_title_read(
            &Quire.quire_titles_read(convoy_rack.convoy_quire),
            convoy_tab,
        );
        let convoy_groups =
            course::convoy_cohort_build(&convoy_evaluation.covey_evaluation_group, convoy_batch);
        let convoy_part = Sortie.sortie_cohort_start(
            convoy_rack.convoy_sortie,
            formulary_session,
            &SortieCohortOrder {
                sortie_cohort_origin: convoy_tab,
                sortie_cohort_gesture: SortieGesture::SortieGestureList,
                sortie_cohort_groups: &convoy_groups,
                sortie_cohort_title: &convoy_title,
                sortie_cohort_relay: None,
            },
        );
        course::convoy_result_resolve(convoy_part, convoy_trace, convoy_tab)
    }

    fn convoy_action_start(
        &self,
        convoy_rack: &ConvoyRack<'_>,
        wayfinder_entrance: &WayfinderEntrance,
        mintage_entrance: &MintageEntrance,
        convoy_tab: [u8; 16],
        convoy_title: &str,
        convoy_gesture: SortieGesture,
    ) -> Result<SortieWorkReceipt, SortieRefusal> {
        let convoy_groups = convoy_groups_prepare(
            convoy_rack.convoy_quire,
            convoy_rack.convoy_lading,
            convoy_rack.convoy_covey,
            wayfinder_entrance,
            mintage_entrance,
            convoy_tab,
        )?;
        let formulary_session = convoy_rack
            .convoy_formulary
            .ok_or(SortieRefusal::SortieRefusalVacancy)?;
        Sortie.sortie_cohort_start(
            convoy_rack.convoy_sortie,
            formulary_session,
            &SortieCohortOrder {
                sortie_cohort_origin: convoy_tab,
                sortie_cohort_gesture: convoy_gesture,
                sortie_cohort_groups: &convoy_groups,
                sortie_cohort_title: convoy_title,
                sortie_cohort_relay: None,
            },
        )
    }

    fn convoy_totality_start(
        &self,
        (
            quire_session,
            lading_rack,
            covey_session,
            formulary_session,
            wayfinder_entrance,
            mintage_entrance,
        ): (
            &QuireSession,
            &LadingRack,
            &CoveySession,
            &FormularySession,
            &WayfinderEntrance,
            &MintageEntrance,
        ),
        sortie_session: &mut SortieSession,
        convoy_tab: [u8; 16],
        convoy_title: &str,
        sortie_wake: Option<SortieWakePort>,
    ) -> Result<SortieStartState, SortieRefusal> {
        let convoy_groups = convoy_groups_prepare(
            quire_session,
            lading_rack,
            covey_session,
            wayfinder_entrance,
            mintage_entrance,
            convoy_tab,
        )?;
        Sortie.sortie_group_start(
            SortieAction {
                sortie_tab: convoy_tab,
                sortie_kind: Some(QuireKind::QuireKindMerger),
                sortie_title: convoy_title,
            },
            convoy_groups,
            sortie_session,
            formulary_session,
            sortie_wake,
        )
    }

    fn convoy_tabs_sync(
        &self,
        quire_session: &QuireSession,
        lading_rack: &LadingRack,
        covey_session: &mut CoveySession,
        sortie_session: &SortieSession,
    ) -> ConvoyPlan {
        let mut convoy_plan = ConvoyPlan::default();
        let mut convoy_batches = BTreeMap::new();
        for (convoy_batch, convoy_tab) in
            LadingContract::lading_cohort_read(&LadingEntrance, lading_rack)
        {
            convoy_batches
                .entry(convoy_tab)
                .or_insert_with(Vec::new)
                .push(convoy_batch);
        }
        for quire_title in Quire.quire_titles_read(quire_session) {
            if quire_title.quire_tab.quire_kind != QuireKind::QuireKindMerger {
                continue;
            }
            let convoy_tab = quire_title.quire_tab.quire_identity;
            let convoy_reading =
                LadingContract::lading_read(&LadingEntrance, lading_rack, convoy_tab);
            if let Ok(convoy_data) = &convoy_reading
                && convoy_reading_sync(covey_session, convoy_tab, convoy_data.as_ref(), None)
            {
                convoy_plan.convoy_plan_tabs.push(convoy_tab);
            }
            let Some(convoy_delivery) = convoy_batches.remove(&convoy_tab) else {
                continue;
            };
            if !Sortie
                .sortie_view_read(sortie_session, convoy_tab)
                .is_ok_and(|sortie_view| sortie_view.sortie_view_automation)
            {
                continue;
            }
            let Ok(convoy_data) = convoy_reading else {
                for convoy_batch in convoy_delivery {
                    convoy_plan.convoy_plan_map.insert(
                        (convoy_batch, convoy_tab),
                        Err(SortieRefusal::SortieRefusalUnavailability),
                    );
                }
                continue;
            };
            let convoy_list = course::convoy_locked_read(convoy_data.as_ref());
            for convoy_batch in convoy_delivery {
                let convoy_paths =
                    course::convoy_delivered_read(convoy_data.as_ref(), convoy_batch);
                let convoy_evaluation = CoveyContract::covey_group_filter(
                    &CoveyEntrance,
                    covey_session,
                    convoy_tab,
                    &convoy_list,
                    Some(&convoy_paths),
                );
                if !convoy_evaluation.covey_evaluation_group.is_empty()
                    || !convoy_evaluation.covey_evaluation_skip.is_empty()
                {
                    convoy_plan
                        .convoy_plan_map
                        .insert((convoy_batch, convoy_tab), Ok(convoy_evaluation));
                }
            }
        }
        convoy_plan
    }

    fn convoy_drain_clear(
        &self,
        quire_session: &QuireSession,
        lading_rack: &LadingRack,
        covey_session: &mut CoveySession,
        wayfinder_entrance: &WayfinderEntrance,
        convoy_drain: &[([u8; 16], Vec<String>)],
    ) -> Vec<[u8; 16]> {
        convoy_drain
            .iter()
            .filter(|(convoy_tab, _)| {
                Quire.quire_kind_read(quire_session, *convoy_tab)
                    == Some(QuireKind::QuireKindMerger)
            })
            .filter(|(convoy_tab, convoy_paths)| {
                LadingContract::lading_read(&LadingEntrance, lading_rack, *convoy_tab).is_ok_and(
                    |convoy_reading| {
                        let convoy_keys: BTreeSet<String> = convoy_reading
                            .as_ref()
                            .into_iter()
                            .flat_map(|lading_list| lading_list.lading_reading_entries.iter())
                            .map(|lading_entry| {
                                WayfinderContract::wayfinder_key_read(
                                    wayfinder_entrance,
                                    &lading_entry.lading_entry_path,
                                )
                            })
                            .collect();
                        let convoy_pairs: Vec<(String, String)> = convoy_paths
                            .iter()
                            .map(|convoy_path| {
                                (
                                    convoy_path.clone(),
                                    WayfinderContract::wayfinder_key_read(
                                        wayfinder_entrance,
                                        convoy_path,
                                    ),
                                )
                            })
                            .collect();
                        let convoy_list = course::convoy_gone_filter(&convoy_pairs, &convoy_keys);
                        convoy_reading_sync(
                            covey_session,
                            *convoy_tab,
                            convoy_reading.as_ref(),
                            Some(&convoy_list),
                        )
                    },
                )
            })
            .map(|(convoy_tab, _)| *convoy_tab)
            .collect()
    }
}

fn convoy_groups_prepare(
    quire_session: &QuireSession,
    lading_rack: &LadingRack,
    covey_session: &CoveySession,
    wayfinder_entrance: &WayfinderEntrance,
    mintage_entrance: &MintageEntrance,
    convoy_tab: [u8; 16],
) -> Result<Vec<SortieCohortGroup>, SortieRefusal> {
    match Quire.quire_kind_read(quire_session, convoy_tab) {
        Some(QuireKind::QuireKindMerger) => {}
        Some(_) => return Err(SortieRefusal::SortieRefusalIncompatibility),
        None => return Err(SortieRefusal::SortieRefusalIdentifier),
    }
    let convoy_reading = LadingContract::lading_read(&LadingEntrance, lading_rack, convoy_tab)
        .map_err(|_| SortieRefusal::SortieRefusalUnavailability)?;
    let convoy_evaluation =
        CoveyContract::covey_group_filter(&CoveyEntrance, covey_session, convoy_tab, &[], None);
    if convoy_evaluation.covey_evaluation_group.is_empty() {
        return Err(SortieRefusal::SortieRefusalEmptiness);
    }
    let convoy_batches: BTreeMap<String, ([u8; 16], bool)> = convoy_reading
        .as_ref()
        .into_iter()
        .flat_map(|lading_list| lading_list.lading_reading_entries.iter())
        .map(|lading_entry| {
            (
                WayfinderContract::wayfinder_key_read(
                    wayfinder_entrance,
                    &lading_entry.lading_entry_path,
                ),
                (
                    lading_entry.lading_entry_batch,
                    lading_entry.lading_entry_seal,
                ),
            )
        })
        .collect();
    let convoy_keys: BTreeMap<String, String> = convoy_evaluation
        .covey_evaluation_group
        .iter()
        .flat_map(|convoy_group| convoy_group.covey_group_path.iter())
        .map(|convoy_path| {
            (
                convoy_path.clone(),
                WayfinderContract::wayfinder_key_read(wayfinder_entrance, convoy_path),
            )
        })
        .collect();
    course::convoy_batch_resolve(
        &convoy_evaluation.covey_evaluation_group,
        &convoy_batches,
        &convoy_keys,
        || {
            MintageContract::mintage_id_create(mintage_entrance)
                .map_err(|_| SortieRefusal::SortieRefusalUnavailability)
        },
    )
}

fn convoy_reading_sync(
    covey_session: &mut CoveySession,
    convoy_tab: [u8; 16],
    lading_reading: Option<&LadingReading>,
    convoy_list: Option<&[String]>,
) -> bool {
    let convoy_setting = convoy_list.map_or(
        CoveySetting::CoveySyncSetting,
        CoveySetting::CoveyClearSetting,
    );
    CoveyContract::covey_setting_apply(
        &CoveyEntrance,
        covey_session,
        convoy_tab,
        convoy_setting,
        lading_reading,
    )
    .unwrap_or(false)
}
