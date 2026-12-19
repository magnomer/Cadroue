use alloc::sync::Arc;

use crate::accord::AccordEntrance;
use crate::cache::CacheEntrance;
use crate::chandler::ChandlerEntrance;
use crate::covey::CoveyEntrance;
use crate::depot::DepotEntrance;
use crate::diary::DiaryEntrance;
use crate::diorama::DioramaEntrance;
use crate::dock::DockEntrance;
use crate::docket::DocketEntrance;
use crate::formulary::FormularyEntrance;
use crate::headcount::HeadcountEntrance;
use crate::job::JobEntrance;
use crate::lading::LadingEntrance;
use crate::marshal::MarshalEntrance;
use crate::mender::MenderEntrance;
use crate::milestone::MilestoneEntrance;
use crate::mintage::MintageEntrance;
use crate::picket::PicketEntrance;
use crate::preference::PreferenceEntrance;
use crate::purser::PurserEntrance;
use crate::regimen::RegimenEntrance;
use crate::roundsman::RoundsmanEntrance;
use crate::seismograph::SeismographEntrance;
use crate::sentinel::SentinelEntrance;
use crate::spectrum::SpectrumEntrance;
use crate::spoor::SpoorEntrance;
use crate::subsidiary::SubsidiaryEntrance;
use crate::timekeeper::TimekeeperEntrance;
use crate::vault::VaultEntrance;
use crate::watchman::WatchmanEntrance;
use crate::wayfinder::WayfinderEntrance;
use crate::wharf::WharfEntrance;

pub struct ApplicationSupply {
    pub accord_entrance: AccordEntrance,
    pub wharf_entrance: WharfEntrance,
    pub dock_entrance: DockEntrance,
    pub job_entrance: JobEntrance,
    pub mender_entrance: MenderEntrance,
    pub covey_entrance: CoveyEntrance,
    pub headcount_entrance: HeadcountEntrance,
    pub formulary_entrance: FormularyEntrance,
    pub regimen_entrance: RegimenEntrance,
    pub subsidiary_entrance: SubsidiaryEntrance,
    pub watchman_entrance: WatchmanEntrance,
    pub roundsman_entrance: RoundsmanEntrance,
    pub docket_entrance: DocketEntrance,
    pub seismograph_entrance: SeismographEntrance,
    pub milestone_entrance: MilestoneEntrance,
    pub purser_entrance: PurserEntrance,
    pub wayfinder_entrance: WayfinderEntrance,
    pub lading_entrance: LadingEntrance,
    pub depot_entrance: DepotEntrance,
    pub spoor_entrance: SpoorEntrance,
    pub diary_entrance: DiaryEntrance,
    pub mintage_entrance: MintageEntrance,
    pub timekeeper_entrance: TimekeeperEntrance,
    pub marshal_entrance: MarshalEntrance,
    pub diorama_entrance: DioramaEntrance,
    pub preference_entrance: PreferenceEntrance,
    pub vault_entrance: VaultEntrance,
    pub cache_entrance: CacheEntrance,
    pub picket_entrance: PicketEntrance,
    pub sentinel_entrance: SentinelEntrance,
    pub spectrum_entrance: SpectrumEntrance,
    pub chandler_entrance: ChandlerEntrance,
}

pub fn application_supply_build() -> ApplicationSupply {
    let domain_supply = Arc::new(cadroue_domain::supply::domain_supply_read());

    ApplicationSupply {
        accord_entrance: AccordEntrance::accord_entrance_create(Arc::clone(&domain_supply)),
        wharf_entrance: WharfEntrance::wharf_entrance_create(Arc::clone(&domain_supply)),
        dock_entrance: DockEntrance::dock_entrance_create(Arc::clone(&domain_supply)),
        job_entrance: JobEntrance::job_entrance_create(Arc::clone(&domain_supply)),
        mender_entrance: MenderEntrance::mender_entrance_create(Arc::clone(&domain_supply)),
        covey_entrance: CoveyEntrance::covey_entrance_create(),
        headcount_entrance: HeadcountEntrance::headcount_entrance_create(Arc::clone(
            &domain_supply,
        )),
        formulary_entrance: FormularyEntrance::formulary_entrance_create(Arc::clone(
            &domain_supply,
        )),
        regimen_entrance: RegimenEntrance::regimen_entrance_create(Arc::clone(&domain_supply)),
        subsidiary_entrance: SubsidiaryEntrance::subsidiary_entrance_create(Arc::clone(
            &domain_supply,
        )),
        watchman_entrance: WatchmanEntrance::watchman_entrance_create(Arc::clone(&domain_supply)),
        roundsman_entrance: RoundsmanEntrance::roundsman_entrance_create(Arc::clone(
            &domain_supply,
        )),
        docket_entrance: DocketEntrance::docket_entrance_create(),
        seismograph_entrance: SeismographEntrance::seismograph_entrance_create(Arc::clone(
            &domain_supply,
        )),
        milestone_entrance: MilestoneEntrance::milestone_entrance_create(Arc::clone(
            &domain_supply,
        )),
        purser_entrance: PurserEntrance::purser_entrance_create(Arc::clone(&domain_supply)),
        wayfinder_entrance: WayfinderEntrance::wayfinder_entrance_create(Arc::clone(
            &domain_supply,
        )),
        lading_entrance: LadingEntrance::lading_entrance_create(Arc::clone(&domain_supply)),
        depot_entrance: DepotEntrance::depot_entrance_create(Arc::clone(&domain_supply)),
        spoor_entrance: SpoorEntrance::spoor_entrance_create(Arc::clone(&domain_supply)),
        diary_entrance: DiaryEntrance::diary_entrance_create(Arc::clone(&domain_supply)),
        mintage_entrance: MintageEntrance::mintage_entrance_create(Arc::clone(&domain_supply)),
        timekeeper_entrance: TimekeeperEntrance::timekeeper_entrance_create(Arc::clone(
            &domain_supply,
        )),
        marshal_entrance: MarshalEntrance::marshal_entrance_create(Arc::clone(&domain_supply)),
        diorama_entrance: DioramaEntrance::diorama_entrance_create(Arc::clone(&domain_supply)),
        preference_entrance: PreferenceEntrance::preference_entrance_create(Arc::clone(
            &domain_supply,
        )),
        vault_entrance: VaultEntrance::vault_entrance_create(Arc::clone(&domain_supply)),
        cache_entrance: CacheEntrance::cache_entrance_create(Arc::clone(&domain_supply)),
        picket_entrance: PicketEntrance::picket_entrance_create(Arc::clone(&domain_supply)),
        sentinel_entrance: SentinelEntrance::sentinel_entrance_create(Arc::clone(&domain_supply)),
        spectrum_entrance: SpectrumEntrance::spectrum_entrance_create(Arc::clone(&domain_supply)),
        chandler_entrance: ChandlerEntrance::chandler_entrance_create(domain_supply),
    }
}
