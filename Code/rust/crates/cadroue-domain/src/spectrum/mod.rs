pub mod contract;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::spectrum::contract::{
    SpectrumCollection, SpectrumContract, SpectrumDiskState, SpectrumEntry, SpectrumFileData,
    SpectrumRefusal,
};

const SPECTRUM_DEFAULT_KEY: &str = "Cadroue";

const SPECTRUM_DEFAULT_COLORS: [&str; 10] = [
    "#4A90D9", "#27AE60", "#E67E22", "#8E44AD", "#E74C3C", "#16A085", "#F1C40F", "#D6499A",
    "#34495E", "#7F8C8D",
];

const SPECTRUM_STOCK_LIST: [(&str, [&str; 10]); 7] = [
    ("Cadroue", SPECTRUM_DEFAULT_COLORS),
    (
        "Muted",
        [
            "#5B7C99", "#6A9C78", "#C08552", "#8E7CA6", "#C0736B", "#5F9EA0", "#B5A25D", "#A9788F",
            "#4F5D6B", "#8C8579",
        ],
    ),
    (
        "Vivid",
        [
            "#2979FF", "#00C853", "#FF9100", "#AA00FF", "#FF1744", "#00BFA5", "#FFD600", "#F50057",
            "#00B0FF", "#64DD17",
        ],
    ),
    (
        "Contrast",
        [
            "#332288", "#88CCEE", "#44AA99", "#117733", "#999933", "#DDCC77", "#CC6677", "#882255",
            "#AA4499", "#DDDDDD",
        ],
    ),
    (
        "Petroff",
        [
            "#707480", "#FFA90D", "#832DB5", "#E76300", "#92DADD", "#A96B59", "#3F90DA", "#B8AB6F",
            "#BC1E00", "#94A4A2",
        ],
    ),
    (
        "Observable",
        [
            "#9498A0", "#EFB118", "#A463F2", "#3CA951", "#FF8AB7", "#6CC5B0", "#FF725C", "#4269D0",
            "#9C6B4E", "#97BBF5",
        ],
    ),
    (
        "Tableau",
        [
            "#9C755F", "#76B7B2", "#E15759", "#EDC948", "#B07AA1", "#F28E2B", "#4E79A7", "#FF9DA7",
            "#59A14F", "#BAB0AC",
        ],
    ),
];

pub struct SpectrumEntrance;

