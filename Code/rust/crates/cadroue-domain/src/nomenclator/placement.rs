use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use core::fmt::Write;

use super::pattern::calligrapher_device_check;
use super::{
    NOMENCLATOR_CLAIM_CEILING, NomenclatorEntrance, nomenclator_ceiling_check,
    nomenclator_numbered_format, nomenclator_segment_append,
};
use crate::nomenclator::contract::{
    NomenclatorContract, NomenclatorPathPort, NomenclatorPolicy, NomenclatorResolution,
    NomenclatorTarget, NomenclatorTargetRefusal,
};

const NOMENCLATOR_SUFFIX_DEFAULT: &str = "_1";
const NOMENCLATOR_STAGING_SUFFIX: &str = ".cadstage";

pub(super) fn nomenclator_output_resolve(
    nomenclator_target: &NomenclatorTarget<'_>,
    nomenclator_path_port: &dyn NomenclatorPathPort,
    nomenclator_sequence: Option<&mut BTreeMap<String, usize>>,
) -> Result<NomenclatorResolution, NomenclatorTargetRefusal> {
    let nomenclator_folder = nomenclator_target.nomenclator_target_folder;
    let nomenclator_extension = NomenclatorEntrance::nomenclator_extension_normalize(
        nomenclator_target.nomenclator_target_extension,
    );
    let nomenclator_base = nomenclator_target.nomenclator_target_base.trim();
    if nomenclator_base.is_empty() {
        return Err(NomenclatorTargetRefusal::NomenclatorTargetOutput);
    }
    if calligrapher_device_check(nomenclator_base) {
        return Err(NomenclatorTargetRefusal::NomenclatorTargetLeaf);
    }
    if nomenclator_target.nomenclator_target_policy == NomenclatorPolicy::NomenclatorPolicySequence
    {
        let (nomenclator_output, nomenclator_key) = nomenclator_name_claim(
            nomenclator_target.nomenclator_target_paths,
            nomenclator_folder,
            nomenclator_base,
            nomenclator_extension,
            nomenclator_path_port,
            nomenclator_sequence,
        )?;
        return Ok(NomenclatorResolution {
            nomenclator_resolution_output: nomenclator_output,
            nomenclator_resolution_key: Some(nomenclator_key),
        });
    }

    let nomenclator_registry = nomenclator_target.nomenclator_target_paths;
    let (nomenclator_output, nomenclator_identity, nomenclator_collision) =
        nomenclator_output_read(
            nomenclator_registry,
            nomenclator_folder,
            nomenclator_base,
            nomenclator_extension,
            nomenclator_path_port,
        )?;
    if !nomenclator_collision {
        return Ok(NomenclatorResolution {
            nomenclator_resolution_output: nomenclator_output,
            nomenclator_resolution_key: Some(nomenclator_identity),
        });
    }

    let (nomenclator_free_output, nomenclator_free_key) = nomenclator_free_read(
        nomenclator_target,
        nomenclator_registry,
        nomenclator_base,
        nomenclator_extension,
        nomenclator_path_port,
    )?;
    Ok(NomenclatorResolution {
        nomenclator_resolution_output: nomenclator_free_output,
        nomenclator_resolution_key: Some(nomenclator_free_key),
    })
}

pub(super) fn nomenclator_duplicate_check(
    nomenclator_output: &str,
    nomenclator_sources: &[String],
    nomenclator_path_port: &dyn NomenclatorPathPort,
) -> Result<bool, NomenclatorTargetRefusal> {
    let mut nomenclator_probe = Vec::new();
    for nomenclator_source in nomenclator_sources {
        let Some((nomenclator_folder, nomenclator_leaf)) =
            nomenclator_path_port.nomenclator_path_split(nomenclator_source)
        else {
            continue;
        };
        if let Ok((_, nomenclator_key)) =
            nomenclator_path_port.nomenclator_path_read(nomenclator_folder, nomenclator_leaf)
        {
            nomenclator_probe.push(nomenclator_key);
        }
    }
    if nomenclator_probe.is_empty() {
        return Ok(false);
    }

    let (nomenclator_folder, nomenclator_leaf) = nomenclator_path_port
        .nomenclator_path_split(nomenclator_output)
        .ok_or(NomenclatorTargetRefusal::NomenclatorTargetFolder)?;
    let (_, nomenclator_identity) =
        nomenclator_path_port.nomenclator_path_read(nomenclator_folder, nomenclator_leaf)?;
    Ok(nomenclator_probe
        .iter()
        .any(|nomenclator_path| nomenclator_path == &nomenclator_identity))
}

