pub mod contract;

use alloc::string::String;
use alloc::vec::Vec;

use cadroue_domain::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessAnswer, JobProcessChain, JobProcessPort, JobProcessRecipe,
    JobProcessStatus,
};

use crate::courier::contract::{
    COURIER_PIPE_MILLISECONDS, COURIER_SLICE_MILLISECONDS, COURIER_WAIT_MILLISECONDS,
    CourierAnswer, CourierContract, CourierEnd, CourierEvidence, CourierExecutableTarget,
    CourierStreamOrder, CourierStreamPort, CourierStreamSink,
};
use crate::forge::ForgeEntrance;
use crate::forge::contract::ForgeContract;

mod answer;
mod tail;
mod verdict;

use tail::{CourierLine, CourierTail};

const COURIER_DIAGNOSTIC_LIMIT: usize = 64 * 1024;

pub struct CourierEntrance<Runner> {
    courier_runner: Runner,
}

impl<Runner> CourierEntrance<Runner> {
    pub fn courier_answer_read(
        courier_evidence: CourierEvidence,
        courier_bounds: (u64, usize, usize),
    ) -> CourierAnswer {
        answer::courier_answer_read(courier_bounds, courier_evidence)
    }

    pub fn courier_executable_parse(
        courier_executable_path: &str,
        courier_arguments: &[String],
    ) -> Result<CourierExecutableTarget, String> {
        verdict::courier_executable_parse(courier_executable_path, courier_arguments)
    }

    pub fn courier_evidence_create(courier_end: CourierEnd) -> CourierEvidence {
        answer::courier_evidence_create(courier_end)
    }

    pub fn courier_tail_append(
        courier_bytes: &mut Vec<u8>,
        courier_slice: &[u8],
        courier_bound_bytes: usize,
    ) {
        tail::courier_tail_append(courier_bytes, courier_slice, courier_bound_bytes);
    }
}

impl<Runner: CourierStreamPort> CourierContract<Runner> for CourierEntrance<Runner> {
    fn courier_create(courier_runner: Runner) -> Self {
        CourierEntrance { courier_runner }
    }

    fn courier_run(
        &self,
        courier_program: &str,
        courier_level: &str,
        job_recipe: &JobProcessRecipe,
        courier_cancellation: &dyn Fn() -> bool,
        courier_output: &mut dyn FnMut(&str),
    ) -> JobProcessAnswer {
        let job_arguments = ForgeEntrance.forge_argument_write(job_recipe);
        let courier_target =
            match verdict::courier_executable_parse(courier_program, &job_arguments) {
                Ok(
                    CourierExecutableTarget::CourierTargetPath(courier_path)
                    | CourierExecutableTarget::CourierTargetName(courier_path),
                ) => courier_path,
                Err(job_message) => {
                    return JobProcessAnswer::JobAnswerInterruption {
                        job_process_status: JobProcessStatus::JobProcessRefusal,
                        job_process_cancellation: false,
                        job_process_reason: job_message,
                    };
                }
            };
        let mut job_tail = CourierTail::courier_tail_create(COURIER_DIAGNOSTIC_LIMIT);
        let mut courier_line = CourierLine::courier_line_create();
        let job_order_stream = CourierStreamOrder {
            courier_stream_executable: courier_target,
            courier_stream_arguments: job_arguments,
            courier_stream_level: String::from(courier_level),
            courier_stream_slice: COURIER_SLICE_MILLISECONDS,
            courier_stream_timeout: COURIER_WAIT_MILLISECONDS,
            courier_stream_drain: COURIER_PIPE_MILLISECONDS,
        };
        let mut courier_output_append = |courier_bytes: &[u8]| {
            for courier_entry in courier_line.courier_line_append(courier_bytes) {
                courier_output(&courier_entry);
            }
        };
        let mut job_diagnostic_append = |job_bytes: &[u8]| job_tail.courier_tail_append(job_bytes);
        let mut job_sink = CourierStreamSink {
            courier_stream_output: &mut courier_output_append,
            courier_stream_diagnostic: &mut job_diagnostic_append,
        };
        let job_evidence = self.courier_runner.courier_stream_run(
            &job_order_stream,
            &mut job_sink,
            courier_cancellation,
        );
        if let Some(courier_entry) = courier_line.courier_line_finish() {
            courier_output(&courier_entry);
        }
        let courier_analysis_flag =
            matches!(job_recipe, JobProcessRecipe::JobAnalysisRecipe { .. });
        verdict::courier_answer_read(job_evidence, job_tail, courier_analysis_flag)
    }
}

impl<Runner: CourierStreamPort> JobProcessPort for CourierEntrance<Runner> {
    fn job_process_run(
        &self,
        job_program: &str,
        job_level: &str,
        job_recipe: &JobProcessRecipe,
        job_cancellation: &dyn Fn() -> bool,
        job_output: &mut dyn FnMut(&str),
    ) -> JobProcessAnswer {
        self.courier_run(
            job_program,
            job_level,
            job_recipe,
            job_cancellation,
            job_output,
        )
    }

    fn job_list_format(&self, job_parts: &[String]) -> String {
        ForgeEntrance.forge_list_format(job_parts)
    }

    fn job_picture_format(&self, job_adjustments: &[JobProcessAdjustment]) -> String {
        ForgeEntrance.forge_picture_format(job_adjustments)
    }

    fn job_chain_format(&self, job_chain: &JobProcessChain) -> String {
        ForgeEntrance.forge_chain_format(job_chain)
    }
}
