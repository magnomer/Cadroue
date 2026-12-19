use alloc::{string::String, sync::Arc, vec::Vec};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaultCategory {
    VaultCategoryEdit,
    VaultCategoryAudio,
    VaultCategoryDetector,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VaultStorageMode {
    VaultFileMode,
    VaultFolderMode(String),
}

pub trait VaultWorldPort: Send + Sync {
    fn vault_entry_read(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
    ) -> Result<Option<Vec<u8>>, String>;

    fn vault_entry_write(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_content: &str,
    ) -> Result<(), String>;

    fn vault_entry_update(
        &self,
        vault_category: VaultCategory,
        vault_path: &str,
        vault_mode: &VaultStorageMode,
        vault_operation: &mut dyn FnMut(Option<Vec<u8>>) -> Option<String>,
    ) -> Result<(), String>;
}

pub trait VaultContract: Sized {
    fn vault_entrance_create(vault_world: Arc<dyn VaultWorldPort>) -> Self;
}
