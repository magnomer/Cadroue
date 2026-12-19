use alloc::{string::String, sync::Arc};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AccordFileRefusal {
    AccordFileInput(String),
    AccordFileOutput(String),
    AccordFileCorruption,
}

pub trait AccordWorldPort: Send + Sync {
    fn accord_file_load(&self) -> Result<Option<String>, AccordFileRefusal>;

    fn accord_file_save(&self, accord_content: &str) -> Result<(), AccordFileRefusal>;
}

pub trait AccordContract: Sized {
    fn accord_entrance_create(accord_world: Arc<dyn AccordWorldPort>) -> Self;
}
