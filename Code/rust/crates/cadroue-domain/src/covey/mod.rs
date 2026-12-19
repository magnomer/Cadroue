pub mod contract;

use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};
use core::cmp::Ordering;

use crate::covey::contract::{CoveyContract, CoveyGroup, CoveyItem, CoveyMatchMode, CoveyNaming};

pub struct CoveyEntrance;

impl CoveyContract for CoveyEntrance {
    fn covey_groups_resolve(
        covey_items: &[CoveyItem],
        covey_criterion: CoveyMatchMode,
        covey_naming: CoveyNaming,
    ) -> Vec<CoveyGroup> {
        let mut series_buckets: Vec<SeriesBucket<'_>> = Vec::new();
        let mut series_base_index: BTreeMap<String, usize> = BTreeMap::new();
        for covey_item in covey_items {
            let series_entry = series_entry_parse(covey_item);
            if series_entry.series_entry_number.is_none() {
                series_buckets.push(SeriesBucket {
                    series_bucket_base: None,
                    series_bucket_entries: vec![series_entry],
                });
                continue;
            }
            let series_base_key: String = series_entry
                .series_entry_base
                .chars()
                .map(series_character_convert)
                .collect();
            if let Some(&series_bucket_index) = series_base_index.get(&series_base_key)
                && let Some(series_bucket) = series_buckets.get_mut(series_bucket_index)
            {
                series_bucket.series_bucket_entries.push(series_entry);
            } else {
                let series_bucket_index = series_buckets.len();
                series_base_index.insert(series_base_key, series_bucket_index);
                series_buckets.push(SeriesBucket {
                    series_bucket_base: Some(series_entry.series_entry_base),
                    series_bucket_entries: vec![series_entry],
                });
            }
        }

        let mut covey_groups: Vec<CoveyGroup> = Vec::new();
        for series_bucket in series_buckets {
            let Some(series_base) = series_bucket.series_bucket_base else {
                if let Some(series_entry) = series_bucket.series_bucket_entries.into_iter().next() {
                    covey_groups.push(CoveyGroup {
                        covey_group_name: String::from(series_entry.series_entry_stem),
                        covey_group_path: vec![String::from(series_entry.series_entry_path)],
                    });
                }
                continue;
            };

            let mut series_entries = series_bucket.series_bucket_entries;
            series_entries.sort_by_key(|series_entry| series_entry.series_entry_number);
            let series_runs = match covey_criterion {
                CoveyMatchMode::CoveyStrictMode => series_runs_divide(series_entries),
                CoveyMatchMode::CoveyLooseMode => vec![series_entries],
            };
            let series_multiple_runs = series_runs.len() > 1;
            for series_run_entries in series_runs {
                let series_name = if series_multiple_runs {
                    String::from(
                        series_run_entries
                            .first()
                            .map_or(series_base, |series_first_entry| {
                                series_first_entry.series_entry_stem
                            }),
                    )
                } else {
                    series_name_resolve(series_base, &series_run_entries, covey_naming)
                };
                covey_groups.push(CoveyGroup {
                    covey_group_name: series_name,
                    covey_group_path: series_run_entries
                        .into_iter()
                        .map(|series_entry| String::from(series_entry.series_entry_path))
                        .collect(),
                });
            }
        }

        covey_groups
    }

    fn covey_paths_sort(covey_items: &[CoveyItem]) -> Vec<String> {
        let mut series_entries: Vec<SeriesEntry<'_>> =
            covey_items.iter().map(series_entry_parse).collect();
        series_entries.sort_by(series_entry_compare);
        series_entries
            .into_iter()
            .map(|series_entry| String::from(series_entry.series_entry_path))
            .collect()
    }
}

struct SeriesEntry<'series> {
    series_entry_base: &'series str,
    series_entry_number: Option<i32>,
    series_entry_stem: &'series str,
    series_entry_path: &'series str,
}

struct SeriesBucket<'series> {
    series_bucket_base: Option<&'series str>,
    series_bucket_entries: Vec<SeriesEntry<'series>>,
}

