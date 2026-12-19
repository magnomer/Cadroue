use crate::waybill::contract::{FramerEdges, FramerIntent, FramerRotation, FramerSource};

const FRAMER_SPAN_MINIMUM: i32 = 2;

pub(super) fn framer_intent_check(framer_intent: &FramerIntent) -> bool {
    let framer_edges = &framer_intent.framer_intent_edges;
    framer_edges.framer_left_edge > 0
        || framer_edges.framer_top_edge > 0
        || framer_edges.framer_right_edge > 0
        || framer_edges.framer_bottom_edge > 0
        || framer_intent.framer_intent_rotation != FramerRotation::FramerRotationAbsence
        || framer_intent.framer_intent_flip.framer_horizontal_flip
        || framer_intent.framer_intent_flip.framer_vertical_flip
}

pub(super) fn framer_edges_resolve(
    framer_edges: FramerEdges,
    framer_source: FramerSource,
    framer_rotation: FramerRotation,
) -> FramerEdges {
    if !framer_source.framer_source_video {
        return FramerEdges::default();
    }

    let framer_extent = framer_source.framer_source_extent;
    let (framer_width, framer_height) = match framer_rotation {
        FramerRotation::FramerClockwiseRotation
        | FramerRotation::FramerCounterclockwiseRotation => (
            framer_extent.framer_extent_height,
            framer_extent.framer_extent_width,
        ),
        _ => (
            framer_extent.framer_extent_width,
            framer_extent.framer_extent_height,
        ),
    };
    let (framer_left_edge, framer_right_edge) = framer_edge_normalize(
        framer_edges.framer_left_edge,
        framer_edges.framer_right_edge,
        framer_width,
    );
    let (framer_top_edge, framer_bottom_edge) = framer_edge_normalize(
        framer_edges.framer_top_edge,
        framer_edges.framer_bottom_edge,
        framer_height,
    );

    FramerEdges {
        framer_left_edge,
        framer_top_edge,
        framer_right_edge,
        framer_bottom_edge,
    }
}

fn framer_edge_normalize(
    framer_near_edge: u32,
    framer_far_edge: u32,
    framer_span: i32,
) -> (u32, u32) {
    if framer_span < FRAMER_SPAN_MINIMUM {
        return (0, 0);
    }

    let framer_limit = (framer_span as u32).saturating_sub(2) & !1;
    let framer_near_value = (framer_near_edge & !1).min(framer_limit);
    let framer_far_value = (framer_far_edge & !1).min((framer_limit - framer_near_value) & !1);
    (framer_near_value, framer_far_value)
}
