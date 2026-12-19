pub mod contract;

use alloc::collections::BTreeSet;
use alloc::{string::String, vec::Vec};

use crate::accord::contract::{AccordCommand, AccordContract, AccordEntry, AccordScope};

const ACCORD_CATALOG: [(AccordCommand, &str, AccordScope, &str); 17] = [
    (
        AccordCommand::AccordGuideAction,
        "Show",
        AccordScope::AccordGlobalScope,
        "Ctrl+/",
    ),
    (
        AccordCommand::AccordToggleAction,
        "PlayPause",
        AccordScope::AccordGlobalScope,
        "Space",
    ),
    (
        AccordCommand::AccordClearanceAction,
        "UnloadAll",
        AccordScope::AccordGlobalScope,
        "Shift+Delete",
    ),
    (
        AccordCommand::AccordReversalAction,
        "Undo",
        AccordScope::AccordTabScope,
        "Ctrl+Z",
    ),
    (
        AccordCommand::AccordRestorationAction,
        "Redo",
        AccordScope::AccordTabScope,
        "Ctrl+Y",
    ),
    (
        AccordCommand::AccordReleaseAction,
        "Unload",
        AccordScope::AccordTabScope,
        "F4",
    ),
    (
        AccordCommand::AccordEnlargementAction,
        "ZoomIn",
        AccordScope::AccordPlaybackScope,
        "C",
    ),
    (
        AccordCommand::AccordReductionAction,
        "ZoomOut",
        AccordScope::AccordPlaybackScope,
        "V",
    ),
    (
        AccordCommand::AccordPreviousAction,
        "KeyframePrevious",
        AccordScope::AccordPlaybackScope,
        "E",
    ),
    (
        AccordCommand::AccordNearestAction,
        "KeyframeNearest",
        AccordScope::AccordPlaybackScope,
        "W",
    ),
    (
        AccordCommand::AccordNextAction,
        "KeyframeNext",
        AccordScope::AccordPlaybackScope,
        "R",
    ),
    (
        AccordCommand::AccordAdditionAction,
        "SectionAdd",
        AccordScope::AccordDivisionScope,
        "Q",
    ),
    (
        AccordCommand::AccordOriginAction,
        "SectionStart",
        AccordScope::AccordDivisionScope,
        "D",
    ),
    (
        AccordCommand::AccordDivisionAction,
        "SectionSplit",
        AccordScope::AccordDivisionScope,
        "S",
    ),
    (
        AccordCommand::AccordEndAction,
        "SectionEnd",
        AccordScope::AccordDivisionScope,
        "F",
    ),
    (
        AccordCommand::AccordDeletionAction,
        "SectionDelete",
        AccordScope::AccordDivisionScope,
        "Delete",
    ),
    (
        AccordCommand::AccordTitleAction,
        "SectionRename",
        AccordScope::AccordDivisionScope,
        "A",
    ),
];

pub struct AccordEntrance;

impl AccordContract for AccordEntrance {
    fn accord_default_read() -> Vec<AccordEntry> {
        ACCORD_CATALOG
            .iter()
            .map(
                |&(accord_command, _, accord_scope, accord_gesture)| AccordEntry {
                    accord_command,
                    accord_scope,
                    accord_gesture: String::from(accord_gesture),
                },
            )
            .collect()
    }

    fn accord_normalize(accord_entries: &[AccordEntry]) -> Vec<AccordEntry> {
        let mut accord_result = Vec::with_capacity(ACCORD_CATALOG.len());
        let mut accord_table: BTreeSet<String> = BTreeSet::new();
        for &(accord_command, _, accord_scope, accord_default) in &ACCORD_CATALOG {
            let accord_source = accord_entries
                .iter()
                .find(|accord_entry| accord_entry.accord_command == accord_command)
                .map(|accord_entry| accord_entry.accord_gesture.as_str())
                .unwrap_or(accord_default);
            let mut accord_gesture = accord_gesture_normalize(accord_source);
            if !accord_gesture.is_empty()
                && !accord_table.insert(accord_gesture.to_ascii_lowercase())
            {
                accord_gesture.clear();
            }
            accord_result.push(AccordEntry {
                accord_command,
                accord_scope,
                accord_gesture,
            });
        }
        accord_result
    }

