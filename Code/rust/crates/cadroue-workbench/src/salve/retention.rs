use alloc::{string::String, vec::Vec};

use super::contract::{
    SalveBasis, SalveForm, SalveKind, SalvePersistence, SalvePersistenceSalvage,
    SalvePersistenceStage, SalvePlan, SalvePlanEntry, SalvePlanSalvage,
};
use super::projection;
use super::session::{self, SalveSession};

pub(super) fn salve_basis_normalize(salve_plan: &mut SalvePlan) {
    if !salve_plan
        .salve_plan_entries
        .iter()
        .any(|salve_entry| salve_entry.salve_plan_repair)
    {
        salve_plan.salve_plan_salvage.salve_plan_basis = SalveBasis::SalveBasisSource;
    }
}

pub(super) fn salve_operation_update(
    salve_plan: &mut SalvePlan,
    salve_kind: SalveKind,
    salve_repair: Option<bool>,
    salve_persistence: Option<bool>,
    salve_creation_flag: bool,
) {
    if let Some(salve_item) = salve_plan
        .salve_plan_entries
        .iter_mut()
        .find(|salve_entry| salve_entry.salve_plan_kind == salve_kind)
    {
        if let Some(salve_value) = salve_repair {
            salve_item.salve_plan_repair = salve_value;
        }
        if let Some(salve_value) = salve_persistence {
            salve_item.salve_plan_persistence = salve_value;
        }
    } else if salve_creation_flag {
        salve_plan.salve_plan_entries.push(SalvePlanEntry {
            salve_plan_kind: salve_kind,
            salve_plan_repair: salve_repair.unwrap_or(false),
            salve_plan_persistence: salve_persistence.unwrap_or(false),
        });
    }
}

pub(super) fn salve_plan_resolve(salve_base: &SalvePlan, salve_retention: &SalvePlan) -> SalvePlan {
    let mut salve_entries = salve_base.salve_plan_entries.clone();
    for salve_item in &salve_retention.salve_plan_entries {
        if !salve_item.salve_plan_persistence {
            continue;
        }
        match salve_entries
            .iter_mut()
            .find(|salve_entry| salve_entry.salve_plan_kind == salve_item.salve_plan_kind)
        {
            Some(salve_entry) => {
                salve_entry.salve_plan_repair = salve_item.salve_plan_repair;
                salve_entry.salve_plan_persistence = true;
            }
            None => salve_entries.push(salve_item.clone()),
        }
    }
    let mut salve_salvage = if salve_retention.salve_plan_salvage.salve_plan_persistence {
        salve_retention.salve_plan_salvage
    } else {
        salve_base.salve_plan_salvage
    };
    if !salve_entries
        .iter()
        .any(|salve_entry| salve_entry.salve_plan_repair)
    {
        salve_salvage.salve_plan_basis = SalveBasis::SalveBasisSource;
    }
    SalvePlan {
        salve_plan_entries: salve_entries,
        salve_plan_salvage: salve_salvage,
    }
}

pub(super) fn salve_intent_read(
    salve_session: &SalveSession,
    salve_tab: [u8; 16],
) -> Option<SalvePlan> {
    Some(
        session::salve_tab_read(salve_session, salve_tab)?
            .salve_tab_intent
            .clone(),
    )
}

fn salve_kind_format(salve_kind: SalveKind) -> String {
    String::from(match salve_kind {
        SalveKind::SalveKindContainer => "container",
        SalveKind::SalveKindTruncation => "truncation",
        SalveKind::SalveKindTransport => "transport",
        SalveKind::SalveKindMetadata => "metadata",
        SalveKind::SalveKindIndex => "index",
        SalveKind::SalveKindFraming => "framing",
        SalveKind::SalveKindConfiguration => "configuration",
        SalveKind::SalveKindTiming => "timing",
        SalveKind::SalveSecondaryKind => "secondary",
        SalveKind::SalveSliceKind => "ffvone",
        SalveKind::SalveCodedKind => "coded",
    })
}

fn salve_form_format(salve_form: SalveForm) -> String {
    String::from(match salve_form {
        SalveForm::SalveFormReunion => "reunion",
        SalveForm::SalveFormSeparation => "separation",
    })
}

fn salve_form_parse(salve_input: &str) -> SalveForm {
    if salve_input.trim().eq_ignore_ascii_case("separation") {
        SalveForm::SalveFormSeparation
    } else {
        SalveForm::SalveFormReunion
    }
}

fn salve_basis_format(salve_basis: SalveBasis) -> String {
    String::from(match salve_basis {
        SalveBasis::SalveBasisSource => "source",
        SalveBasis::SalveRepairedBasis => "repaired",
    })
}

fn salve_basis_parse(salve_input: &str) -> SalveBasis {
    if salve_input.trim().eq_ignore_ascii_case("repaired") {
        SalveBasis::SalveRepairedBasis
    } else {
        SalveBasis::SalveBasisSource
    }
}

pub(super) fn salve_persistence_read(
    salve_session: &SalveSession,
    salve_tab: [u8; 16],
) -> Option<SalvePersistence> {
    let salve_entry = session::salve_tab_read(salve_session, salve_tab)?;
    let salve_retention = &salve_entry.salve_tab_retention;
    let salve_persistence_stage: Vec<SalvePersistenceStage> = salve_retention
        .salve_plan_entries
        .iter()
        .filter(|salve_item| salve_item.salve_plan_persistence)
        .map(|salve_item| SalvePersistenceStage {
            salve_persistence_kind: salve_kind_format(salve_item.salve_plan_kind),
            salve_persistence_repair: salve_item.salve_plan_repair,
        })
        .collect();
    let salve_salvage = salve_retention.salve_plan_salvage;
    let salve_persistence_salvage =
        salve_salvage
            .salve_plan_persistence
            .then(|| SalvePersistenceSalvage {
                salve_persistence_flag: salve_salvage.salve_plan_activity,
                salve_persistence_form: salve_form_format(salve_salvage.salve_plan_form),
                salve_persistence_basis: salve_basis_format(salve_salvage.salve_plan_basis),
            });
    if salve_persistence_stage.is_empty() && salve_persistence_salvage.is_none() {
        return None;
    }
    Some(SalvePersistence {
        salve_persistence_stage,
        salve_persistence_salvage,
    })
}

pub(super) fn salve_persistence_write(
    salve_session: &mut SalveSession,
    salve_tab: [u8; 16],
    salve_persistence: SalvePersistence,
) {
    let mut salve_plan = SalvePlan {
        salve_plan_entries: salve_persistence
            .salve_persistence_stage
            .into_iter()
            .filter_map(|salve_item| {
                Some(SalvePlanEntry {
                    salve_plan_kind: projection::salve_kind_parse(
                        &salve_item.salve_persistence_kind,
                    )?,
                    salve_plan_repair: salve_item.salve_persistence_repair,
                    salve_plan_persistence: true,
                })
            })
            .collect(),
        salve_plan_salvage: salve_persistence.salve_persistence_salvage.map_or_else(
            SalvePlanSalvage::default,
            |salve_item| SalvePlanSalvage {
                salve_plan_activity: salve_item.salve_persistence_flag,
                salve_plan_persistence: true,
                salve_plan_form: salve_form_parse(&salve_item.salve_persistence_form),
                salve_plan_basis: salve_basis_parse(&salve_item.salve_persistence_basis),
            },
        ),
    };
    salve_basis_normalize(&mut salve_plan);
    let salve_entry = session::salve_tab_seek(salve_session, salve_tab);
    salve_entry.salve_tab_retention = salve_plan.clone();
    salve_entry.salve_tab_intent = salve_plan;
}
