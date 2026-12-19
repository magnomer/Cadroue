use alloc::sync::Arc;

use crate::accord::contract::AccordStorePort;
use crate::cache::contract::CacheStorePort;
use crate::chandler::contract::{ChandlerInstallPort, ChandlerStorePort};
use crate::depot::contract::DepotStoragePort;
use crate::diary::contract::DiaryStorePort;
use crate::diorama::contract::DioramaStorePort;
use crate::forge::contract::job_process::JobProcessPort;
use crate::lading::contract::LadingFolderPort;
use crate::marshal::contract::MarshalPort;
use crate::mintage::contract::MintagePort;
use crate::nomenclator::contract::NomenclatorPathPort;
use crate::notary::contract::{NotaryAcquisitionPort, NotaryAnchorPort, NotaryFramePort};
use crate::picket::contract::PicketPort;
use crate::preference::contract::PreferenceStorePort;
use crate::preset::contract::PresetStorePort;
use crate::roundsman::contract::ManifestPort;
use crate::seismograph::contract::SeismographAudioPort;
use crate::sentinel::contract::SentinelProbePort;
use crate::spectrum::contract::SpectrumStorePort;
use crate::spoor::contract::SpoorPort;
use crate::surveyor::contract::WatchmanScanPort;
use crate::timekeeper::contract::TimekeeperPort;
use crate::vault::contract::VaultStorePort;
use crate::waybill::contract::CheckupScanPort;

#[derive(Clone)]
pub struct DomainSupply {
    pub accord_store_port: Arc<dyn AccordStorePort>,
    pub depot_storage_port: Arc<dyn DepotStoragePort>,
    pub job_process_port: Arc<dyn JobProcessPort>,
    pub nomenclator_path_port: Arc<dyn NomenclatorPathPort>,
    pub notary_frame_port: Arc<dyn NotaryFramePort>,
    pub notary_acquisition_port: Arc<dyn NotaryAcquisitionPort>,
    pub notary_anchor_port: Arc<dyn NotaryAnchorPort>,
    pub preset_store_port: Arc<dyn PresetStorePort>,
    pub manifest_port: Arc<dyn ManifestPort>,
    pub watchman_scan_port: Arc<dyn WatchmanScanPort>,
    pub checkup_scan_port: Arc<dyn CheckupScanPort>,
    pub spoor_port: Arc<dyn SpoorPort>,
    pub diary_store_port: Arc<dyn DiaryStorePort>,
    pub mintage_port: Arc<dyn MintagePort>,
    pub timekeeper_port: Arc<dyn TimekeeperPort>,
    pub marshal_port: Arc<dyn MarshalPort>,
    pub diorama_store_port: Arc<dyn DioramaStorePort>,
    pub preference_store_port: Arc<dyn PreferenceStorePort>,
    pub vault_store_port: Arc<dyn VaultStorePort>,
    pub cache_store_port: Arc<dyn CacheStorePort>,
    pub picket_port: Arc<dyn PicketPort>,
    pub lading_folder_port: Arc<dyn LadingFolderPort>,
    pub sentinel_probe_port: Arc<dyn SentinelProbePort>,
    pub seismograph_audio_port: Arc<dyn SeismographAudioPort>,
    pub spectrum_store_port: Arc<dyn SpectrumStorePort>,
    pub chandler_store_port: Arc<dyn ChandlerStorePort>,
    pub chandler_install_port: Arc<dyn ChandlerInstallPort>,
}

unsafe extern "Rust" {
    static DOMAIN_SUPPLY_PROVIDER: fn() -> DomainSupply;
}

pub fn domain_supply_read() -> DomainSupply {
    unsafe { DOMAIN_SUPPLY_PROVIDER() }
}
