use alloc::sync::Arc;

use cadroue_domain::diary::contract::DiaryStorePort;
use cadroue_domain::supply::DomainSupply;

use crate::accord::AccordEntrance;
use crate::accord::contract::{AccordContract, AccordWorldPort};
use crate::cache::CacheEntrance;
use crate::cache::contract::{CacheContract, CacheWorldPort};
use crate::chandler::ChandlerEntrance;
use crate::chandler::contract::{ChandlerContract, ChandlerWorldPort};
use crate::checkup::CheckupEntrance;
use crate::checkup::contract::CheckupContract;
use crate::courier::CourierEntrance;
use crate::courier::contract::{
    CourierAnswer, CourierAttemptPort, CourierContract, CourierExecutablePort, CourierOrder,
    CourierStreamEvidence, CourierStreamOrder, CourierStreamPort, CourierStreamSink,
};
use crate::depot::DepotEntrance;
use crate::depot::contract::{DepotContract, DepotWorldPort};
use crate::diary::DiaryEntrance;
use crate::diary::contract::{DiaryContract, DiaryWorldPort};
use crate::diorama::DioramaEntrance;
use crate::diorama::contract::{DioramaContract, DioramaWorldPort};
use crate::lading::LadingEntrance;
use crate::lading::contract::{LadingContract, LadingWorldPort};
use crate::manifest::ManifestEntrance;
use crate::manifest::contract::{ManifestBundlePort, ManifestContext, ManifestContract};
use crate::marshal::MarshalEntrance;
use crate::marshal::contract::{MarshalContract, MarshalWorldPort};
use crate::mintage::MintageEntrance;
use crate::mintage::contract::{MintageContract, MintageWorldPort};
use crate::notary::NotaryEntrance;
use crate::notary::contract::NotaryContract;
use crate::picket::PicketEntrance;
use crate::picket::contract::{PicketContract, PicketWorldPort};
use crate::preference::PreferenceEntrance;
use crate::preference::contract::{PreferenceContract, PreferenceWorldPort};
use crate::preset::PresetEntrance;
use crate::preset::contract::{PresetContract, PresetFilePort};
use crate::seismograph::SeismographEntrance;
use crate::seismograph::contract::{SeismographContract, SeismographWorldPort};
use crate::sentinel::SentinelEntrance;
use crate::sentinel::contract::{SentinelContract, SentinelWorldPort};
use crate::spectrum::SpectrumEntrance;
use crate::spectrum::contract::{SpectrumContract, SpectrumWorldPort};
use crate::spoor::SpoorEntrance;
use crate::spoor::contract::{SpoorContract, SpoorWorldPort};
use crate::timekeeper::TimekeeperEntrance;
use crate::timekeeper::contract::{TimekeeperContract, TimekeeperWorldPort};
use crate::vault::VaultEntrance;
use crate::vault::contract::{VaultContract, VaultWorldPort};
use crate::watchman::WatchmanEntrance;
use crate::watchman::contract::WatchmanContract;
use crate::wayfinder::WayfinderEntrance;
use crate::wayfinder::contract::WayfinderContract;
use crate::wayfinder::contract::wayfinder_path::WayfinderGrammarPort;
use crate::wicket::contract::WicketPort;

#[derive(Clone)]
pub struct InfrastructureComplement {
    pub accord_world_port: Arc<dyn AccordWorldPort>,
    pub depot_world_port: Arc<dyn DepotWorldPort>,
    pub courier_stream_port: Arc<dyn CourierStreamPort>,
    pub courier_attempt_port: Arc<dyn CourierAttemptPort>,
    pub courier_executable_port: Arc<dyn CourierExecutablePort>,
    pub wayfinder_port: Arc<dyn WayfinderGrammarPort>,
    pub manifest_bundle_port: Arc<dyn ManifestBundlePort>,
    pub preset_file_port: Arc<dyn PresetFilePort>,
    pub wicket_port: Arc<dyn WicketPort>,
    pub spoor_world_port: Arc<dyn SpoorWorldPort>,
    pub diary_world_port: Arc<dyn DiaryWorldPort>,
    pub mintage_world_port: Arc<dyn MintageWorldPort>,
    pub timekeeper_world_port: Arc<dyn TimekeeperWorldPort>,
    pub marshal_world_port: Arc<dyn MarshalWorldPort>,
    pub diorama_world_port: Arc<dyn DioramaWorldPort>,
    pub preference_world_port: Arc<dyn PreferenceWorldPort>,
    pub vault_world_port: Arc<dyn VaultWorldPort>,
    pub cache_world_port: Arc<dyn CacheWorldPort>,
    pub picket_world_port: Arc<dyn PicketWorldPort>,
    pub lading_world_port: Arc<dyn LadingWorldPort>,
    pub sentinel_world_port: Arc<dyn SentinelWorldPort>,
    pub seismograph_world_port: Arc<dyn SeismographWorldPort>,
    pub spectrum_world_port: Arc<dyn SpectrumWorldPort>,
    pub chandler_world_port: Arc<dyn ChandlerWorldPort>,
}

unsafe extern "Rust" {
    static COMPLEMENT_SUPPLY_PROVIDER: fn() -> InfrastructureComplement;
}

#[unsafe(no_mangle)]
static DOMAIN_SUPPLY_PROVIDER: fn() -> DomainSupply = infrastructure_supply_build;

pub fn infrastructure_supply_build() -> DomainSupply {
    let infrastructure_complement = unsafe { COMPLEMENT_SUPPLY_PROVIDER() };
    infrastructure_build(infrastructure_complement)
}