impl SpectrumContract for SpectrumEntrance {
    fn spectrum_default_read() -> &'static str {
        SPECTRUM_DEFAULT_KEY
    }

    fn spectrum_stock_check(spectrum_key: &str) -> bool {
        SPECTRUM_STOCK_LIST
            .iter()
            .any(|(spectrum_name, _)| *spectrum_name == spectrum_key)
    }

    fn spectrum_hex_normalize(spectrum_value: &str) -> Option<String> {
        let spectrum_clean_value = spectrum_value.trim();
        let spectrum_body = spectrum_clean_value.strip_prefix('#')?;
        let spectrum_length = spectrum_body.len();
        if (spectrum_length != 6 && spectrum_length != 8)
            || !spectrum_body.as_bytes().iter().all(u8::is_ascii_hexdigit)
        {
            return None;
        }
        let spectrum_tail = spectrum_body.get(spectrum_length - 6..)?;
        Some(format!("#{}", spectrum_tail.to_ascii_uppercase()))
    }

    fn spectrum_record_check(
        spectrum_file: &SpectrumFileData,
    ) -> Result<(String, Vec<String>), SpectrumRefusal> {
        let spectrum_name = spectrum_file.spectrum_file_name.trim();
        if spectrum_name.is_empty() {
            return Err(SpectrumRefusal::SpectrumRefusalValidity);
        }
        let spectrum_colors: Vec<String> = spectrum_file
            .spectrum_file_colors
            .iter()
            .filter_map(|spectrum_color| Self::spectrum_hex_normalize(spectrum_color))
            .collect();
        if spectrum_colors.is_empty() {
            return Err(SpectrumRefusal::SpectrumRefusalValidity);
        }
        Ok((spectrum_name.to_string(), spectrum_colors))
    }

    fn spectrum_name_build(spectrum_name: &str) -> Result<String, SpectrumRefusal> {
        let spectrum_clean_name: String = spectrum_name
            .chars()
            .map(|spectrum_char| {
                if matches!(
                    spectrum_char,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f'
                ) {
                    '_'
                } else {
                    spectrum_char
                }
            })
            .collect();
        let spectrum_file_name = format!("{spectrum_clean_name}.json");
        if spectrum_file_name.starts_with('.') {
            return Err(SpectrumRefusal::SpectrumRefusalReservation);
        }
        Ok(spectrum_file_name)
    }

    fn spectrum_collection_build(spectrum_state: SpectrumDiskState) -> SpectrumCollection {
        let spectrum_hidden_table: BTreeSet<&str> = spectrum_state
            .spectrum_hidden_list
            .iter()
            .map(String::as_str)
            .filter(|spectrum_name| *spectrum_name != SPECTRUM_DEFAULT_KEY)
            .collect();

        let mut spectrum_entries = Vec::new();
        for (spectrum_name, spectrum_colors) in SPECTRUM_STOCK_LIST {
            if spectrum_hidden_table.contains(spectrum_name) {
                continue;
            }
            spectrum_entries.push(SpectrumEntry {
                spectrum_entry_key: String::from(spectrum_name),
                spectrum_stock_flag: true,
                spectrum_removable_flag: spectrum_name != SPECTRUM_DEFAULT_KEY,
                spectrum_entry_colors: spectrum_colors
                    .iter()
                    .map(|spectrum_color| String::from(*spectrum_color))
                    .collect(),
                spectrum_entry_path: None,
            });
        }

        for spectrum_file in &spectrum_state.spectrum_file_data {
            let Ok((spectrum_base, spectrum_colors)) = Self::spectrum_record_check(spectrum_file)
            else {
                continue;
            };
            let spectrum_key = spectrum_key_resolve(&spectrum_base, &spectrum_entries);
            spectrum_entries.push(SpectrumEntry {
                spectrum_entry_key: spectrum_key,
                spectrum_stock_flag: false,
                spectrum_removable_flag: true,
                spectrum_entry_colors: spectrum_colors,
                spectrum_entry_path: Some(spectrum_file.spectrum_file_path.clone()),
            });
        }

        SpectrumCollection {
            spectrum_collection_folder: spectrum_state.spectrum_state_folder,
            spectrum_collection_entries: spectrum_entries,
        }
    }

    fn spectrum_colors_resolve(
        spectrum_collection: &SpectrumCollection,
        spectrum_key: &str,
    ) -> Vec<String> {
        if let Some(spectrum_entry) = spectrum_collection
            .spectrum_collection_entries
            .iter()
            .find(|spectrum_entry| spectrum_entry.spectrum_entry_key == spectrum_key)
        {
            return spectrum_entry.spectrum_entry_colors.clone();
        }
        SPECTRUM_DEFAULT_COLORS
            .iter()
            .map(|spectrum_color| String::from(*spectrum_color))
            .collect()
    }

    fn spectrum_hidden_add(
        spectrum_hidden_list: &[String],
        spectrum_key: &str,
    ) -> Result<Vec<String>, SpectrumRefusal> {
        if spectrum_key == SPECTRUM_DEFAULT_KEY {
            return Err(SpectrumRefusal::SpectrumRefusalReservation);
        }
        let mut spectrum_updated_list: Vec<String> = spectrum_hidden_list
            .iter()
            .filter(|spectrum_name| spectrum_name.as_str() != SPECTRUM_DEFAULT_KEY)
            .cloned()
            .collect();
        if !spectrum_updated_list
            .iter()
            .any(|spectrum_name| spectrum_name == spectrum_key)
        {
            spectrum_updated_list.push(String::from(spectrum_key));
        }
        Ok(spectrum_updated_list)
    }
}

fn spectrum_key_resolve(spectrum_base: &str, spectrum_entries: &[SpectrumEntry]) -> String {
    let mut spectrum_candidate = String::from(spectrum_base);
    let mut spectrum_suffix = 2usize;
    while SPECTRUM_STOCK_LIST
        .iter()
        .any(|(spectrum_name, _)| *spectrum_name == spectrum_candidate)
        || spectrum_entries
            .iter()
            .any(|spectrum_entry| spectrum_entry.spectrum_entry_key == spectrum_candidate)
    {
        spectrum_candidate = format!("{spectrum_base} {spectrum_suffix}");
        spectrum_suffix += 1;
    }
    spectrum_candidate
}
