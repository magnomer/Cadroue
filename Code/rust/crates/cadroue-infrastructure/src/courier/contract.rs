use alloc::{boxed::Box, string::String, vec::Vec};

use cadroue_domain::forge::contract::job_process::{JobProcessAnswer, JobProcessRecipe};

pub const COURIER_SLICE_MILLISECONDS: u64 = 20;
pub const COURIER_WAIT_MILLISECONDS: u64 = 5_000;
pub const COURIER_PIPE_MILLISECONDS: u64 = 2_000;

#[derive(Debug, Eq, PartialEq)]
pub struct CourierOrder {
    pub courier_order_executable: String,
    pub courier_order_arguments: Vec<String>,
    pub courier_order_deadline: u64,
    pub courier_order_output: usize,
    pub courier_order_diagnostic: usize,
    pub courier_order_tail: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct CourierOutput {
    pub courier_output_code: i32,
    pub courier_output_stdout: String,
    pub courier_output_diagnostic: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CourierFault {
    CourierFaultUnavailability,
    CourierFaultLimit,
    CourierFaultTimeout,
    CourierFaultCancellation,
}

#[derive(Debug, Eq, PartialEq)]
pub struct CourierCleanup {
    pub courier_cleanup_fault: CourierFault,
    pub courier_cleanup_reason: String,
}

#[derive(Debug, Eq, PartialEq)]
pub enum CourierAnswer {
    CourierAnswerCompletion(CourierOutput),
    CourierAnswerUnavailability(String),
    CourierAnswerLimit(String),
    CourierAnswerTimeout(String),
    CourierAnswerCancellation,
    CourierAnswerCleanup(CourierCleanup),
}

pub enum CourierEnd {
    CourierEndRefusal(String),
    CourierEndStoppage,
    CourierEndDeadline,
    CourierEndLimit,
    CourierEndUncertainty(String),
    CourierEndExit(i32),
}

#[derive(Default)]
pub struct CourierStream {
    pub courier_stream_bytes: Vec<u8>,
    pub courier_stream_limit: bool,
    pub courier_stream_failure: Option<String>,
}

pub struct CourierEvidence {
    pub courier_evidence_end: CourierEnd,
    pub courier_evidence_cleanup: Option<String>,
    pub courier_evidence_output: Option<CourierStream>,
    pub courier_evidence_diagnostic: Option<CourierStream>,
}

pub trait CourierAttemptPort: Send + Sync {
    fn courier_attempt_run(
        &self,
        courier_order: &CourierOrder,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierAnswer;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourierFingerprint {
    pub courier_fingerprint_volume: u64,
    pub courier_fingerprint_file: [u8; 16],
}

#[derive(Debug, Eq, PartialEq)]
pub enum CourierExecutableFailure {
    CourierExecutableCancellation,
    CourierExecutableDrift,
    CourierExecutableUnavailability(String),
}

pub struct CourierExecutableOrder {
    pub courier_order_arguments: Vec<String>,
    pub courier_order_deadline: u64,
    pub courier_order_output: usize,
    pub courier_order_diagnostic: usize,
}

pub type CourierExecutableOperation =
    Box<dyn Fn(CourierExecutableOrder, &dyn Fn() -> bool) -> CourierAnswer + Send>;

pub type CourierExecutableValidation =
    Box<dyn Fn(&str, &dyn Fn() -> bool) -> Result<(), CourierExecutableFailure> + Send>;

pub struct CourierExecutableEvidence {
    pub courier_executable_fingerprint: CourierFingerprint,
    pub courier_executable_validation: CourierExecutableValidation,
    pub courier_executable_operation: CourierExecutableOperation,
}

pub trait CourierExecutablePort: Send + Sync {
    fn courier_executable_prepare(
        &self,
        courier_program: &str,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> Result<CourierExecutableEvidence, CourierExecutableFailure>;
}

pub struct CourierExecutable(CourierExecutableEvidence);

impl CourierExecutable {
    pub fn courier_executable_open(
        courier_port: &dyn CourierExecutablePort,
        courier_program: &str,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> Result<CourierExecutable, CourierExecutableFailure> {
        courier_port
            .courier_executable_prepare(courier_program, courier_cancellation)
            .map(Self)
    }

    pub fn courier_fingerprint_read(&self) -> &CourierFingerprint {
        &self.0.courier_executable_fingerprint
    }

    pub fn courier_executable_validate(
        &self,
        courier_program: &str,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> Result<(), CourierExecutableFailure> {
        (self.0.courier_executable_validation)(courier_program, courier_cancellation)
    }

    pub fn courier_executable_run(
        &self,
        courier_order: CourierExecutableOrder,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierAnswer {
        (self.0.courier_executable_operation)(courier_order, courier_cancellation)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct CourierStreamOrder {
    pub courier_stream_executable: String,
    pub courier_stream_arguments: Vec<String>,
    pub courier_stream_level: String,
    pub courier_stream_slice: u64,
    pub courier_stream_timeout: u64,
    pub courier_stream_drain: u64,
}

pub struct CourierStreamSink<'contact> {
    pub courier_stream_output: &'contact mut dyn FnMut(&[u8]),
    pub courier_stream_diagnostic: &'contact mut dyn FnMut(&[u8]),
}

#[derive(Debug, Eq, PartialEq)]
pub enum CourierStreamEnd {
    CourierStreamRefusal(String),
    CourierStreamStoppage,
    CourierStreamUncertainty(String),
    CourierStreamExit(i32),
}

#[derive(Debug, Eq, PartialEq)]
pub struct CourierStreamEvidence {
    pub courier_stream_exit: bool,
    pub courier_stream_end: CourierStreamEnd,
    pub courier_stream_cleanup: Option<String>,
    pub courier_stream_output: Option<String>,
    pub courier_stream_diagnostic: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CourierExecutableTarget {
    CourierTargetPath(String),
    CourierTargetName(String),
}

pub trait CourierStreamPort: Send + Sync {
    fn courier_stream_run(
        &self,
        courier_order: &CourierStreamOrder,
        courier_sink: &mut CourierStreamSink<'_>,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierStreamEvidence;
}

pub trait CourierContract<Runner: CourierStreamPort>: Sized {
    fn courier_create(courier_runner: Runner) -> Self;

    fn courier_run(
        &self,
        courier_program: &str,
        courier_level: &str,
        job_recipe: &JobProcessRecipe,
        courier_cancellation: &dyn Fn() -> bool,
        courier_output: &mut dyn FnMut(&str),
    ) -> JobProcessAnswer;
}
