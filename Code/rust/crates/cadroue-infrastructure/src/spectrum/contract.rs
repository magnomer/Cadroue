use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumWorldFile {
    pub spectrum_file_path: String,
    pub spectrum_file_bytes: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpectrumWorldState {
    pub spectrum_state_folder: String,
    pub spectrum_hidden_bytes: Option<Vec<u8>>,
    pub spectrum_file_list: Vec<SpectrumWorldFile>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpectrumWorldFailure {
    SpectrumWorldUnavailability,
    SpectrumWorldStorage(String),
}

pub trait SpectrumWorldPort: Send + Sync {
    fn spectrum_state_read(&self) -> Result<SpectrumWorldState, SpectrumWorldFailure>;

    fn spectrum_file_read(&self, spectrum_path: &str) -> Result<Vec<u8>, SpectrumWorldFailure>;

    fn spectrum_file_import(
        &self,
        spectrum_source: &str,
        spectrum_file_name: &str,
    ) -> Result<String, SpectrumWorldFailure>;

    fn spectrum_file_write(
        &self,
        spectrum_target: &str,
        spectrum_bytes: &[u8],
    ) -> Result<(), SpectrumWorldFailure>;

    fn spectrum_hidden_write(&self, spectrum_bytes: &[u8]) -> Result<(), SpectrumWorldFailure>;

    fn spectrum_file_remove(&self, spectrum_path: &str) -> Result<(), SpectrumWorldFailure>;
}

pub trait SpectrumContract: Sized {
    fn spectrum_entrance_create(spectrum_world: Arc<dyn SpectrumWorldPort>) -> Self;
}