    fn accord_binding_set(
        accord_entries: &[AccordEntry],
        accord_command: AccordCommand,
        accord_gesture: &str,
    ) -> Vec<AccordEntry> {
        let mut accord_list = Self::accord_normalize(accord_entries);
        let accord_value = accord_gesture_normalize(accord_gesture);
        for accord_entry in &mut accord_list {
            if accord_entry.accord_command == accord_command {
                accord_entry.accord_gesture = accord_value.clone();
            } else if !accord_value.is_empty()
                && accord_entry
                    .accord_gesture
                    .eq_ignore_ascii_case(&accord_value)
            {
                accord_entry.accord_gesture.clear();
            }
        }
        accord_list
    }

    fn accord_token_read(accord_command: AccordCommand) -> &'static str {
        accord_item_find(accord_command)
            .map(|accord_item| accord_item.1)
            .unwrap_or("")
    }

    fn accord_token_parse(accord_token: &str) -> Option<AccordCommand> {
        ACCORD_CATALOG
            .iter()
            .find(|accord_item| accord_item.1 == accord_token)
            .map(|accord_item| accord_item.0)
    }

    fn accord_scope_read(accord_command: AccordCommand) -> AccordScope {
        accord_item_find(accord_command)
            .map(|accord_item| accord_item.2)
            .unwrap_or(AccordScope::AccordGlobalScope)
    }
}

fn accord_item_find(
    accord_command: AccordCommand,
) -> Option<&'static (AccordCommand, &'static str, AccordScope, &'static str)> {
    ACCORD_CATALOG
        .iter()
        .find(|accord_item| accord_item.0 == accord_command)
}

fn accord_gesture_normalize(accord_gesture: &str) -> String {
    let accord_input = accord_gesture.trim();
    if accord_input.is_empty() {
        return String::new();
    }
    if accord_input == "+" {
        return String::from("+");
    }
    let (accord_prefix, accord_plus_flag) =
        if let Some(accord_head) = accord_input.strip_suffix("++") {
            (accord_head, true)
        } else {
            (accord_input, false)
        };
    let mut accord_control_flag = false;
    let mut accord_alt_flag = false;
    let mut accord_shift_flag = false;
    let mut accord_win_flag = false;
    let mut accord_key: Option<&str> = accord_plus_flag.then_some("+");
    for accord_part in accord_prefix.split('+') {
        let accord_segment = accord_part.trim();
        if accord_segment.is_empty() {
            continue;
        }
        if accord_segment.eq_ignore_ascii_case("ctrl")
            || accord_segment.eq_ignore_ascii_case("control")
        {
            accord_control_flag = true;
        } else if accord_segment.eq_ignore_ascii_case("alt") {
            accord_alt_flag = true;
        } else if accord_segment.eq_ignore_ascii_case("shift") {
            accord_shift_flag = true;
        } else if accord_segment.eq_ignore_ascii_case("win")
            || accord_segment.eq_ignore_ascii_case("windows")
            || accord_segment.eq_ignore_ascii_case("meta")
            || accord_segment.eq_ignore_ascii_case("super")
        {
            accord_win_flag = true;
        } else {
            accord_key = Some(accord_segment);
        }
    }
    let Some(accord_key_token) = accord_key else {
        return String::new();
    };
    let accord_key_name = accord_key_normalize(accord_key_token);
    let mut accord_result = String::new();
    for (accord_flag, accord_label) in [
        (accord_control_flag, "Ctrl+"),
        (accord_alt_flag, "Alt+"),
        (accord_shift_flag, "Shift+"),
        (accord_win_flag, "Win+"),
    ] {
        if accord_flag {
            accord_result.push_str(accord_label);
        }
    }
    accord_result.push_str(&accord_key_name);
    accord_result
}

fn accord_key_normalize(accord_key: &str) -> String {
    if accord_key.len() == 1 && accord_key.is_ascii() {
        return accord_key.to_ascii_uppercase();
    }
    if let Some(accord_number) = accord_key
        .strip_prefix('f')
        .or_else(|| accord_key.strip_prefix('F'))
        && let Ok(accord_index) = accord_number.parse::<u8>()
        && (1..=24).contains(&accord_index)
    {
        return alloc::format!("F{accord_index}");
    }
    const ACCORD_NAMES: [&str; 15] = [
        "Space",
        "Delete",
        "Escape",
        "Enter",
        "Tab",
        "Backspace",
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "Insert",
        "Up",
        "Down",
        "Left",
        "Right",
    ];
    let accord_word = ACCORD_NAMES
        .iter()
        .copied()
        .find(|accord_name| accord_name.eq_ignore_ascii_case(accord_key));
    String::from(accord_word.unwrap_or(accord_key))
}
