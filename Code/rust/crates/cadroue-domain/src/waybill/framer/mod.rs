mod contract;
mod crop;

use crate::waybill::contract::{FramerEdges, FramerIntent, FramerRotation, FramerSource};

pub(super) use self::contract::FramerContract;

pub(super) struct FramerEntrance;

impl FramerContract for FramerEntrance {
    fn framer_intent_check(framer_intent: &FramerIntent) -> bool {
        crop::framer_intent_check(framer_intent)
    }

    fn framer_edges_resolve(
        framer_edges: FramerEdges,
        framer_source: FramerSource,
        framer_rotation: FramerRotation,
    ) -> FramerEdges {
        crop::framer_edges_resolve(framer_edges, framer_source, framer_rotation)
    }
}
