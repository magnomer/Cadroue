use alloc::{string::ToString, vec, vec::Vec};
use cadroue_domain::depot::contract::DepotFact;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

pub(super) fn depot_scalar_format<Item: Serialize>(depot_item: &Item) -> Option<Value> {
    serde_json::to_value(depot_item).ok()
}

pub(super) fn depot_scalar_parse<Item: DeserializeOwned>(depot_value: Value) -> Option<Item> {
    serde_json::from_value(depot_value).ok()
}

pub(super) fn depot_float_format(depot_item: &f64) -> Option<Value> {
    Some(Value::from(depot_item.to_bits()))
}

pub(super) fn depot_float_parse(depot_value: Value) -> Option<f64> {
    depot_scalar_parse(depot_value).map(f64::from_bits)
}

pub(super) fn depot_duration_format(depot_item: &u128) -> Option<Value> {
    Some(Value::String(depot_item.to_string()))
}

pub(super) fn depot_duration_parse(depot_value: Value) -> Option<u128> {
    depot_value.as_str()?.parse().ok()
}

pub(super) fn depot_list_format<Item>(
    depot_list: &[Item],
    depot_writer: fn(&Item) -> Option<Value>,
) -> Option<Value> {
    depot_list
        .iter()
        .map(depot_writer)
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
}

pub(super) fn depot_list_parse<Item>(
    depot_value: Value,
    depot_reader: fn(Value) -> Option<Item>,
) -> Option<Vec<Item>> {
    depot_array_read(depot_value)?.map(depot_reader).collect()
}

pub(super) fn depot_option_format<Item>(
    depot_item: &Option<Item>,
    depot_writer: fn(&Item) -> Option<Value>,
) -> Option<Value> {
    depot_item.as_ref().map_or(Some(Value::Null), depot_writer)
}

pub(super) fn depot_option_parse<Item>(
    depot_value: Value,
    depot_reader: fn(Value) -> Option<Item>,
) -> Option<Option<Item>> {
    match depot_value {
        Value::Null => Some(None),
        depot_value => depot_reader(depot_value).map(Some),
    }
}

pub(super) fn depot_fact_format<Item>(
    depot_item: &DepotFact<Item>,
    depot_writer: fn(&Item) -> Option<Value>,
) -> Option<Value> {
    Some(Value::Array(match depot_item {
        DepotFact::DepotUnknownState => vec![0.into()],
        DepotFact::DepotAbsence => vec![1.into()],
        DepotFact::DepotValue(depot_value) => vec![2.into(), depot_writer(depot_value)?],
    }))
}

pub(super) fn depot_fact_parse<Item>(
    depot_value: Value,
    depot_reader: fn(Value) -> Option<Item>,
) -> Option<DepotFact<Item>> {
    let mut depot_list = depot_array_read(depot_value)?;
    match (depot_list.next()?.as_u64()?, depot_list.len()) {
        (0, 0) => Some(DepotFact::DepotUnknownState),
        (1, 0) => Some(DepotFact::DepotAbsence),
        (2, 1) => depot_reader(depot_list.next()?).map(DepotFact::DepotValue),
        _ => None,
    }
}

pub(super) fn depot_array_read(depot_value: Value) -> Option<alloc::vec::IntoIter<Value>> {
    let Value::Array(depot_list) = depot_value else {
        return None;
    };
    Some(depot_list.into_iter())
}

