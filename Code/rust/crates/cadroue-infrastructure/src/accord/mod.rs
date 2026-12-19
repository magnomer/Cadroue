pub mod contract;

use alloc::{borrow::Cow, sync::Arc, vec::Vec};

use cadroue_domain::accord::AccordEntrance as DomainAccord;
use cadroue_domain::accord::contract::{
    AccordContract as _, AccordEntry, AccordRefusal, AccordStorePort,
};
use serde::{Deserialize, Serialize};

use crate::accord::contract::{AccordContract, AccordFileRefusal, AccordWorldPort};

#[derive(Serialize, Deserialize)]
struct AccordPayload<'entry> {
    #[serde(rename = "token")]
    accord_token: Cow<'entry, str>,
    #[serde(rename = "gesture")]
    accord_gesture: Cow<'entry, str>,
}

pub struct AccordEntrance {
    accord_entrance_world: Arc<dyn AccordWorldPort>,
}

impl AccordContract for AccordEntrance {
    fn accord_entrance_create(accord_world: Arc<dyn AccordWorldPort>) -> Self {
        AccordEntrance {
            accord_entrance_world: accord_world,
        }
    }
}

impl AccordStorePort for AccordEntrance {
    fn accord_store_load(&self) -> Result<Vec<AccordEntry>, AccordRefusal> {
        let accord_content = self
            .accord_entrance_world
            .accord_file_load()
            .map_err(accord_refusal_convert)?;
        let Some(accord_body) = accord_content else {
            return Ok(DomainAccord::accord_default_read());
        };
        let accord_items: Vec<AccordPayload<'static>> =
            serde_json::from_str(&accord_body).map_err(|_| AccordRefusal::AccordCorruptRefusal)?;
        Ok(accord_items
            .into_iter()
            .filter_map(|accord_item| {
                let accord_command = DomainAccord::accord_token_parse(&accord_item.accord_token)?;
                Some(AccordEntry {
                    accord_command,
                    accord_scope: DomainAccord::accord_scope_read(accord_command),
                    accord_gesture: accord_item.accord_gesture.into_owned(),
                })
            })
            .collect())
    }

    fn accord_store_save(&self, accord_entries: &[AccordEntry]) -> Result<(), AccordRefusal> {
        let accord_items: Vec<AccordPayload<'_>> = accord_entries
            .iter()
            .map(|accord_entry| AccordPayload {
                accord_token: Cow::Borrowed(DomainAccord::accord_token_read(
                    accord_entry.accord_command,
                )),
                accord_gesture: Cow::Borrowed(&accord_entry.accord_gesture),
            })
            .collect();
        let accord_content = serde_json::to_string_pretty(&accord_items)
            .map_err(|accord_error| AccordRefusal::AccordWriteRefusal(accord_error.to_string()))?;
        self.accord_entrance_world
            .accord_file_save(&accord_content)
            .map_err(accord_refusal_convert)
    }
}

fn accord_refusal_convert(accord_refusal: AccordFileRefusal) -> AccordRefusal {
    match accord_refusal {
        AccordFileRefusal::AccordFileInput(accord_detail) => {
            AccordRefusal::AccordReadRefusal(accord_detail)
        }
        AccordFileRefusal::AccordFileOutput(accord_detail) => {
            AccordRefusal::AccordWriteRefusal(accord_detail)
        }
        AccordFileRefusal::AccordFileCorruption => AccordRefusal::AccordCorruptRefusal,
    }
}
