pub mod contract;

use alloc::{string::String, vec::Vec};

use cadroue_domain::notary::contract::{
    NotaryAcquisitionPort, NotaryAnchorPort, NotaryFrameOrder, NotaryFramePort, NotaryObservation,
    NotaryRefusal, NotarySample, NotarySource, NotarySpanReading,
};

use crate::courier::contract::{
    CourierAttemptPort, CourierOrder, CourierOutput, CourierStreamEnd, CourierStreamOrder,
    CourierStreamPort, CourierStreamSink,
};
use crate::notary::contract::NotaryContract;

mod command;
mod field;
mod reading;
mod response;
mod survey;
mod verdict;

pub struct NotaryEntrance<Runner> {
    notary_runner: Runner,
}

impl<Runner: CourierAttemptPort> NotaryEntrance<Runner> {
    fn notary_attempt_run(
        &self,
        notary_order: Result<CourierOrder, NotaryRefusal>,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CourierOutput, NotaryRefusal> {
        verdict::notary_cancellation_check(
            notary_cancellation,
            "the caller cancelled before the run started",
        )?;
        let notary_order = notary_order?;
        verdict::notary_answer_read(
            self.notary_runner
                .courier_attempt_run(&notary_order, notary_cancellation),
        )
    }

    fn notary_scan_run(
        &self,
        notary_order: Result<CourierOrder, NotaryRefusal>,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<CourierOutput, NotaryRefusal> {
        let notary_output = self.notary_attempt_run(notary_order, notary_cancellation)?;
        verdict::notary_output_check(&notary_output, command::NOTARY_SCAN_MAXIMUM)?;
        verdict::notary_exit_check(&notary_output)?;
        Ok(notary_output)
    }
}

impl<Runner> NotaryContract<Runner> for NotaryEntrance<Runner> {
    fn notary_create(notary_runner: Runner) -> Self {
        NotaryEntrance { notary_runner }
    }
}

impl<Runner: CourierAttemptPort> NotaryAcquisitionPort for NotaryEntrance<Runner> {
    fn notary_observation_read(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<NotaryObservation, NotaryRefusal> {
        let notary_order =
            command::notary_order_build(notary_probe, &notary_source.notary_source_path);
        let notary_output = self.notary_attempt_run(notary_order, notary_cancellation)?;
        verdict::notary_output_read(notary_output, notary_cancellation)
    }
}

impl<Runner: CourierAttemptPort> NotaryAnchorPort for NotaryEntrance<Runner> {
    fn notary_span_scan(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_origin: i64,
        notary_end: i64,
        notary_container_origin: i64,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<NotarySpanReading, NotaryRefusal> {
        let notary_span = (notary_origin, notary_end);
        let notary_order = command::notary_span_build(
            notary_probe,
            &notary_source.notary_source_path,
            notary_span,
            notary_container_origin,
        );
        let notary_output = self.notary_scan_run(notary_order, notary_cancellation)?;
        Ok(survey::notary_span_parse(
            &notary_output.courier_output_stdout,
            notary_span,
            notary_container_origin,
        ))
    }

    fn notary_damage_scan(
        &self,
        notary_probe: &str,
        notary_source: NotarySource,
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> Result<Vec<NotarySample>, NotaryRefusal> {
        let notary_order =
            command::notary_damage_build(notary_probe, &notary_source.notary_source_path);
        let notary_output = self.notary_scan_run(notary_order, notary_cancellation)?;
        Ok(survey::notary_damage_parse(
            &notary_output.courier_output_stdout,
        ))
    }
}

impl<Runner: CourierStreamPort> NotaryFramePort for NotaryEntrance<Runner> {
    fn notary_frame_read(
        &self,
        notary_frame_order: &NotaryFrameOrder<'_>,
        notary_frame_output: &mut dyn FnMut(&[u8]),
        notary_cancellation: &(dyn Fn() -> bool + Send + Sync),
    ) -> bool {
        if notary_cancellation() {
            return false;
        }
        let notary_frame_timing = notary_frame_order.notary_frame_timing;
        if notary_frame_timing.notary_frame_slice == 0
            || notary_frame_timing.notary_frame_timeout == 0
        {
            return false;
        }
        let Some(notary_frame_arguments) = command::notary_frame_build(notary_frame_order) else {
            return false;
        };
        let notary_stream_order = CourierStreamOrder {
            courier_stream_executable: String::from(notary_frame_order.notary_frame_encoder),
            courier_stream_arguments: notary_frame_arguments,
            courier_stream_level: String::new(),
            courier_stream_slice: notary_frame_timing.notary_frame_slice,
            courier_stream_timeout: notary_frame_timing.notary_frame_timeout,
            courier_stream_drain: notary_frame_timing.notary_frame_drain,
        };
        let mut notary_stream_sink = CourierStreamSink {
            courier_stream_output: notary_frame_output,
            courier_stream_diagnostic: &mut |_| {},
        };
        let notary_stream_evidence = self.notary_runner.courier_stream_run(
            &notary_stream_order,
            &mut notary_stream_sink,
            notary_cancellation,
        );
        notary_stream_evidence.courier_stream_end == CourierStreamEnd::CourierStreamExit(0)
            && notary_stream_evidence.courier_stream_output.is_none()
            && notary_stream_evidence.courier_stream_diagnostic.is_none()
            && notary_stream_evidence.courier_stream_cleanup.is_none()
    }
}
