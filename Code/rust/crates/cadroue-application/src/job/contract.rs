use alloc::string::String;

use crate::wharf::contract::{WharfAllocation, WharfCleanup, WharfItem, WharfStage, WharfState};

#[derive(Clone, Debug, PartialEq)]
pub struct JobExecution {
    pub job_execution_item: WharfItem,
    pub job_execution_level: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobExitReading {
    pub job_exit_code: i32,
    pub job_exit_key: String,
    pub job_exit_symbol: Option<String>,
    pub job_exit_visibility: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobStageResult {
    JobStageCompletion,
    JobStageCancellation,
    JobStageRefusal {
        job_stage_reason: String,
        job_stage_cancellation: bool,
    },
    JobStageExit {
        job_stage_code: Option<i32>,
        job_stage_reason: String,
        job_stage_cancellation: bool,
    },
    JobStageBlockage {
        job_stage_reason: String,
        job_stage_cancellation: bool,
    },
    JobStageResolution {
        job_stage_state: WharfState,
    },
    JobStageFailure {
        job_stage_reason: String,
    },
}

pub trait JobContract {
    fn job_exit_read(job_exit_code: i32) -> JobExitReading;

    fn job_encoding_run(
        &self,
        job_program: &str,
        job_execution: &JobExecution,
        job_allocation: &WharfAllocation,
        job_cleanup: &mut WharfCleanup,
        job_cancellation: &(dyn Fn() -> bool + Send + Sync),
        job_output: &mut dyn FnMut(WharfStage, &str),
    ) -> JobStageResult;
}
