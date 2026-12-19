use std::sync::Arc;

use cadroue_infrastructure::supply::InfrastructureComplement;

use crate::accord::AccordEntrance;
use crate::cache::CacheEntrance;
use crate::chandler::ChandlerEntrance;
use crate::courier::CourierEntrance;
use crate::depot::DepotEntrance;
use crate::diary::DiaryEntrance;
use crate::diorama::DioramaEntrance;
use crate::lading::LadingEntrance;
use crate::manifest::ManifestEntrance;
use crate::marshal::MarshalEntrance;
use crate::mintage::MintageEntrance;
use crate::picket::PicketEntrance;
use crate::preference::PreferenceEntrance;
use crate::preset::PresetEntrance;
use crate::seismograph::SeismographEntrance;
use crate::sentinel::SentinelEntrance;
use crate::spectrum::SpectrumEntrance;
use crate::spoor::SpoorEntrance;
use crate::timekeeper::TimekeeperEntrance;
use crate::vault::VaultEntrance;
use crate::wayfinder::WayfinderEntrance;
use crate::wicket::WicketEntrance;

#[unsafe(no_mangle)]
static COMPLEMENT_SUPPLY_PROVIDER: fn() -> InfrastructureComplement = complement_build;

pub fn complement_build() -> InfrastructureComplement {
    let preference_entrance = Arc::new(PreferenceEntrance::default());
    let depot_entrance = Arc::new(DepotEntrance::depot_entrance_create(Arc::clone(
        &preference_entrance,
    )));
    let spectrum_entrance = Arc::new(SpectrumEntrance::spectrum_entrance_create(Arc::clone(
        &preference_entrance,
    )));
    let chandler_entrance = Arc::new(ChandlerEntrance::chandler_entrance_create(Arc::clone(
        &preference_entrance,
    )));
    let courier_entrance = Arc::new(CourierEntrance);

    InfrastructureComplement {
        accord_world_port: Arc::new(AccordEntrance::default()),
        depot_world_port: depot_entrance,
        courier_stream_port: courier_entrance.clone(),
        courier_attempt_port: courier_entrance.clone(),
        courier_executable_port: courier_entrance,
        wayfinder_port: Arc::new(WayfinderEntrance),
        manifest_bundle_port: Arc::new(ManifestEntrance),
        preset_file_port: Arc::new(PresetEntrance),
        wicket_port: Arc::new(WicketEntrance),
        spoor_world_port: Arc::new(SpoorEntrance),
        diary_world_port: Arc::new(DiaryEntrance::default()),
        mintage_world_port: Arc::new(MintageEntrance),
        timekeeper_world_port: Arc::new(TimekeeperEntrance),
        marshal_world_port: Arc::new(MarshalEntrance),
        diorama_world_port: Arc::new(DioramaEntrance::default()),
        preference_world_port: preference_entrance.clone(),
        vault_world_port: Arc::new(VaultEntrance::default()),
        cache_world_port: Arc::new(CacheEntrance::default()),
        picket_world_port: Arc::new(PicketEntrance::picket_entrance_create(preference_entrance)),
        lading_world_port: Arc::new(LadingEntrance),
        sentinel_world_port: Arc::new(SentinelEntrance),
        seismograph_world_port: Arc::new(SeismographEntrance),
        spectrum_world_port: spectrum_entrance,
        chandler_world_port: chandler_entrance,
    }
}
