use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use cadroue_domain::roundsman::contract::{ManifestEntry, RoundsmanGroup};

const VERSION_BANNER: &str = "ffmpeg version ";

pub(super) fn version_read(manifest_content: &str) -> String {
    manifest_content
        .lines()
        .map(str::trim)
        .find(|manifest_line| !manifest_line.is_empty())
        .filter(|manifest_line| {
            manifest_line
                .get(..VERSION_BANNER.len())
                .is_some_and(|manifest_head| manifest_head.eq_ignore_ascii_case(VERSION_BANNER))
        })
        .and_then(|manifest_line| manifest_line.get(VERSION_BANNER.len()..))
        .and_then(|manifest_rest| manifest_rest.split_whitespace().next())
        .map_or_else(String::new, ToString::to_string)
}

pub(super) fn manifest_listing_read(manifest_content: &str) -> Vec<ManifestEntry> {
    let mut manifest_result = Vec::new();
    let mut manifest_listing = false;
    for manifest_line in manifest_content.lines() {
        if !manifest_listing {
            manifest_listing = manifest_line.contains("------");
            continue;
        }
        let mut manifest_parts = manifest_line.split_whitespace();
        let (Some(manifest_flags), Some(manifest_name)) =
            (manifest_parts.next(), manifest_parts.next())
        else {
            continue;
        };
        if manifest_flags.len() != 6 || !manifest_flags_check(manifest_flags) {
            continue;
        }
        let manifest_group = match manifest_flags.as_bytes().first() {
            Some(b'V') => Some(RoundsmanGroup::RoundsmanGroupVideo),
            Some(b'A') => Some(RoundsmanGroup::RoundsmanGroupAudio),
            _ => None,
        };
        let manifest_family = manifest_line
            .trim_end()
            .rsplit_once("(codec ")
            .and_then(|(_, manifest_token)| manifest_token.strip_suffix(')'))
            .filter(|manifest_name| {
                !manifest_name.is_empty() && !manifest_name.contains(char::is_whitespace)
            })
            .map(String::from);
        manifest_result.push(ManifestEntry {
            manifest_entry_group: manifest_group,
            manifest_entry_name: String::from(manifest_name),
            manifest_entry_family: manifest_family,
        });
    }
    manifest_result
}

pub(super) fn manifest_filters_read(manifest_content: &str) -> Vec<String> {
    let mut manifest_filters: Vec<String> = Vec::new();
    for manifest_line in manifest_content.lines() {
        let mut manifest_parts = manifest_line.split_whitespace();
        let (Some(manifest_flags), Some(manifest_name), Some(manifest_direction)) = (
            manifest_parts.next(),
            manifest_parts.next(),
            manifest_parts.next(),
        ) else {
            continue;
        };
        if manifest_flags.is_empty()
            || manifest_flags.len() > 3
            || !manifest_filter_check(manifest_flags)
            || !manifest_direction.contains("->")
        {
            continue;
        }
        manifest_name_append(&mut manifest_filters, manifest_name);
    }
    manifest_filters
}

fn manifest_name_append(manifest_names: &mut Vec<String>, manifest_name: &str) {
    if !manifest_names
        .iter()
        .any(|manifest_entry| manifest_entry == manifest_name)
    {
        manifest_names.push(String::from(manifest_name));
    }
}

fn manifest_flags_check(manifest_flags: &str) -> bool {
    manifest_flags
        .chars()
        .all(|manifest_character| manifest_character == '.' || manifest_character.is_alphabetic())
}

fn manifest_filter_check(manifest_flags: &str) -> bool {
    manifest_flags
        .chars()
        .all(|manifest_character| matches!(manifest_character, '.' | 'T' | 'S' | 'C'))
}