macro_rules! depot_field_format {
    ($value:expr, scalar) => {
        $crate::depot::representation::depot_scalar_format($value)
    };
    ($value:expr, float) => {
        $crate::depot::representation::depot_float_format($value)
    };
    ($value:expr, option_scalar) => {
        $crate::depot::representation::depot_option_format(
            $value,
            $crate::depot::representation::depot_scalar_format,
        )
    };
    ($value:expr, option_duration) => {
        $crate::depot::representation::depot_option_format(
            $value,
            $crate::depot::representation::depot_duration_format,
        )
    };
    ($value:expr, list_scalar) => {
        $crate::depot::representation::depot_list_format(
            $value,
            $crate::depot::representation::depot_scalar_format,
        )
    };
    ($value:expr, fact_scalar) => {
        $crate::depot::representation::depot_fact_format(
            $value,
            $crate::depot::representation::depot_scalar_format,
        )
    };
    ($value:expr, fact_float) => {
        $crate::depot::representation::depot_fact_format(
            $value,
            $crate::depot::representation::depot_float_format,
        )
    };
    ($value:expr, (option: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_option_format($value, $format)
    };
    ($value:expr, (list: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_list_format($value, $format)
    };
    ($value:expr, (fact: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_fact_format($value, $format)
    };
    ($value:expr, ($format:path, $parse:path)) => {
        $format($value)
    };
}

macro_rules! depot_field_parse {
    ($value:expr, scalar) => {
        $crate::depot::representation::depot_scalar_parse($value)
    };
    ($value:expr, float) => {
        $crate::depot::representation::depot_float_parse($value)
    };
    ($value:expr, option_scalar) => {
        $crate::depot::representation::depot_option_parse(
            $value,
            $crate::depot::representation::depot_scalar_parse,
        )
    };
    ($value:expr, option_duration) => {
        $crate::depot::representation::depot_option_parse(
            $value,
            $crate::depot::representation::depot_duration_parse,
        )
    };
    ($value:expr, list_scalar) => {
        $crate::depot::representation::depot_list_parse(
            $value,
            $crate::depot::representation::depot_scalar_parse,
        )
    };
    ($value:expr, fact_scalar) => {
        $crate::depot::representation::depot_fact_parse(
            $value,
            $crate::depot::representation::depot_scalar_parse,
        )
    };
    ($value:expr, fact_float) => {
        $crate::depot::representation::depot_fact_parse(
            $value,
            $crate::depot::representation::depot_float_parse,
        )
    };
    ($value:expr, (option: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_option_parse($value, $parse)
    };
    ($value:expr, (list: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_list_parse($value, $parse)
    };
    ($value:expr, (fact: $format:path, $parse:path)) => {
        $crate::depot::representation::depot_fact_parse($value, $parse)
    };
    ($value:expr, ($format:path, $parse:path)) => {
        $parse($value)
    };
}

macro_rules! depot_variant_build {
    ($vis:vis $format:ident, $parse:ident, $kind:ty, [$($variant:ident),+ $(,)?]) => {
        $vis fn $format(depot_item: &$kind) -> Option<serde_json::Value> {
            let depot_tag = match depot_item {
                $(<$kind>::$variant => stringify!($variant),)+
            };
            Some(serde_json::Value::Array(alloc::vec![depot_tag.into()]))
        }

        $vis fn $parse(depot_value: serde_json::Value) -> Option<$kind> {
            let mut depot_list = $crate::depot::representation::depot_array_read(depot_value)?;
            let depot_item = match depot_list.next()?.as_str()? {
                $(stringify!($variant) => <$kind>::$variant,)+
                _ => return None,
            };
            depot_list.next().is_none().then_some(depot_item)
        }
    };
}

macro_rules! depot_record_build {
    (
        $vis:vis $format:ident, $parse:ident, $kind:ident {
            $($field:ident : $codec:tt),+ $(,)?
        }
    ) => {
        $vis fn $format(depot_item: &$kind) -> Option<serde_json::Value> {
            Some(serde_json::Value::Array(alloc::vec![
                $($crate::depot::representation::depot_field_format!(&depot_item.$field, $codec)?,)+
            ]))
        }

        $vis fn $parse(depot_value: serde_json::Value) -> Option<$kind> {
            let mut depot_list = $crate::depot::representation::depot_array_read(depot_value)?;
            let depot_item = $kind {
                $($field: $crate::depot::representation::depot_field_parse!(
                    depot_list.next()?,
                    $codec
                )?,)+
            };
            depot_list.next().is_none().then_some(depot_item)
        }
    };
}

pub(super) use {depot_field_format, depot_field_parse, depot_record_build, depot_variant_build};
