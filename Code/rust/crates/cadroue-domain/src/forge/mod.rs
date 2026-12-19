pub mod contract;

#[path = "audio.rs"]
mod forge_audio;

#[path = "composition.rs"]
mod forge_composition;

#[path = "evidence.rs"]
mod forge_evidence;

#[path = "exit.rs"]
mod forge_exit;

#[path = "fix.rs"]
mod forge_fix;

#[path = "graph.rs"]
mod forge_graph;

#[path = "pixel.rs"]
mod forge_pixel;

#[path = "plan.rs"]
mod forge_plan;

#[path = "steps.rs"]
mod forge_steps;

#[path = "video.rs"]
mod forge_video;

use alloc::{string::String, vec::Vec};

use crate::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessChain, JobProcessRecipe, JobProcessSuffix,
};
use crate::forge::contract::{
    ForgeContract, ForgeDisposition, ForgeExitReading, ForgePlan, ForgeRefusal, ForgeSource,
    ForgeStatus, ForgeTarget,
};
use crate::nomenclator::NomenclatorEntrance;
use crate::nomenclator::contract::{
    NomenclatorContract as _, NomenclatorPathPort, NomenclatorTargetRefusal,
};
use crate::outfitter::OutfitterEntrance;
use crate::outfitter::contract::OutfitterContract as _;
use crate::waybill::WaybillEntrance;
use crate::waybill::contract::{
    AcousticianIntent, ColoristIntent, FramerIntent, PathologistKind, WaybillContract as _,
    WaybillDossier, WaybillItem, WaybillStream,
};

use self::forge_evidence::{
    ForgeAudioEvidence, ForgeEvidence, ForgeVideoEvidence, forge_disposition_read,
    forge_inclusion_read, forge_tracks_read, forge_video_read,
};

pub struct ForgeEntrance;

impl ForgeContract for ForgeEntrance {
    fn forge_status_read(forge_item: &WaybillItem) -> ForgeStatus {
        let forge_target = ForgeTarget::default();
        let forge_evidence = forge_evidence_build(forge_item, &forge_target);
        ForgeStatus {
            forge_status_strategy: forge_plan::forge_strategy_resolve(&forge_evidence),
            forge_status_entirety: forge_evidence.forge_evidence_audio.forge_audio_entirety,
            forge_status_video: forge_evidence.forge_evidence_video.forge_video_disposition,
            forge_status_audio: forge_evidence.forge_evidence_audio.forge_audio_disposition,
        }
    }

    fn forge_plan_build(
        forge_item: &WaybillItem,
        forge_target: &ForgeTarget,
        forge_write_path: &str,
        forge_sources: &[ForgeSource],
        forge_path_port: &dyn NomenclatorPathPort,
    ) -> Result<ForgePlan, ForgeRefusal> {
        let forge_output = forge_resolution_check(forge_item, forge_write_path, forge_path_port)?;
        let forge_evidence = forge_evidence_build(forge_item, forge_target);
        forge_plan::forge_plan_build(
            forge_item,
            forge_target,
            &forge_output,
            &forge_evidence,
            forge_sources,
        )
    }

    fn forge_repair_build(
        forge_dossier: &WaybillDossier,
        forge_input: &str,
        forge_output: &str,
        forge_coding: Option<&str>,
    ) -> Option<JobProcessRecipe> {
        let forge_encoder = (forge_dossier.dossier_kind == PathologistKind::PathologistCodedFault)
            .then(|| forge_coding.and_then(OutfitterEntrance::outfitter_encoder_resolve))
            .flatten();
        let forge_leaf = forge_output.rsplit(['/', '\\']).next().unwrap_or("");
        let (_, forge_extension) = NomenclatorEntrance::nomenclator_stem_split(forge_leaf);
        forge_fix::forge_repair_build(
            forge_dossier,
            forge_input,
            forge_output,
            forge_extension,
            forge_encoder.as_deref(),
        )
    }

    fn forge_verification_build(forge_input: &str) -> JobProcessRecipe {
        forge_fix::forge_verification_build(forge_input)
    }

    fn forge_salvage_build(
        forge_input: &str,
        forge_origin: f64,
        forge_length: f64,
        forge_output: &str,
    ) -> JobProcessRecipe {
        forge_fix::forge_salvage_build(forge_input, forge_origin, forge_length, forge_output)
    }

    fn forge_preview_build(
        forge_crop: &FramerIntent,
        forge_color: &ColoristIntent,
        forge_audio: &AcousticianIntent,
    ) -> (Vec<JobProcessAdjustment>, Option<JobProcessChain>) {
        (
            forge_composition::forge_preview_build(
                forge_crop,
                &WaybillEntrance::waybill_intent_resolve(forge_color),
            ),
            forge_steps::forge_chain_resolve(
                &WaybillEntrance::waybill_chain_resolve(forge_audio, None).waybill_chain_entries,
                JobProcessSuffix::JobSuffixAbsence,
                None,
            ),
        )
    }

