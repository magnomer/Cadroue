use alloc::{string::String, vec::Vec};
use core::fmt::Write as _;

use super::super::contract::{
    MenderFinding, MenderKind, MenderPreservation, MenderProof, MenderRecovery,
};

const MENDER_KIND_LIST: [MenderKind; 11] = [
    MenderKind::MenderKindContainer,
    MenderKind::MenderKindTruncation,
    MenderKind::MenderKindTransport,
    MenderKind::MenderKindMetadata,
    MenderKind::MenderKindIndex,
    MenderKind::MenderKindFraming,
    MenderKind::MenderKindConfiguration,
    MenderKind::MenderKindTiming,
    MenderKind::MenderSecondaryKind,
    MenderKind::MenderSliceKind,
    MenderKind::MenderCodedKind,
];

const MENDER_RESTORATION_LIST: [MenderRecovery; 5] = [
    MenderRecovery::MenderFullRestoration,
    MenderRecovery::MenderPrefixRestoration,
    MenderRecovery::MenderDerivedRestoration,
    MenderRecovery::MenderLossyRestoration,
    MenderRecovery::MenderUnresolvedRestoration,
];

const MENDER_PRESERVATION_LIST: [MenderPreservation; 4] = [
    MenderPreservation::MenderExactPreservation,
    MenderPreservation::MenderPreservationPacket,
    MenderPreservation::MenderCodedPreservation,
    MenderPreservation::MenderPreservationLoss,
];

fn mender_code_find<Value: Copy + PartialEq>(mender_table: &[Value], mender_value: Value) -> usize {
    mender_table
        .iter()
        .position(|mender_item| *mender_item == mender_value)
        .unwrap_or(0)
}

pub(super) fn mender_stored_format(mender_findings: &[MenderFinding]) -> Vec<u8> {
    let mut mender_content = String::from("v1\n");
    for mender_entry in mender_findings {
        let _ = write!(
            mender_content,
            "{}|{}|{}|",
            mender_code_find(&MENDER_KIND_LIST, mender_entry.mender_finding_kind),
            mender_code_find(
                &MENDER_RESTORATION_LIST,
                mender_entry.mender_finding_restoration,
            ),
            mender_code_find(
                &MENDER_PRESERVATION_LIST,
                mender_entry.mender_finding_preservation,
            ),
        );
        for (mender_index, mender_proof) in mender_entry.mender_finding_proof.iter().enumerate() {
            if mender_index > 0 {
                mender_content.push(',');
            }
            match *mender_proof {
                MenderProof::MenderProofByte(mender_byte) => {
                    let _ = write!(mender_content, "b:{mender_byte}");
                }
                MenderProof::MenderProofStream(mender_stream) => {
                    let _ = write!(mender_content, "s:{mender_stream}");
                }
                MenderProof::MenderProofCount(mender_count, mender_total) => {
                    let _ = write!(mender_content, "c:{mender_count}:{mender_total}");
                }
            }
        }
        mender_content.push('\n');
    }
    mender_content.into_bytes()
}

pub(super) fn mender_stored_parse(
    mender_bytes: &[u8],
    mender_kinds: &[MenderKind],
) -> Option<Vec<MenderFinding>> {
    let mut mender_lines = core::str::from_utf8(mender_bytes).ok()?.lines();
    if mender_lines.next()? != "v1" {
        return None;
    }
    let mut mender_findings = Vec::new();
    for mender_line in mender_lines {
        if mender_line.is_empty() {
            continue;
        }
        let mut mender_parts = mender_line.split('|');
        let mender_kind = *MENDER_KIND_LIST.get(mender_parts.next()?.parse::<usize>().ok()?)?;
        let mender_restoration =
            *MENDER_RESTORATION_LIST.get(mender_parts.next()?.parse::<usize>().ok()?)?;
        let mender_preservation =
            *MENDER_PRESERVATION_LIST.get(mender_parts.next()?.parse::<usize>().ok()?)?;
        let mender_proof = mender_proof_parse(mender_parts.next().unwrap_or(""))?;
        if !mender_kinds.is_empty() && !mender_kinds.contains(&mender_kind) {
            continue;
        }
        let mender_evidence = mender_detail_format(&mender_proof);
        mender_findings.push(MenderFinding {
            mender_finding_kind: mender_kind,
            mender_finding_restoration: mender_restoration,
            mender_finding_preservation: mender_preservation,
            mender_finding_proof: mender_proof,
            mender_finding_evidence: mender_evidence,
            mender_finding_prefix: mender_restoration == MenderRecovery::MenderPrefixRestoration,
        });
    }
    Some(mender_findings)
}

fn mender_detail_format(mender_proofs: &[MenderProof]) -> String {
    let mut mender_output = String::new();
    for (mender_index, mender_proof) in mender_proofs.iter().enumerate() {
        if mender_index > 0 {
            mender_output.push_str(", ");
        }
        match *mender_proof {
            MenderProof::MenderProofByte(mender_byte) => {
                let _ = write!(mender_output, "byte {mender_byte}");
            }
            MenderProof::MenderProofStream(mender_stream) => {
                let _ = write!(mender_output, "stream {mender_stream}");
            }
            MenderProof::MenderProofCount(mender_count, mender_total) => {
                let _ = write!(mender_output, "{mender_count}/{mender_total}");
            }
        }
    }
    mender_output
}

fn mender_proof_parse(mender_content: &str) -> Option<Vec<MenderProof>> {
    if mender_content.is_empty() {
        return Some(Vec::new());
    }
    let mut mender_proofs = Vec::new();
    for mender_token in mender_content.split(',') {
        let mut mender_parts = mender_token.split(':');
        match mender_parts.next()? {
            "b" => mender_proofs.push(MenderProof::MenderProofByte(
                mender_parts.next()?.parse().ok()?,
            )),
            "s" => mender_proofs.push(MenderProof::MenderProofStream(
                mender_parts.next()?.parse().ok()?,
            )),
            "c" => mender_proofs.push(MenderProof::MenderProofCount(
                mender_parts.next()?.parse().ok()?,
                mender_parts.next()?.parse().ok()?,
            )),
            _ => return None,
        }
    }
    Some(mender_proofs)
}
