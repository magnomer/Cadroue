use core::fmt;

use serde::de::{IgnoredAny, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

pub(super) const NOTARY_STREAM_MAXIMUM: usize = 256;

pub(super) struct NotaryPresence<Element>(pub(super) Option<Option<Element>>);

impl<Element> NotaryPresence<Element> {
    pub(super) fn notary_presence_read(&self) -> Option<&Element> {
        self.0.as_ref().and_then(Option::as_ref)
    }
}

impl<Element> Default for NotaryPresence<Element> {
    fn default() -> Self {
        Self(None)
    }
}

impl<'de, Element: Deserialize<'de>> Deserialize<'de> for NotaryPresence<Element> {
    fn deserialize<Source: Deserializer<'de>>(
        notary_deserializer: Source,
    ) -> Result<Self, Source::Error> {
        Option::<Element>::deserialize(notary_deserializer)
            .map(|notary_value| Self(Some(notary_value)))
    }
}

#[derive(Deserialize)]
pub(super) struct NotaryReading {
    #[serde(rename = "streams", default, deserialize_with = "notary_stream_read")]
    pub(super) notary_reading_streams: Option<NotaryStreams>,
    #[serde(rename = "format", default)]
    pub(super) notary_reading_container: NotaryPresence<NotaryReadingContainer>,
    #[serde(rename = "error", default)]
    pub(super) notary_reading_failure: NotaryPresence<NotaryReadingFault>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingStream {
    #[serde(rename = "index", default)]
    pub(super) notary_reading_index: NotaryPresence<i64>,
    #[serde(rename = "codec_type", default)]
    pub(super) notary_reading_kind: NotaryPresence<String>,
    #[serde(rename = "codec_name", default)]
    pub(super) notary_reading_decoder: NotaryPresence<String>,
    #[serde(rename = "width", default)]
    pub(super) notary_reading_width: NotaryPresence<i64>,
    #[serde(rename = "height", default)]
    pub(super) notary_reading_height: NotaryPresence<i64>,
    #[serde(rename = "sample_aspect_ratio", default)]
    pub(super) notary_reading_aspect: NotaryPresence<String>,
    #[serde(rename = "avg_frame_rate", default)]
    pub(super) notary_reading_rate: NotaryPresence<String>,
    #[serde(rename = "time_base", default)]
    pub(super) notary_reading_base: NotaryPresence<String>,
    #[serde(rename = "start_pts", default)]
    pub(super) notary_reading_origin: NotaryPresence<i64>,
    #[serde(rename = "start_time", default)]
    pub(super) notary_decimal_origin: NotaryPresence<String>,
    #[serde(rename = "duration_ts", default)]
    pub(super) notary_reading_duration: NotaryPresence<i64>,
    #[serde(rename = "duration", default)]
    pub(super) notary_decimal_duration: NotaryPresence<String>,
    #[serde(rename = "bit_rate", default)]
    pub(super) notary_reading_bitrate: NotaryPresence<String>,
    #[serde(rename = "sample_rate", default)]
    pub(super) notary_audio_rate: NotaryPresence<String>,
    #[serde(rename = "channels", default)]
    pub(super) notary_audio_channel: NotaryPresence<i64>,
    #[serde(rename = "channel_layout", default)]
    pub(super) notary_audio_layout: NotaryPresence<String>,
    #[serde(rename = "pix_fmt", default)]
    pub(super) notary_reading_pixel: NotaryPresence<String>,
    #[serde(rename = "color_range", default)]
    pub(super) notary_reading_range: NotaryPresence<String>,
    #[serde(rename = "disposition", default)]
    pub(super) notary_reading_disposition: NotaryPresence<NotaryReadingDisposition>,
    #[serde(rename = "tags", default)]
    pub(super) notary_reading_tags: NotaryPresence<NotaryReadingTags>,
    #[serde(rename = "side_data_list", default)]
    pub(super) notary_reading_sides: NotaryPresence<Vec<NotaryReadingSide>>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingFailure {
    #[serde(rename = "error", default)]
    pub(super) notary_reading_failure: NotaryPresence<NotaryReadingFault>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingContainer {
    #[serde(rename = "start_time", default)]
    pub(super) notary_decimal_origin: NotaryPresence<String>,
    #[serde(rename = "duration", default)]
    pub(super) notary_decimal_duration: NotaryPresence<String>,
    #[serde(rename = "bit_rate", default)]
    pub(super) notary_reading_bitrate: NotaryPresence<String>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingDisposition {
    #[serde(rename = "attached_pic", default)]
    pub(super) notary_reading_picture: NotaryPresence<i64>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingTags {
    #[serde(rename = "rotate", default)]
    pub(super) notary_reading_rotation: NotaryPresence<String>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingSide {
    #[serde(rename = "side_data_type", default)]
    pub(super) notary_side_kind: NotaryPresence<String>,
    #[serde(rename = "rotation", default)]
    pub(super) notary_side_rotation: NotaryPresence<f64>,
}

#[derive(Deserialize)]
pub(super) struct NotaryReadingFault {
    #[serde(rename = "code", default)]
    pub(super) notary_reading_code: NotaryPresence<i64>,
    #[serde(rename = "string", default)]
    pub(super) notary_reading_message: NotaryPresence<String>,
}

pub(super) enum NotaryStreams {
    NotaryStreamsNullity,
    NotaryStreamsList(Vec<NotaryReadingStream>),
    NotaryStreamsExcess,
}

struct NotaryStreamCounter;

impl<'de> Visitor<'de> for NotaryStreamCounter {
    type Value = NotaryStreams;

    fn expecting(&self, notary_formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        notary_formatter.write_str("a sequence of streams")
    }

    fn visit_none<Failure>(self) -> Result<Self::Value, Failure> {
        Ok(NotaryStreams::NotaryStreamsNullity)
    }

    fn visit_unit<Failure>(self) -> Result<Self::Value, Failure> {
        Ok(NotaryStreams::NotaryStreamsNullity)
    }

    fn visit_some<Source>(self, notary_deserializer: Source) -> Result<Self::Value, Source::Error>
    where
        Source: Deserializer<'de>,
    {
        notary_deserializer.deserialize_seq(self)
    }

    fn visit_seq<Sequence>(
        self,
        mut notary_sequence: Sequence,
    ) -> Result<Self::Value, Sequence::Error>
    where
        Sequence: SeqAccess<'de>,
    {
        let mut notary_streams = Vec::new();
        while notary_streams.len() < NOTARY_STREAM_MAXIMUM {
            match notary_sequence.next_element::<NotaryReadingStream>()? {
                Some(notary_stream) => notary_streams.push(notary_stream),
                None => return Ok(NotaryStreams::NotaryStreamsList(notary_streams)),
            }
        }
        match notary_sequence.next_element::<NotaryReadingStream>()? {
            None => Ok(NotaryStreams::NotaryStreamsList(notary_streams)),
            Some(_) => {
                while notary_sequence.next_element::<IgnoredAny>()?.is_some() {}
                Ok(NotaryStreams::NotaryStreamsExcess)
            }
        }
    }
}

fn notary_stream_read<'de, Source>(
    notary_deserializer: Source,
) -> Result<Option<NotaryStreams>, Source::Error>
where
    Source: Deserializer<'de>,
{
    notary_deserializer
        .deserialize_option(NotaryStreamCounter)
        .map(Some)
}
