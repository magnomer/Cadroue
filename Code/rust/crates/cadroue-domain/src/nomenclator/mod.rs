pub mod contract;
mod pattern;
mod placement;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
};

use crate::nomenclator::contract::{
    CalligrapherRefusal, NomenclatorContract, NomenclatorPathPort, NomenclatorResolution,
    NomenclatorTarget, NomenclatorTargetRefusal,
};

pub(super) const NOMENCLATOR_CLAIM_CEILING: usize = 1_048_576;

pub struct NomenclatorEntrance;

impl NomenclatorContract for NomenclatorEntrance {
    fn nomenclator_span_read(
        nomenclator_pattern: &str,
    ) -> Option<(&str, &'static str, Option<u32>)> {
        pattern::nomenclator_span_read(nomenclator_pattern)
    }

    fn nomenclator_token_format(
        nomenclator_token: &str,
        nomenclator_count: Option<u32>,
    ) -> Option<String> {
        pattern::nomenclator_token_format(nomenclator_token, nomenclator_count)
    }

    fn nomenclator_pattern_format(
        nomenclator_pattern: &contract::NomenclatorPattern<'_>,
    ) -> Result<String, CalligrapherRefusal> {
        pattern::nomenclator_pattern_format(nomenclator_pattern)
    }

    fn nomenclator_target_resolve(
        nomenclator_target: &NomenclatorTarget<'_>,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<NomenclatorResolution, NomenclatorTargetRefusal> {
        placement::nomenclator_output_resolve(nomenclator_target, nomenclator_path_port, None)
    }

    fn nomenclator_sequence_resolve(
        nomenclator_target: &NomenclatorTarget<'_>,
        nomenclator_path_port: &dyn NomenclatorPathPort,
        nomenclator_sequence: &mut BTreeMap<String, usize>,
    ) -> Result<NomenclatorResolution, NomenclatorTargetRefusal> {
        placement::nomenclator_output_resolve(
            nomenclator_target,
            nomenclator_path_port,
            Some(nomenclator_sequence),
        )
    }

    fn nomenclator_source_check(
        nomenclator_output: &str,
        nomenclator_sources: &[String],
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<bool, NomenclatorTargetRefusal> {
        placement::nomenclator_duplicate_check(
            nomenclator_output,
            nomenclator_sources,
            nomenclator_path_port,
        )
    }

    fn nomenclator_staging_format(
        nomenclator_folder: &str,
        nomenclator_work: &[u8; 16],
        nomenclator_extension: &str,
        nomenclator_attempt: usize,
        nomenclator_path_port: &dyn NomenclatorPathPort,
    ) -> Result<String, NomenclatorTargetRefusal> {
        placement::nomenclator_staging_format(
            nomenclator_folder,
            nomenclator_work,
            nomenclator_extension,
            nomenclator_attempt,
            nomenclator_path_port,
        )
    }

    fn nomenclator_label_claim(
        nomenclator_base: &str,
        nomenclator_occupants: &[String],
        nomenclator_separator: char,
    ) -> Result<String, NomenclatorTargetRefusal> {
        if nomenclator_occupants.len() > NOMENCLATOR_CLAIM_CEILING {
            return Err(NomenclatorTargetRefusal::NomenclatorTargetCeiling);
        }
        nomenclator_ceiling_check(
            nomenclator_base,
            NomenclatorTargetRefusal::NomenclatorTargetCeiling,
        )?;
        let nomenclator_clean_base = nomenclator_base.trim();
        if nomenclator_clean_base.is_empty() {
            return Err(NomenclatorTargetRefusal::NomenclatorTargetOutput);
        }
        let mut nomenclator_registry = BTreeSet::new();
        for nomenclator_entry in nomenclator_occupants {
            nomenclator_ceiling_check(
                nomenclator_entry,
                NomenclatorTargetRefusal::NomenclatorTargetCeiling,
            )?;
            nomenclator_registry.insert(nomenclator_entry.trim().to_lowercase());
        }
        let mut nomenclator_attempt: usize = 1;
        loop {
            let (nomenclator_candidate, _) = nomenclator_numbered_format(
                nomenclator_clean_base,
                nomenclator_attempt,
                nomenclator_separator,
            )?;
            if !nomenclator_registry.contains(&nomenclator_candidate.trim().to_lowercase()) {
                return Ok(nomenclator_candidate);
            }
            nomenclator_attempt += 1;
        }
    }

    fn nomenclator_stem_split(nomenclator_leaf: &str) -> (&str, &str) {
        match nomenclator_leaf.rsplit_once('.') {
            Some((nomenclator_stem, nomenclator_extension)) if !nomenclator_stem.is_empty() => {
                (nomenclator_stem, nomenclator_extension)
            }
            _ => (nomenclator_leaf, ""),
        }
    }

    fn nomenclator_extension_normalize(nomenclator_extension: &str) -> &str {
        nomenclator_extension.trim().trim_start_matches('.')
    }
}

pub(super) fn nomenclator_ceiling_check<Refusal>(
    nomenclator_value: &str,
    nomenclator_refusal: Refusal,
) -> Result<(), Refusal> {
    if nomenclator_value.chars().count() > NOMENCLATOR_CLAIM_CEILING {
        return Err(nomenclator_refusal);
    }
    Ok(())
}

pub(super) fn nomenclator_numbered_format(
    nomenclator_base_name: &str,
    nomenclator_attempt: usize,
    nomenclator_separator: char,
) -> Result<(String, usize), NomenclatorTargetRefusal> {
    let mut nomenclator_name = String::from(nomenclator_base_name);
    let mut nomenclator_length = nomenclator_base_name.chars().count();
    if nomenclator_attempt != 1 {
        let nomenclator_suffix = nomenclator_attempt.to_string();
        nomenclator_segment_append(
            &mut nomenclator_name,
            &mut nomenclator_length,
            nomenclator_separator,
            &nomenclator_suffix,
        )?;
    }
    Ok((nomenclator_name, nomenclator_length))
}

pub(super) fn nomenclator_segment_append(
    nomenclator_name: &mut String,
    nomenclator_length: &mut usize,
    nomenclator_separator: char,
    nomenclator_piece: &str,
) -> Result<(), NomenclatorTargetRefusal> {
    *nomenclator_length = nomenclator_length
        .saturating_add(1)
        .saturating_add(nomenclator_piece.chars().count());
    if *nomenclator_length > NOMENCLATOR_CLAIM_CEILING {
        return Err(NomenclatorTargetRefusal::NomenclatorTargetCeiling);
    }
    nomenclator_name.push(nomenclator_separator);
    nomenclator_name.push_str(nomenclator_piece);
    Ok(())
}
