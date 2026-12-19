use std::path::{Component, Path, Prefix};

pub(super) fn diorama_key_build(diorama_name: &str) -> String {
    let diorama_stem = diorama_stem_build(diorama_name);
    let diorama_hash = diorama_hash_resolve(diorama_name);
    format!("{diorama_stem}-{diorama_hash:016x}.json")
}

pub(super) fn diorama_components_read(diorama_resolved_path: &Path) -> Vec<String> {
    let mut diorama_component_list = Vec::new();
    for diorama_component in diorama_resolved_path.components() {
        match diorama_component {
            Component::Prefix(diorama_prefix) => {
                let diorama_label = match diorama_prefix.kind() {
                    Prefix::VerbatimDisk(diorama_disk) | Prefix::Disk(diorama_disk) => {
                        format!("disk:{}", (diorama_disk as char).to_ascii_lowercase())
                    }
                    Prefix::VerbatimUNC(diorama_server, diorama_share)
                    | Prefix::UNC(diorama_server, diorama_share) => format!(
                        "unc:{}:{}",
                        diorama_server.to_string_lossy().to_ascii_lowercase(),
                        diorama_share.to_string_lossy().to_ascii_lowercase()
                    ),
                    _ => diorama_prefix
                        .as_os_str()
                        .to_string_lossy()
                        .to_ascii_lowercase(),
                };
                diorama_component_list.push(diorama_label);
            }
            Component::RootDir => diorama_component_list.push(String::from("/")),
            Component::CurDir => {}
            Component::ParentDir => {
                if diorama_component_list.len() > 2 {
                    diorama_component_list.pop();
                }
            }
            Component::Normal(diorama_segment) => {
                diorama_component_list.push(diorama_segment.to_string_lossy().to_ascii_lowercase());
            }
        }
    }
    diorama_component_list
}

fn diorama_stem_build(diorama_name: &str) -> String {
    let diorama_sanitized_name: String = diorama_name
        .trim()
        .chars()
        .map(|diorama_char| {
            if diorama_char.is_control()
                || matches!(
                    diorama_char,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                )
            {
                '_'
            } else {
                diorama_char
            }
        })
        .collect();
    let diorama_trimmed_name = diorama_sanitized_name
        .trim_matches(|diorama_char| diorama_char == ' ' || diorama_char == '.');
    if diorama_trimmed_name.is_empty() {
        String::from("scene")
    } else {
        diorama_trimmed_name.to_owned()
    }
}

fn diorama_hash_resolve(diorama_name: &str) -> u64 {
    let mut diorama_state: u64 = 0xcbf2_9ce4_8422_2325;
    for &diorama_byte in diorama_name.trim().as_bytes() {
        diorama_state ^= u64::from(diorama_byte);
        diorama_state = diorama_state.wrapping_mul(0x0100_0000_01b3);
    }
    diorama_state
}
