use std::path::Path;

use cadroue_infrastructure::wayfinder::contract::wayfinder_path::{
    WAYFINDER_PATH_CEILING, WayfinderDestinationRefusal, WayfinderLocation,
};

use super::prefix;

const WAYFINDER_LEAF_CHARACTERS: &str = concat!(
    "\0\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f",
    "\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f",
    "\"<>|:*?\\/",
);

pub(super) fn wayfinder_child_read(wayfinder_folder: &str, wayfinder_name: &str) -> String {
    Path::new(wayfinder_folder)
        .join(wayfinder_name)
        .to_string_lossy()
        .into_owned()
}

pub(super) fn wayfinder_binary_format(wayfinder_name: &str) -> String {
    format!("{wayfinder_name}.exe")
}

pub(super) fn wayfinder_key_read(wayfinder_path: &str) -> String {
    let wayfinder_path = if wayfinder_path.starts_with("\\\\?\\") {
        wayfinder_path
    } else {
        wayfinder_path.trim()
    };
    let wayfinder_buffer;
    let wayfinder_subject = match prefix::wayfinder_verbatim_read(wayfinder_path) {
        Some((wayfinder_lead, wayfinder_rest)) if wayfinder_lead.is_empty() => wayfinder_rest,
        Some((wayfinder_lead, wayfinder_rest)) => {
            wayfinder_buffer = format!("{wayfinder_lead}{wayfinder_rest}");
            wayfinder_buffer.as_str()
        }
        None => wayfinder_path,
    };
    if wayfinder_path.starts_with("\\\\?\\")
        && (wayfinder_path.contains('/')
            || wayfinder_path
                .split('\\')
                .any(|wayfinder_piece| wayfinder_piece.ends_with(['.', ' '])))
    {
        let mut wayfinder_identity = String::new();
        for wayfinder_character in wayfinder_path.chars() {
            wayfinder_character_append(&mut wayfinder_identity, wayfinder_character);
        }
        return wayfinder_identity;
    }
    let wayfinder_prefix = prefix::wayfinder_prefix_read(wayfinder_subject);
    let mut wayfinder_identity = String::with_capacity(wayfinder_subject.len());
    let wayfinder_literal = wayfinder_prefix.wayfinder_prefix_literal;
    let wayfinder_root = wayfinder_prefix.wayfinder_prefix_root;
    let wayfinder_root = if wayfinder_root > 3 {
        wayfinder_root_read(wayfinder_subject, &wayfinder_prefix)
    } else {
        wayfinder_root
    };
    let (wayfinder_head, wayfinder_tail) = wayfinder_subject.split_at(wayfinder_root);
    for wayfinder_character in wayfinder_head.chars() {
        wayfinder_character_append(
            &mut wayfinder_identity,
            if wayfinder_character == '/' {
                '\\'
            } else {
                wayfinder_character
            },
        );
    }
    let wayfinder_root = wayfinder_identity.len();
    let wayfinder_separators = wayfinder_separators_select(wayfinder_literal);
    for wayfinder_piece in wayfinder_tail.split(wayfinder_separators) {
        match wayfinder_piece {
            "" | "." if !wayfinder_literal => continue,
            ".." if !wayfinder_literal && wayfinder_root > 0 => {
                wayfinder_parent_read(
                    &mut wayfinder_identity,
                    wayfinder_root,
                    wayfinder_separators,
                );
                continue;
            }
            _ => {}
        }
        if wayfinder_identity.len() > wayfinder_root && !wayfinder_identity.ends_with('\\') {
            wayfinder_identity.push('\\');
        }
        let wayfinder_segment = if wayfinder_literal || matches!(wayfinder_piece, "." | "..") {
            wayfinder_piece
        } else {
            wayfinder_piece.trim_end_matches(['.', ' '])
        };
        for wayfinder_character in wayfinder_segment.chars() {
            wayfinder_character_append(&mut wayfinder_identity, wayfinder_character);
        }
    }
    if wayfinder_identity.len() > wayfinder_root {
        wayfinder_identity.truncate(wayfinder_identity.trim_end_matches('\\').len());
    }
    wayfinder_identity
}

pub(super) fn wayfinder_destination_split(wayfinder_path: &str) -> Option<(&str, &str)> {
    let wayfinder_prefix = prefix::wayfinder_prefix_read(wayfinder_path);
    if wayfinder_prefix.wayfinder_prefix_malformation {
        return None;
    }
    let wayfinder_separators =
        wayfinder_separators_select(wayfinder_prefix.wayfinder_prefix_literal);
    let wayfinder_tail = wayfinder_path.get(wayfinder_prefix.wayfinder_prefix_root..)?;
    let wayfinder_split_index = match wayfinder_tail.rfind(wayfinder_separators) {
        Some(wayfinder_index) => wayfinder_prefix.wayfinder_prefix_root + wayfinder_index + 1,
        None => wayfinder_prefix.wayfinder_prefix_root,
    };
    let (wayfinder_folder, wayfinder_leaf) = wayfinder_path.split_at(wayfinder_split_index);
    if !wayfinder_folder.ends_with(wayfinder_separators) {
        return None;
    }
    Some((wayfinder_folder, wayfinder_leaf))
}

