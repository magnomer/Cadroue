#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerEdges {
    pub framer_left_edge: u32,
    pub framer_top_edge: u32,
    pub framer_right_edge: u32,
    pub framer_bottom_edge: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FramerRotation {
    #[default]
    FramerRotationAbsence,
    FramerClockwiseRotation,
    FramerRotationHalf,
    FramerCounterclockwiseRotation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerFlip {
    pub framer_horizontal_flip: bool,
    pub framer_vertical_flip: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerIntent {
    pub framer_intent_edges: FramerEdges,
    pub framer_intent_rotation: FramerRotation,
    pub framer_intent_flip: FramerFlip,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerSource {
    pub framer_source_extent: FramerExtent,
    pub framer_source_video: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FramerExtent {
    pub framer_extent_width: i32,
    pub framer_extent_height: i32,
}