    fn forge_exit_read(forge_exit_code: i32) -> ForgeExitReading {
        forge_exit::forge_exit_read(forge_exit_code)
    }
}

fn forge_resolution_check(
    forge_item: &WaybillItem,
    forge_write_path: &str,
    forge_path_port: &dyn NomenclatorPathPort,
) -> Result<String, ForgeRefusal> {
    let forge_write_path = forge_write_path.trim();
    if forge_write_path.is_empty() {
        return Err(ForgeRefusal::ForgeRefusalTarget(
            NomenclatorTargetRefusal::NomenclatorTargetOutput,
        ));
    }
    let forge_sources = forge_plan::forge_sources_read(forge_item)?;
    if NomenclatorEntrance::nomenclator_source_check(
        forge_write_path,
        &forge_sources,
        forge_path_port,
    )
    .map_err(ForgeRefusal::ForgeRefusalTarget)?
    {
        return Err(ForgeRefusal::ForgeRefusalDuplicate);
    }
    Ok(String::from(forge_write_path))
}

fn forge_evidence_build(forge_item: &WaybillItem, forge_target: &ForgeTarget) -> ForgeEvidence {
    let forge_video = &forge_item.waybill_output.waybill_encoding_video;
    let forge_video_stream = &forge_video.waybill_video_stream;
    let forge_audio = &forge_item.waybill_output.waybill_encoding_audio;
    let forge_audio_stream = &forge_audio.waybill_audio_stream;
    let forge_chain = WaybillEntrance::waybill_chain_resolve(
        &forge_item.waybill_audio,
        forge_item
            .waybill_source_media
            .as_ref()
            .and_then(|forge_media| forge_media.notary_summary_samplerate),
    );
    let forge_tracks = forge_item.waybill_tracks.as_deref();
    let forge_video_inclusion = forge_tracks.map_or_else(
        || {
            OutfitterEntrance::outfitter_inclusion_read(
                &forge_video_stream.waybill_stream_selection,
            )
        },
        |forge_tracks| forge_inclusion_read(forge_tracks, WaybillStream::WaybillStreamVideo),
    );
    let forge_audio_inclusion = forge_tracks.map_or_else(
        || {
            OutfitterEntrance::outfitter_inclusion_read(
                &forge_audio_stream.waybill_stream_selection,
            )
        },
        |forge_tracks| forge_inclusion_read(forge_tracks, WaybillStream::WaybillStreamAudio),
    );
    let forge_video_evidence = forge_video_read(
        &forge_video.waybill_video_size,
        OutfitterEntrance::outfitter_video_resolve(
            &forge_video_stream.waybill_stream_encoder,
            &forge_video_stream.waybill_stream_rate,
            &forge_video_stream.waybill_stream_extras,
        ),
        forge_video_inclusion,
        OutfitterEntrance::outfitter_mode_read(&forge_video_stream.waybill_stream_mode),
        OutfitterEntrance::outfitter_source_check(&forge_video.waybill_video_fps),
        OutfitterEntrance::outfitter_source_check(&forge_video.waybill_video_size),
        WaybillEntrance::waybill_video_resolve(forge_item),
    );
    let forge_audio_evidence = ForgeAudioEvidence {
        forge_audio_disposition: forge_disposition_read(
            forge_audio_inclusion,
            OutfitterEntrance::outfitter_mode_read(&forge_audio_stream.waybill_stream_mode),
            false,
        ),
        forge_audio_evidence: OutfitterEntrance::outfitter_audio_resolve(
            &forge_audio_stream.waybill_stream_encoder,
            &forge_audio_stream.waybill_stream_rate,
        ),
        forge_audio_entirety: forge_tracks.is_none()
            && OutfitterEntrance::outfitter_selection_read(
                &forge_audio_stream.waybill_stream_selection,
            ),
        forge_sample_source: OutfitterEntrance::outfitter_source_check(
            &forge_audio.waybill_audio_sample,
        ),
        forge_channels_source: OutfitterEntrance::outfitter_source_check(
            &forge_audio.waybill_audio_channels,
        ),
    };
    let forge_evidence_tracks = forge_tracks.map(|forge_tracks| {
        forge_tracks_read(
            forge_tracks,
            forge_video_evidence.forge_video_disposition,
            forge_audio_evidence.forge_audio_disposition,
        )
    });
    ForgeEvidence {
        forge_evidence_video: forge_video_evidence,
        forge_evidence_audio: forge_audio_evidence,
        forge_evidence_tracks,
        forge_evidence_chain: forge_chain.waybill_chain_entries,
        forge_evidence_pass: forge_chain.waybill_chain_pass,
        forge_evidence_muxer: OutfitterEntrance::outfitter_muxer_resolve(
            &forge_item.waybill_output.waybill_encoding_container,
            &forge_plan::forge_leaf_read(
                &forge_target.forge_target_base,
                NomenclatorEntrance::nomenclator_extension_normalize(
                    &forge_target.forge_target_extension,
                ),
            ),
        ),
    }
}