#[derive(Clone)]
struct InfrastructureCourier {
    courier_stream_port: Arc<dyn CourierStreamPort>,
    courier_attempt_port: Arc<dyn CourierAttemptPort>,
}

impl CourierStreamPort for InfrastructureCourier {
    fn courier_stream_run(
        &self,
        courier_order: &CourierStreamOrder,
        courier_sink: &mut CourierStreamSink<'_>,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierStreamEvidence {
        self.courier_stream_port.courier_stream_run(
            courier_order,
            courier_sink,
            courier_cancellation,
        )
    }
}

impl CourierAttemptPort for InfrastructureCourier {
    fn courier_attempt_run(
        &self,
        courier_order: &CourierOrder,
        courier_cancellation: &dyn Fn() -> bool,
    ) -> CourierAnswer {
        self.courier_attempt_port
            .courier_attempt_run(courier_order, courier_cancellation)
    }
}

pub fn infrastructure_build(infrastructure_complement: InfrastructureComplement) -> DomainSupply {
    let infrastructure_courier = InfrastructureCourier {
        courier_stream_port: Arc::clone(&infrastructure_complement.courier_stream_port),
        courier_attempt_port: Arc::clone(&infrastructure_complement.courier_attempt_port),
    };
    let infrastructure_notary = Arc::new(NotaryEntrance::notary_create(
        infrastructure_courier.clone(),
    ));
    let wayfinder_grammar: Arc<dyn WayfinderGrammarPort> =
        infrastructure_complement.wayfinder_port.clone();
    let manifest_context = ManifestContext {
        manifest_context_runner: infrastructure_complement.courier_executable_port,
        manifest_context_folder: infrastructure_complement.manifest_bundle_port,
        manifest_context_path: infrastructure_complement.wayfinder_port,
    };
    let diary_store_port: Arc<dyn DiaryStorePort> = Arc::new(DiaryEntrance::diary_entrance_create(
        infrastructure_complement.diary_world_port,
    ));
    let infrastructure_chandler = Arc::new(ChandlerEntrance::chandler_entrance_create(
        infrastructure_complement.chandler_world_port,
    ));

    DomainSupply {
        accord_store_port: Arc::new(AccordEntrance::accord_entrance_create(
            infrastructure_complement.accord_world_port,
        )),
        depot_storage_port: Arc::new(DepotEntrance::depot_entrance_create(
            infrastructure_complement.depot_world_port,
        )),
        job_process_port: Arc::new(CourierEntrance::courier_create(infrastructure_courier)),
        nomenclator_path_port: Arc::new(WayfinderEntrance::wayfinder_entrance_create(
            wayfinder_grammar,
        )),
        notary_frame_port: infrastructure_notary.clone(),
        notary_acquisition_port: infrastructure_notary.clone(),
        notary_anchor_port: infrastructure_notary.clone(),
        preset_store_port: Arc::new(PresetEntrance::preset_entrance_create(
            infrastructure_complement.preset_file_port,
        )),
        manifest_port: Arc::new(ManifestEntrance::manifest_entrance_create(manifest_context)),
        watchman_scan_port: Arc::new(WatchmanEntrance::watchman_entrance_create(
            Arc::clone(&infrastructure_complement.courier_stream_port),
            Arc::clone(&infrastructure_complement.wicket_port),
        )),
        checkup_scan_port: Arc::new(CheckupEntrance::checkup_entrance_create(
            infrastructure_complement.courier_stream_port,
            infrastructure_notary,
            infrastructure_complement.wicket_port,
        )),
        spoor_port: Arc::new(SpoorEntrance::spoor_entrance_create(
            infrastructure_complement.spoor_world_port,
            Arc::clone(&diary_store_port),
        )),
        diary_store_port,
        mintage_port: Arc::new(MintageEntrance::mintage_entrance_create(
            infrastructure_complement.mintage_world_port,
        )),
        timekeeper_port: Arc::new(TimekeeperEntrance::timekeeper_entrance_create(
            infrastructure_complement.timekeeper_world_port,
        )),
        marshal_port: Arc::new(MarshalEntrance::marshal_entrance_create(
            infrastructure_complement.marshal_world_port,
        )),
        diorama_store_port: Arc::new(DioramaEntrance::diorama_entrance_create(
            infrastructure_complement.diorama_world_port,
        )),
        preference_store_port: Arc::new(PreferenceEntrance::preference_entrance_create(
            infrastructure_complement.preference_world_port,
        )),
        vault_store_port: Arc::new(VaultEntrance::vault_entrance_create(
            infrastructure_complement.vault_world_port,
        )),
        cache_store_port: Arc::new(CacheEntrance::cache_entrance_create(
            infrastructure_complement.cache_world_port,
        )),
        picket_port: Arc::new(PicketEntrance::picket_entrance_create(
            infrastructure_complement.picket_world_port,
        )),
        lading_folder_port: Arc::new(LadingEntrance::lading_entrance_create(
            infrastructure_complement.lading_world_port,
        )),
        sentinel_probe_port: Arc::new(SentinelEntrance::sentinel_entrance_create(
            infrastructure_complement.sentinel_world_port,
        )),
        seismograph_audio_port: Arc::new(SeismographEntrance::seismograph_entrance_create(
            infrastructure_complement.seismograph_world_port,
        )),
        spectrum_store_port: Arc::new(SpectrumEntrance::spectrum_entrance_create(
            infrastructure_complement.spectrum_world_port,
        )),
        chandler_store_port: infrastructure_chandler.clone(),
        chandler_install_port: infrastructure_chandler,
    }
}
