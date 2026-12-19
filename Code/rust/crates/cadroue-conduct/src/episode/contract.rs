#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EpisodeEditInput {
    pub episode_edit_kind: u8,
    pub episode_first_word: u64,
    pub episode_second_word: u64,
    pub episode_order: *const u64,
    pub episode_order_count: usize,
    pub episode_selection: *const u64,
    pub episode_selection_count: usize,
    pub episode_name_input: *const EpisodeNameInput,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct EpisodeNameInput {
    pub episode_name_unit: *const u16,
    pub episode_name_length: usize,
    pub episode_prefix_unit: *const u16,
    pub episode_prefix_length: usize,
    pub episode_suffix_unit: *const u16,
    pub episode_suffix_length: usize,
}

#[repr(C)]
pub struct EpisodeSectionSnapshot {
    pub episode_identity: u64,
    pub episode_name_bytes: *const u8,
    pub episode_name_length: usize,
    pub episode_prefix_bytes: *const u8,
    pub episode_prefix_length: usize,
    pub episode_suffix_bytes: *const u8,
    pub episode_suffix_length: usize,
    pub episode_origin_tail: u64,
    pub episode_origin_head: u64,
    pub episode_end_tail: u64,
    pub episode_end_head: u64,
    pub episode_color: u32,
    pub episode_shade: u8,
}

#[repr(C)]
pub struct EpisodeSnapshot {
    pub episode_verdict: u8,
    pub episode_reach_presence: u8,
    pub episode_reach_tail: u64,
    pub episode_reach_head: u64,
    pub episode_facts_presence: u8,
    pub episode_path_bytes: *const u8,
    pub episode_path_length: usize,
    pub episode_video_presence: u8,
    pub episode_audio_presence: u8,
    pub episode_size_kind: u8,
    pub episode_width: u32,
    pub episode_height: u32,
    pub episode_coding_presence: u8,
    pub episode_coding_bytes: *const u8,
    pub episode_coding_length: usize,
    pub episode_rate_presence: u8,
    pub episode_rate_numerator: u32,
    pub episode_rate_denominator: u32,
    pub episode_samplerate_presence: u8,
    pub episode_samplerate: u32,
    pub episode_channel_presence: u8,
    pub episode_channel: u32,
    pub episode_anchor_presence: u8,
    pub episode_anchor: u64,
    pub episode_undo_availability: u8,
    pub episode_redo_availability: u8,
    pub episode_sections: *const EpisodeSectionSnapshot,
    pub episode_sections_length: usize,
    pub episode_selection: *const u64,
    pub episode_selection_length: usize,
}

pub type EpisodeViewSink = unsafe extern "system" fn(isize, *const EpisodeSnapshot);