pub(super) fn wayfinder_destination_read(
    wayfinder_folder: &str,
    wayfinder_leaf: &str,
) -> Result<(String, String), WayfinderDestinationRefusal> {
    let wayfinder_prefix = prefix::wayfinder_prefix_read(wayfinder_folder);
    if wayfinder_prefix.wayfinder_prefix_malformation {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationFolder);
    }
    let wayfinder_literal = wayfinder_prefix.wayfinder_prefix_literal;
    let wayfinder_separators = wayfinder_separators_select(wayfinder_literal);
    let wayfinder_separator_flag = wayfinder_folder.ends_with(wayfinder_separators);
    if !wayfinder_separator_flag && !wayfinder_rooted_check(wayfinder_folder, &wayfinder_prefix) {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationFolder);
    }
    let wayfinder_normalized_leaf = if wayfinder_literal {
        wayfinder_leaf
    } else {
        wayfinder_leaf.trim_end_matches(['.', ' '])
    };
    if wayfinder_leaf.is_empty()
        || wayfinder_normalized_leaf.is_empty()
        || matches!(wayfinder_leaf, "." | "..")
        || wayfinder_leaf.chars().any(|wayfinder_character| {
            !(wayfinder_literal && wayfinder_character == '/')
                && WAYFINDER_LEAF_CHARACTERS.contains(wayfinder_character)
        })
        || (!wayfinder_literal && wayfinder_device_check(wayfinder_normalized_leaf))
    {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationLeaf);
    }
    let wayfinder_separator_count = usize::from(!wayfinder_separator_flag);
    if wayfinder_folder
        .chars()
        .count()
        .saturating_add(wayfinder_separator_count)
        .saturating_add(wayfinder_leaf.chars().count())
        > WAYFINDER_PATH_CEILING
    {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationCeiling);
    }

    let wayfinder_path = if wayfinder_separator_flag {
        format!("{wayfinder_folder}{wayfinder_leaf}")
    } else {
        format!("{wayfinder_folder}\\{wayfinder_leaf}")
    };
    let wayfinder_identity = wayfinder_key_read(&wayfinder_path);
    Ok((wayfinder_path, wayfinder_identity))
}

pub(super) fn wayfinder_folder_resolve(
    wayfinder_source: &str,
    wayfinder_location: WayfinderLocation,
    wayfinder_folder: &str,
) -> Result<String, WayfinderDestinationRefusal> {
    use WayfinderLocation::*;
    let wayfinder_folder = wayfinder_folder.trim();
    let wayfinder_custom_flag =
        matches!(wayfinder_location, WayfinderLocationCustom) && !wayfinder_folder.is_empty();
    let wayfinder_base = if wayfinder_custom_flag {
        wayfinder_folder
    } else {
        wayfinder_source.trim()
    };
    let wayfinder_prefix = prefix::wayfinder_prefix_read(wayfinder_base);
    let wayfinder_separators =
        wayfinder_separators_select(wayfinder_prefix.wayfinder_prefix_literal);
    if wayfinder_prefix.wayfinder_prefix_malformation
        || ((wayfinder_custom_flag || !wayfinder_base.ends_with(wayfinder_separators))
            && !wayfinder_rooted_check(wayfinder_base, &wayfinder_prefix))
    {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationFolder);
    }
    let wayfinder_root = wayfinder_root_read(wayfinder_base, &wayfinder_prefix);
    let mut wayfinder_result = String::from(wayfinder_base);
    if !wayfinder_result.ends_with(wayfinder_separators) {
        wayfinder_result.push('\\');
    }
    if wayfinder_custom_flag {
        if wayfinder_base
            .get(wayfinder_root..)
            .unwrap_or_default()
            .split_terminator(wayfinder_separators)
            .any(|wayfinder_piece| {
                wayfinder_piece.is_empty()
                    || matches!(wayfinder_piece, "." | "..")
                    || (!wayfinder_prefix.wayfinder_prefix_literal
                        && wayfinder_piece.ends_with(['.', ' ']))
                    || wayfinder_piece.chars().any(|wayfinder_character| {
                        WAYFINDER_LEAF_CHARACTERS.contains(wayfinder_character)
                    })
            })
        {
            return Err(WayfinderDestinationRefusal::WayfinderDestinationFolder);
        }
    } else if matches!(
        wayfinder_location,
        WayfinderLocationSibling | WayfinderLocationSubfolder
    ) {
        let mut wayfinder_sibling_flag = matches!(wayfinder_location, WayfinderLocationSibling);
        for wayfinder_piece in wayfinder_folder.split(['\\', '/']).map(str::trim) {
            if wayfinder_piece.is_empty() || wayfinder_piece == "." {
                continue;
            }
            if wayfinder_sibling_flag {
                wayfinder_parent_read(&mut wayfinder_result, wayfinder_root, wayfinder_separators);
                wayfinder_sibling_flag = false;
            }
            if wayfinder_piece == ".." {
                wayfinder_parent_read(&mut wayfinder_result, wayfinder_root, wayfinder_separators);
            } else {
                wayfinder_result.extend(wayfinder_piece.chars().map(|wayfinder_character| {
                    if WAYFINDER_LEAF_CHARACTERS.contains(wayfinder_character) {
                        '_'
                    } else {
                        wayfinder_character
                    }
                }));
                wayfinder_result.push('\\');
            }
        }
    }
    if wayfinder_result.chars().count() > WAYFINDER_PATH_CEILING {
        return Err(WayfinderDestinationRefusal::WayfinderDestinationCeiling);
    }
    Ok(wayfinder_result)
}