pub(super) fn nomenclator_staging_format(
    nomenclator_folder: &str,
    nomenclator_work: &[u8; 16],
    nomenclator_extension: &str,
    nomenclator_attempt: usize,
    nomenclator_path_port: &dyn NomenclatorPathPort,
) -> Result<String, NomenclatorTargetRefusal> {
    let nomenclator_candidate = nomenclator_stem_format(
        &nomenclator_work_format(nomenclator_work),
        NOMENCLATOR_STAGING_SUFFIX,
        nomenclator_attempt.max(1),
    );
    let (nomenclator_output, _) = nomenclator_leaf_read(
        nomenclator_folder,
        &nomenclator_candidate,
        NomenclatorEntrance::nomenclator_extension_normalize(nomenclator_extension),
        nomenclator_path_port,
    )?;
    Ok(nomenclator_output)
}

fn nomenclator_inputs_check(
    nomenclator_folder_path: &str,
    nomenclator_base_name: &str,
    nomenclator_extension: &str,
) -> Result<usize, NomenclatorTargetRefusal> {
    let nomenclator_folder_length = nomenclator_folder_path.chars().count();
    if nomenclator_folder_length > NOMENCLATOR_CLAIM_CEILING {
        return Err(NomenclatorTargetRefusal::NomenclatorTargetCeiling);
    }
    for nomenclator_value in [nomenclator_base_name, nomenclator_extension] {
        nomenclator_ceiling_check(
            nomenclator_value,
            NomenclatorTargetRefusal::NomenclatorTargetCeiling,
        )?;
    }
    Ok(nomenclator_folder_length)
}

fn nomenclator_leaf_read(
    nomenclator_folder_path: &str,
    nomenclator_base_name: &str,
    nomenclator_extension: &str,
    nomenclator_path_port: &dyn NomenclatorPathPort,
) -> Result<(String, String), NomenclatorTargetRefusal> {
    let nomenclator_folder_length = nomenclator_inputs_check(
        nomenclator_folder_path,
        nomenclator_base_name,
        nomenclator_extension,
    )?;
    let nomenclator_empty_extension = nomenclator_extension.chars().all(char::is_whitespace);
    let nomenclator_file_name = nomenclator_leaf_format(
        nomenclator_base_name,
        1,
        nomenclator_extension,
        nomenclator_empty_extension,
        nomenclator_folder_length,
    )?;
    nomenclator_path_port.nomenclator_path_read(nomenclator_folder_path, &nomenclator_file_name)
}

fn nomenclator_name_claim(
    nomenclator_taken_paths: &BTreeSet<String>,
    nomenclator_folder_path: &str,
    nomenclator_base_name: &str,
    nomenclator_extension: &str,
    nomenclator_path_port: &dyn NomenclatorPathPort,
    nomenclator_sequence: Option<&mut BTreeMap<String, usize>>,
) -> Result<(String, String), NomenclatorTargetRefusal> {
    let nomenclator_folder_length = nomenclator_inputs_check(
        nomenclator_folder_path,
        nomenclator_base_name,
        nomenclator_extension,
    )?;
    let nomenclator_empty_extension = nomenclator_extension.chars().all(char::is_whitespace);
    let mut nomenclator_seed = 1;
    let nomenclator_cursor = if let Some(nomenclator_sequence) = nomenclator_sequence {
        let nomenclator_file_name = nomenclator_leaf_format(
            nomenclator_base_name,
            1,
            nomenclator_extension,
            nomenclator_empty_extension,
            nomenclator_folder_length,
        )?;
        let (nomenclator_output, nomenclator_key) = nomenclator_path_port
            .nomenclator_path_read(nomenclator_folder_path, &nomenclator_file_name)?;
        if !nomenclator_taken_paths.contains(&nomenclator_key) {
            return Ok((nomenclator_output, nomenclator_key));
        }
        nomenclator_sequence.entry(nomenclator_key).or_insert(2)
    } else {
        &mut nomenclator_seed
    };
    loop {
        let nomenclator_file_name = nomenclator_leaf_format(
            nomenclator_base_name,
            *nomenclator_cursor,
            nomenclator_extension,
            nomenclator_empty_extension,
            nomenclator_folder_length,
        )?;
        let (nomenclator_output, nomenclator_identity) = nomenclator_path_port
            .nomenclator_path_read(nomenclator_folder_path, &nomenclator_file_name)?;
        *nomenclator_cursor += 1;
        if !nomenclator_taken_paths.contains(nomenclator_identity.as_str()) {
            return Ok((nomenclator_output, nomenclator_identity));
        }
    }
}

