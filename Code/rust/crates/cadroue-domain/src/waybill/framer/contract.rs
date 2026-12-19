use crate::waybill::contract::{FramerEdges, FramerIntent, FramerRotation, FramerSource};

pub(in crate::waybill) trait FramerContract {
    fn framer_intent_check(framer_intent: &FramerIntent) -> bool;
    fn framer_edges_resolve(
        framer_edges: FramerEdges,
        framer_source: FramerSource,
        framer_rotation: FramerRotation,
    ) -> FramerEdges;
}