fn wayfinder_parent_read(
    wayfinder_folder: &mut String,
    wayfinder_root: usize,
    wayfinder_separators: &[char],
) {
    let wayfinder_body = wayfinder_folder
        .get(wayfinder_root..)
        .unwrap_or_default()
        .trim_end_matches(wayfinder_separators);
    if !wayfinder_body.is_empty() {
        let wayfinder_end = wayfinder_body
            .rfind(wayfinder_separators)
            .map_or(0, |wayfinder_index| wayfinder_index + 1);
        wayfinder_folder.truncate(wayfinder_root + wayfinder_end);
    }
}

fn wayfinder_rooted_check(
    wayfinder_folder: &str,
    wayfinder_prefix: &prefix::WayfinderPrefix,
) -> bool {
    if wayfinder_prefix.wayfinder_prefix_malformation {
        return false;
    }
    let wayfinder_bytes = wayfinder_folder.as_bytes();
    if wayfinder_prefix.wayfinder_prefix_literal {
        if wayfinder_prefix.wayfinder_prefix_root > 8 {
            return wayfinder_folder.len() == wayfinder_prefix.wayfinder_prefix_root
                || wayfinder_bytes.get(wayfinder_prefix.wayfinder_prefix_root) == Some(&b'\\');
        }
        return wayfinder_prefix.wayfinder_prefix_root == 6
            && wayfinder_bytes.get(6) == Some(&b'\\');
    }
    if wayfinder_prefix.wayfinder_prefix_root == 3 && wayfinder_bytes.get(1) == Some(&b':') {
        return true;
    }
    let wayfinder_lead_flag = wayfinder_bytes
        .first()
        .is_some_and(|wayfinder_byte| matches!(wayfinder_byte, b'\\' | b'/'))
        && wayfinder_bytes
            .get(1)
            .is_some_and(|wayfinder_byte| matches!(wayfinder_byte, b'\\' | b'/'));
    let wayfinder_device = wayfinder_bytes.get(2) == Some(&b'.')
        && wayfinder_bytes
            .get(3)
            .is_some_and(|wayfinder_byte| matches!(wayfinder_byte, b'\\' | b'/'));
    wayfinder_lead_flag && !wayfinder_device && wayfinder_prefix.wayfinder_prefix_root > 2
}

fn wayfinder_root_read(
    wayfinder_folder: &str,
    wayfinder_prefix: &prefix::WayfinderPrefix,
) -> usize {
    let wayfinder_root = wayfinder_prefix.wayfinder_prefix_root;
    let wayfinder_has_separator =
        wayfinder_folder
            .as_bytes()
            .get(wayfinder_root)
            .is_some_and(|wayfinder_byte| {
                if wayfinder_prefix.wayfinder_prefix_literal {
                    *wayfinder_byte == b'\\'
                } else {
                    matches!(wayfinder_byte, b'\\' | b'/')
                }
            });
    if wayfinder_has_separator
        && !wayfinder_folder
            .get(..wayfinder_root)
            .is_some_and(|wayfinder_head| wayfinder_head.ends_with(['\\', '/']))
    {
        wayfinder_root + 1
    } else {
        wayfinder_root
    }
}

fn wayfinder_character_append(wayfinder_identity: &mut String, wayfinder_character: char) {
    let wayfinder_casing = wayfinder_character.to_uppercase();
    if wayfinder_casing.len() == 1 {
        wayfinder_identity.extend(wayfinder_casing);
    } else {
        wayfinder_identity.push(wayfinder_character);
    }
}

fn wayfinder_separators_select(wayfinder_literal: bool) -> &'static [char] {
    if wayfinder_literal {
        &['\\']
    } else {
        &['\\', '/']
    }
}

fn wayfinder_device_check(wayfinder_leaf: &str) -> bool {
    let wayfinder_stem = wayfinder_leaf
        .split('.')
        .next()
        .unwrap_or(wayfinder_leaf)
        .trim_end_matches(['.', ' ']);
    match wayfinder_stem.as_bytes() {
        [_, _, _] => ["CON", "PRN", "AUX", "NUL"]
            .iter()
            .any(|wayfinder_name| wayfinder_stem.eq_ignore_ascii_case(wayfinder_name)),
        [_, _, _, b'1'..=b'9'] => wayfinder_stem.get(..3).is_some_and(|wayfinder_head| {
            wayfinder_head.eq_ignore_ascii_case("COM") || wayfinder_head.eq_ignore_ascii_case("LPT")
        }),
        _ => false,
    }
}
