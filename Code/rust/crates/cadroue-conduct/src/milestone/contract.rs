#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MilestoneWordPair {
    pub milestone_low_word: u64,
    pub milestone_high_word: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MilestoneRangePair {
    pub milestone_origin_tail: u64,
    pub milestone_origin_head: u64,
    pub milestone_limit_tail: u64,
    pub milestone_limit_head: u64,
}

#[repr(C)]
pub struct MilestoneReadingSnapshot {
    pub milestone_anchors: *const MilestoneWordPair,
    pub milestone_anchors_length: usize,
    pub milestone_coverage: *const MilestoneRangePair,
    pub milestone_coverage_length: usize,
}

pub type MilestoneReadingSink = unsafe extern "system" fn(isize, *const MilestoneReadingSnapshot);
