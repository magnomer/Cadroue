use cadroue_application::depot::contract::DepotFailure;
use cadroue_application::supply::ApplicationSupply;

use crate::courier::contract::{CourierRelayComposition, CourierRelaySummary};
use crate::covey::contract::CoveySession;
use crate::foreman::contract::ForemanSession;
use crate::formulary::contract::FormularySession;
use crate::imprimatur::contract::ImprimaturState;
use crate::itinerary::contract::ItinerarySession;
use crate::lading::contract::LadingRack;
use crate::quire::contract::QuireSession;
use crate::sortie::contract::SortieSession;
use crate::weir::contract::WeirSession;

pub struct PurserRack<'purser> {
    pub purser_supply: &'purser ApplicationSupply,
    pub purser_quire: &'purser QuireSession,
    pub purser_lading: &'purser mut LadingRack,
    pub purser_weir: &'purser WeirSession,
    pub purser_sortie: &'purser SortieSession,
    pub purser_covey: &'purser mut CoveySession,
    pub purser_itinerary: &'purser ItinerarySession,
    pub purser_imprimatur: &'purser mut ImprimaturState,
    pub purser_foreman: &'purser mut ForemanSession,
    pub purser_formulary: Option<&'purser FormularySession>,
}

pub trait PurserContract {
    fn purser_relay_run(
        &self,
        purser_rack: &mut PurserRack<'_>,
        purser_relay: &CourierRelayComposition<'_>,
    ) -> Result<CourierRelaySummary, DepotFailure>;

    fn purser_seal_run(
        &self,
        purser_rack: &mut PurserRack<'_>,
        purser_relay: &CourierRelayComposition<'_>,
        purser_summary: &mut CourierRelaySummary,
    ) -> Result<(), DepotFailure>;
}
