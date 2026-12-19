use alloc::{string::String, vec::Vec};

use super::contract::{SalveFinding, SalveReport, SalveScanRefusal};
use super::session::{SalveOutcome, SalveTab};
use super::{course, plan};

pub(super) enum SalveArrival {
    SalveArrivalFraction {
        salve_arrival_fraction: f64,
    },
    SalveArrivalFindings {
        salve_arrival_findings: Vec<SalveFinding>,
        salve_arrival_storage: bool,
    },
    SalveArrivalFault {
        salve_arrival_fault: String,
    },
    SalveArrivalCancellation,
}

pub(super) fn salve_arrival_build(
    salve_report: SalveReport,
) -> (String, SalveArrival, Option<plan::SalveTrace>) {
    match salve_report {
        SalveReport::SalveFractionNotice {
            salve_notice_path,
            salve_notice_fraction,
        } => (
            salve_notice_path,
            SalveArrival::SalveArrivalFraction {
                salve_arrival_fraction: if salve_notice_fraction.is_finite() {
                    salve_notice_fraction.clamp(0.0, 1.0)
                } else {
                    0.0
                },
            },
            None,
        ),
        SalveReport::SalveStoredNotice {
            salve_notice_path,
            salve_notice_items,
        } => (
            salve_notice_path,
            SalveArrival::SalveArrivalFindings {
                salve_arrival_findings: salve_notice_items,
                salve_arrival_storage: true,
            },
            None,
        ),
        SalveReport::SalveScanNotice {
            salve_notice_path,
            salve_notice_reply,
            salve_save_failure,
        } => {
            let salve_trace = salve_save_failure.map(|salve_detail| {
                plan::salve_caution_format("Source diagnosis cache write failed.", salve_detail)
            });
            let salve_arrival = match salve_notice_reply {
                Ok(salve_findings) => SalveArrival::SalveArrivalFindings {
                    salve_arrival_findings: salve_findings,
                    salve_arrival_storage: false,
                },
                Err(SalveScanRefusal::SalveScanCancellation) => {
                    SalveArrival::SalveArrivalCancellation
                }
                Err(SalveScanRefusal::SalveScanFailure(salve_detail)) => {
                    SalveArrival::SalveArrivalFault {
                        salve_arrival_fault: salve_detail,
                    }
                }
            };
            (salve_notice_path, salve_arrival, salve_trace)
        }
    }
}

pub(super) fn salve_arrival_apply(
    salve_entry: &mut SalveTab,
    salve_path: &str,
    salve_name: &str,
    salve_arrival: SalveArrival,
) -> Option<plan::SalveTrace> {
    match salve_arrival {
        SalveArrival::SalveArrivalFraction {
            salve_arrival_fraction,
        } => {
            salve_entry
                .salve_tab_fractions
                .insert(course::salve_key_read(salve_path), salve_arrival_fraction);
            None
        }
        SalveArrival::SalveArrivalFindings {
            salve_arrival_findings,
            salve_arrival_storage,
        } => {
            course::salve_work_clear(salve_entry, salve_path);
            course::salve_findings_apply(
                salve_entry,
                salve_path,
                salve_name,
                salve_arrival_findings,
                salve_arrival_storage,
            )
        }
        SalveArrival::SalveArrivalFault {
            salve_arrival_fault,
        } => {
            course::salve_work_clear(salve_entry, salve_path);
            if course::salve_path_match(salve_entry, salve_path) {
                course::salve_result_set(
                    salve_entry,
                    salve_path,
                    SalveOutcome::SalveFailureState(salve_arrival_fault.clone()),
                );
                Some(plan::salve_failure_format(salve_name, salve_arrival_fault))
            } else {
                None
            }
        }
        SalveArrival::SalveArrivalCancellation => {
            course::salve_work_clear(salve_entry, salve_path);
            course::salve_backup_restore(salve_entry, salve_path);
            None
        }
    }
}
