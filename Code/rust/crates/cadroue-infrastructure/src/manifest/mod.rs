pub mod contract;
use cadroue_domain::roundsman::RoundsmanEntrance as RoundsmanDomain;

use alloc::{format, string::String, vec::Vec};

use cadroue_domain::roundsman::contract::{
    ManifestEvidence, ManifestLocation, ManifestOperationAnswer, ManifestOperationOrder,
    ManifestPort, ManifestRefusal, RoundsmanContract as _, TrialCase, TrialRow,
};

use crate::courier::contract::{CourierAnswer, CourierExecutable, CourierExecutableOrder};
use crate::manifest::contract::{ManifestContext, ManifestContract};

mod operation;
mod reading;

const MANIFEST_DEADLINE_MILLISECONDS: u64 = 30_000;
const MANIFEST_OUTPUT_MAXIMUM: usize = 4 * 1024 * 1024;
const MANIFEST_STDERR_MAXIMUM: usize = 8 * 1024;

pub struct ManifestEntrance {
    manifest_entrance_context: ManifestContext,
}

impl ManifestContract for ManifestEntrance {
    fn manifest_entrance_create(manifest_context: ManifestContext) -> Self {
        ManifestEntrance {
            manifest_entrance_context: manifest_context,
        }
    }
}

impl ManifestPort for ManifestEntrance {
    fn manifest_operation_run(
        &self,
        manifest_order: &ManifestOperationOrder,
        manifest_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<ManifestOperationAnswer, ManifestRefusal> {
        operation::manifest_stop_check(manifest_cancellation)?;
        let (manifest_program, manifest_location) = self.manifest_executable_resolve(
            &manifest_order.manifest_operation_folder,
            &manifest_order.manifest_operation_name,
        )?;
        let manifest_tool = CourierExecutable::courier_executable_open(
            self.manifest_entrance_context
                .manifest_context_runner
                .as_ref(),
            &manifest_program,
            manifest_cancellation,
        )
        .map_err(|manifest_failure| {
            operation::manifest_failure_convert(manifest_failure, &manifest_location)
        })?;
        let manifest_version =
            self.version_run(&manifest_tool, &manifest_location, manifest_cancellation)?;
        let manifest_filters = if manifest_order.manifest_operation_filters {
            Some(operation::manifest_reading_build(
                self.manifest_filters_run(
                    &manifest_tool,
                    &manifest_location,
                    manifest_cancellation,
                )?,
            ))
        } else {
            None
        };
        let manifest_rows = manifest_order
            .manifest_operation_trials
            .iter()
            .map(|manifest_trial| {
                self.manifest_row_run(
                    &manifest_tool,
                    manifest_trial,
                    &manifest_location,
                    manifest_cancellation,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        operation::manifest_stop_check(manifest_cancellation)?;
        let (manifest_current, _) = self.manifest_executable_resolve(
            &manifest_order.manifest_operation_folder,
            &manifest_order.manifest_operation_name,
        )?;
        manifest_tool
            .courier_executable_validate(&manifest_current, manifest_cancellation)
            .map_err(|manifest_failure| {
                operation::manifest_failure_convert(manifest_failure, &manifest_location)
            })?;
        let manifest_identity = manifest_tool.courier_fingerprint_read();
        Ok(ManifestOperationAnswer {
            manifest_answer_rows: manifest_rows,
            manifest_answer_filters: manifest_filters,
            manifest_answer_location: manifest_location,
            manifest_answer_evidence: ManifestEvidence {
                manifest_evidence_volume: manifest_identity.courier_fingerprint_volume,
                manifest_evidence_file: manifest_identity.courier_fingerprint_file,
                manifest_evidence_revision: manifest_version,
            },
        })
    }
}

impl ManifestEntrance {
    fn manifest_file_resolve(&self, manifest_folder: &str, manifest_name: &str) -> Option<String> {
        let manifest_candidate = self
            .manifest_entrance_context
            .manifest_context_path
            .wayfinder_child_read(manifest_folder, manifest_name);
        self.manifest_entrance_context
            .manifest_context_folder
            .manifest_file_check(&manifest_candidate)
    }

    fn manifest_executable_resolve(
        &self,
        manifest_folder: &str,
        manifest_name: &str,
    ) -> Result<(String, ManifestLocation), ManifestRefusal> {
        let manifest_name = manifest_name.trim();
        if manifest_name.is_empty() {
            return Err(ManifestRefusal::ManifestUnavailabilityRefusal(
                String::from("the configured settings name no ffmpeg executable"),
                ManifestLocation::ManifestLocationSearch,
            ));
        }
        let manifest_configured_folder = manifest_folder.trim();
        if !manifest_configured_folder.is_empty() {
            let manifest_location =
                ManifestLocation::ManifestLocationFolder(String::from(manifest_configured_folder));
            return match self.manifest_file_resolve(manifest_configured_folder, manifest_name) {
                Some(manifest_found) => Ok((manifest_found, manifest_location)),
                None => Err(ManifestRefusal::ManifestUnavailabilityRefusal(
                    format!("the configured folder does not contain {manifest_name}"),
                    manifest_location,
                )),
            };
        }
        if let Some(manifest_folder) = self
            .manifest_entrance_context
            .manifest_context_folder
            .manifest_bundle_read()
            && !manifest_folder.trim().is_empty()
            && let Some(manifest_found) =
                self.manifest_file_resolve(&manifest_folder, manifest_name)
        {
            return Ok((
                manifest_found,
                ManifestLocation::ManifestLocationFolder(manifest_folder),
            ));
        }
        Ok((
            String::from(manifest_name),
            ManifestLocation::ManifestLocationSearch,
        ))
    }

    fn manifest_probe_run(
        &self,
        manifest_tool: &CourierExecutable,
        manifest_arguments: &[&str],
        manifest_output: usize,
        manifest_cancellation: &dyn Fn() -> bool,
    ) -> Result<CourierAnswer, ManifestRefusal> {
        operation::manifest_stop_check(manifest_cancellation)?;
        Ok(manifest_tool.courier_executable_run(
            CourierExecutableOrder {
                courier_order_arguments: manifest_arguments
                    .iter()
                    .copied()
                    .map(String::from)
                    .collect(),
                courier_order_deadline: MANIFEST_DEADLINE_MILLISECONDS,
                courier_order_output: manifest_output,
                courier_order_diagnostic: MANIFEST_STDERR_MAXIMUM,
            },
            manifest_cancellation,
        ))
    }

    fn version_run(
        &self,
        manifest_tool: &CourierExecutable,
        manifest_location: &ManifestLocation,
        manifest_cancellation: &dyn Fn() -> bool,
    ) -> Result<Option<String>, ManifestRefusal> {
        let manifest_verdict = self.manifest_probe_run(
            manifest_tool,
            &["-hide_banner", "-version"],
            MANIFEST_OUTPUT_MAXIMUM,
            manifest_cancellation,
        )?;
        operation::version_parse(manifest_verdict, manifest_location)
    }

    fn manifest_listing_run(
        &self,
        manifest_tool: &CourierExecutable,
        manifest_location: &ManifestLocation,
        manifest_cancellation: &dyn Fn() -> bool,
    ) -> Result<String, ManifestRefusal> {
        let manifest_encoders_answer = self.manifest_probe_run(
            manifest_tool,
            &["-hide_banner", "-encoders"],
            MANIFEST_OUTPUT_MAXIMUM,
            manifest_cancellation,
        )?;
        operation::manifest_list_parse(manifest_encoders_answer, "encoder list", manifest_location)
    }

    fn manifest_filters_run(
        &self,
        manifest_tool: &CourierExecutable,
        manifest_location: &ManifestLocation,
        manifest_cancellation: &dyn Fn() -> bool,
    ) -> Result<Vec<String>, ManifestRefusal> {
        let manifest_verdict = self.manifest_probe_run(
            manifest_tool,
            &["-hide_banner", "-filters"],
            MANIFEST_OUTPUT_MAXIMUM,
            manifest_cancellation,
        )?;
        operation::manifest_filters_parse(manifest_verdict, manifest_location)
    }

    fn manifest_row_run(
        &self,
        manifest_tool: &CourierExecutable,
        trial_case: &TrialCase,
        trial_location: &ManifestLocation,
        trial_cancellation: &dyn Fn() -> bool,
    ) -> Result<TrialRow, ManifestRefusal> {
        operation::manifest_stop_check(trial_cancellation)?;
        let trial_listing = reading::manifest_listing_read(&self.manifest_listing_run(
            manifest_tool,
            trial_location,
            trial_cancellation,
        )?);
        if trial_listing.is_empty() {
            return Err(ManifestRefusal::ManifestRefusalExecution(
                String::from("no encoder entries could be read"),
                trial_location.clone(),
            ));
        }
        let Some(trial_case) = RoundsmanDomain::roundsman_case_check(trial_case, &trial_listing)
        else {
            return Ok(operation::trial_row_finish(
                trial_case,
                Some("encoder not listed for this stream"),
            ));
        };
        operation::manifest_stop_check(trial_cancellation)?;
        let trial_order = operation::trial_order_build(&trial_case);
        let trial_verdict = manifest_tool.courier_executable_run(trial_order, trial_cancellation);
        operation::trial_answer_read(trial_verdict, &trial_case, trial_location)
    }
}
