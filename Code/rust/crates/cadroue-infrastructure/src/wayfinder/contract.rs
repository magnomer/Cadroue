pub mod wayfinder_path;

use alloc::sync::Arc;

use crate::wayfinder::contract::wayfinder_path::WayfinderGrammarPort;

pub trait WayfinderContract: Send + Sync + Sized {
    fn wayfinder_entrance_create(wayfinder_grammar: Arc<dyn WayfinderGrammarPort>) -> Self;
}