fn series_entry_compare(
    series_left_entry: &SeriesEntry<'_>,
    series_right_entry: &SeriesEntry<'_>,
) -> Ordering {
    series_word_compare(
        series_left_entry.series_entry_base,
        series_right_entry.series_entry_base,
    )
    .then_with(|| {
        series_left_entry
            .series_entry_number
            .cmp(&series_right_entry.series_entry_number)
    })
    .then_with(|| {
        series_word_compare(
            series_left_entry.series_entry_stem,
            series_right_entry.series_entry_stem,
        )
    })
    .then_with(|| {
        series_word_compare(
            series_left_entry.series_entry_path,
            series_right_entry.series_entry_path,
        )
    })
}

fn series_entry_parse(covey_item: &CoveyItem) -> SeriesEntry<'_> {
    let (series_entry_base, series_entry_number) =
        match series_number_read(&covey_item.covey_item_stem) {
            Some((series_base, series_number)) => (series_base, Some(series_number)),
            None => (covey_item.covey_item_stem.as_str(), None),
        };
    SeriesEntry {
        series_entry_base,
        series_entry_number,
        series_entry_stem: covey_item.covey_item_stem.as_str(),
        series_entry_path: covey_item.covey_item_path.as_str(),
    }
}

fn series_number_read(series_stem: &str) -> Option<(&str, i32)> {
    let series_stem_part = series_stem.trim_end();
    if series_stem_part.is_empty() || series_stem_part.contains('\n') {
        return None;
    }
    let series_body = series_stem_part.strip_suffix(')')?;
    let (series_before_digits, series_number) = series_number_split(series_body)?;
    let series_head = series_before_digits.strip_suffix('(')?;
    Some((series_head.trim(), series_number))
}

fn series_number_split(series_word: &str) -> Option<(&str, i32)> {
    let series_digit_count = series_word
        .bytes()
        .rev()
        .take_while(u8::is_ascii_digit)
        .count();
    if series_digit_count == 0 {
        return None;
    }
    let (series_head, series_digits) = series_word.split_at(series_word.len() - series_digit_count);
    series_digits
        .parse::<i32>()
        .ok()
        .map(|series_number| (series_head, series_number))
}

fn series_name_resolve(
    series_base: &str,
    series_entries: &[SeriesEntry<'_>],
    covey_naming: CoveyNaming,
) -> String {
    if series_entries.len() > 1
        && covey_naming == CoveyNaming::CoveyNamingBase
        && !series_base.is_empty()
    {
        return String::from(series_base);
    }
    String::from(
        series_entries
            .first()
            .map_or(series_base, |series_first_entry| {
                series_first_entry.series_entry_stem
            }),
    )
}

fn series_runs_divide<'series>(
    series_entries: Vec<SeriesEntry<'series>>,
) -> Vec<Vec<SeriesEntry<'series>>> {
    let mut series_runs: Vec<Vec<SeriesEntry<'series>>> = Vec::new();
    let mut series_previous_number: Option<i32> = None;
    for series_entry in series_entries {
        let Some(series_number) = series_entry.series_entry_number else {
            series_runs.push(vec![series_entry]);
            series_previous_number = None;
            continue;
        };
        let series_continuation = series_previous_number.is_some_and(|series_prior_number| {
            series_prior_number.checked_add(1) == Some(series_number)
        });
        if !series_continuation {
            series_runs.push(Vec::new());
        }
        if let Some(series_run_entries) = series_runs.last_mut() {
            series_run_entries.push(series_entry);
        }
        series_previous_number = Some(series_number);
    }
    series_runs
}

fn series_word_compare(series_left_word: &str, series_right_word: &str) -> Ordering {
    series_left_word
        .chars()
        .map(series_character_convert)
        .cmp(series_right_word.chars().map(series_character_convert))
}

fn series_character_convert(series_character: char) -> char {
    let mut series_casing = series_character.to_uppercase();
    match (series_casing.next(), series_casing.next()) {
        (Some(series_value), None) => series_value,
        _ => series_character,
    }
}