fn nomenclator_leaf_format(
    nomenclator_base_name: &str,
    nomenclator_attempt: usize,
    nomenclator_extension: &str,
    nomenclator_empty_extension: bool,
    nomenclator_folder_length: usize,
) -> Result<String, NomenclatorTargetRefusal> {
    let (mut nomenclator_name, mut nomenclator_length) =
        nomenclator_numbered_format(nomenclator_base_name, nomenclator_attempt, '_')?;
    if !nomenclator_empty_extension {
        nomenclator_segment_append(
            &mut nomenclator_name,
            &mut nomenclator_length,
            '.',
            nomenclator_extension,
        )?;
    }
    if nomenclator_folder_length.saturating_add(nomenclator_length) > NOMENCLATOR_CLAIM_CEILING {
        return Err(NomenclatorTargetRefusal::NomenclatorTargetCeiling);
    }
    Ok(nomenclator_name)
}

fn nomenclator_work_format(nomenclator_work: &[u8; 16]) -> String {
    let mut nomenclator_hex = String::with_capacity(32);
    for nomenclator_byte in nomenclator_work {
        let _ = write!(nomenclator_hex, "{nomenclator_byte:02x}");
    }
    nomenclator_hex
}

fn nomenclator_stem_format(
    nomenclator_base: &str,
    nomenclator_suffix: &str,
    nomenclator_attempt: usize,
) -> String {
    let nomenclator_configured_suffix = nomenclator_suffix.trim();
    let nomenclator_effective_suffix = if nomenclator_configured_suffix.is_empty() {
        NOMENCLATOR_SUFFIX_DEFAULT
    } else {
        nomenclator_configured_suffix
    };
    if nomenclator_attempt == 1 {
        format!("{nomenclator_base}{nomenclator_effective_suffix}")
    } else {
        format!("{nomenclator_base}{nomenclator_effective_suffix} ({nomenclator_attempt})")
    }
}

fn nomenclator_free_read(
    nomenclator_target: &NomenclatorTarget<'_>,
    nomenclator_registry: &BTreeSet<String>,
    nomenclator_base: &str,
    nomenclator_extension: &str,
    nomenclator_path_port: &dyn NomenclatorPathPort,
) -> Result<(String, String), NomenclatorTargetRefusal> {
    let mut nomenclator_attempt: usize = 1;
    loop {
        let nomenclator_candidate_base = nomenclator_stem_format(
            nomenclator_base,
            nomenclator_target.nomenclator_target_suffix,
            nomenclator_attempt,
        );
        let (nomenclator_output, nomenclator_identity, nomenclator_collision) =
            nomenclator_output_read(
                nomenclator_registry,
                nomenclator_target.nomenclator_target_folder,
                &nomenclator_candidate_base,
                nomenclator_extension,
                nomenclator_path_port,
            )?;
        if !nomenclator_collision {
            return Ok((nomenclator_output, nomenclator_identity));
        }
        nomenclator_attempt = nomenclator_attempt.saturating_add(1);
    }
}

fn nomenclator_output_read(
    nomenclator_registry: &BTreeSet<String>,
    nomenclator_folder: &str,
    nomenclator_base: &str,
    nomenclator_extension: &str,
    nomenclator_path_port: &dyn NomenclatorPathPort,
) -> Result<(String, String, bool), NomenclatorTargetRefusal> {
    let (nomenclator_output, nomenclator_identity) = nomenclator_leaf_read(
        nomenclator_folder,
        nomenclator_base,
        nomenclator_extension,
        nomenclator_path_port,
    )?;
    let nomenclator_collision = nomenclator_registry.contains(nomenclator_identity.as_str());
    Ok((
        nomenclator_output,
        nomenclator_identity,
        nomenclator_collision,
    ))
}
