pub mod contract;
mod pick;

use alloc::{string::String, vec::Vec};
use cadroue_application::mintage::{MintageEntrance, contract::MintageContract};

use crate::quire::contract::{
    QuireContract, QuireKind, QuireRefusal, QuireSeed, QuireTab, QuireTitle,
};

#[derive(Clone)]
pub struct QuireSession {
    quire_mintage: MintageEntrance,
    quire_state: pick::QuireState,
}

pub struct QuireEntrance;

impl QuireContract for QuireEntrance {
    fn quire_create(&self, quire_mintage: MintageEntrance) -> QuireSession {
        let quire_tabs = pick::QUIRE_DEFAULTS
            .into_iter()
            .filter_map(|quire_kind| {
                let quire_identity = MintageContract::mintage_id_create(&quire_mintage).ok()?;
                Some(QuireTab {
                    quire_identity,
                    quire_kind,
                    quire_name: None,
                })
            })
            .collect();
        QuireSession {
            quire_mintage,
            quire_state: pick::quire_build(quire_tabs),
        }
    }

    fn quire_titles_read(&self, quire_session: &QuireSession) -> Vec<QuireTitle> {
        pick::quire_titles_read(&quire_session.quire_state)
    }

    fn quire_selection_read(&self, quire_session: &QuireSession) -> Option<[u8; 16]> {
        quire_session.quire_state.quire_selection
    }

    fn quire_kind_read(
        &self,
        quire_session: &QuireSession,
        quire_identity: [u8; 16],
    ) -> Option<QuireKind> {
        pick::quire_kind_read(&quire_session.quire_state, quire_identity)
    }

    fn quire_channels_read(&self, quire_session: &QuireSession) -> Vec<[u8; 16]> {
        pick::quire_channels_read(&quire_session.quire_state)
    }

    fn quire_select(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
    ) -> Result<bool, QuireRefusal> {
        pick::quire_select(&mut quire_session.quire_state, quire_identity)
    }

    fn quire_add(
        &self,
        quire_session: &mut QuireSession,
        quire_kind: QuireKind,
    ) -> Result<[u8; 16], QuireRefusal> {
        let quire_identity = MintageContract::mintage_id_create(&quire_session.quire_mintage)
            .map_err(|_| QuireRefusal::QuireRefusalUnavailability)?;
        pick::quire_tab_add(
            &mut quire_session.quire_state,
            QuireTab {
                quire_identity,
                quire_kind,
                quire_name: None,
            },
        );
        Ok(quire_identity)
    }

    fn quire_remove(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
    ) -> Result<QuireKind, QuireRefusal> {
        pick::quire_tab_remove(&mut quire_session.quire_state, quire_identity)
    }

    fn quire_name_change(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
        quire_input: Option<String>,
    ) -> Result<bool, QuireRefusal> {
        pick::quire_name_change(&mut quire_session.quire_state, quire_identity, quire_input)
    }

    fn quire_tab_move(
        &self,
        quire_session: &mut QuireSession,
        quire_identity: [u8; 16],
        quire_index: usize,
    ) -> Result<bool, QuireRefusal> {
        pick::quire_tab_move(&mut quire_session.quire_state, quire_identity, quire_index)
    }

    fn quire_tab_clear(&self, quire_session: &mut QuireSession) -> Vec<(QuireKind, [u8; 16])> {
        pick::quire_tabs_clear(&mut quire_session.quire_state)
    }

    fn quire_tab_restore(
        &self,
        quire_session: &mut QuireSession,
        quire_seeds: &[QuireSeed],
        quire_index: usize,
    ) -> Result<Vec<[u8; 16]>, QuireRefusal> {
        let mut quire_identities = Vec::with_capacity(quire_seeds.len());
        let mut quire_tabs = Vec::with_capacity(quire_seeds.len());
        for quire_seed in quire_seeds {
            let quire_identity = MintageContract::mintage_id_create(&quire_session.quire_mintage)
                .map_err(|_| QuireRefusal::QuireRefusalUnavailability)?;
            quire_identities.push(quire_identity);
            quire_tabs.push(QuireTab {
                quire_identity,
                quire_kind: quire_seed.quire_seed_kind,
                quire_name: quire_seed.quire_seed_name.clone(),
            });
        }
        pick::quire_tabs_replace(&mut quire_session.quire_state, quire_tabs, quire_index);
        Ok(quire_identities)
    }
}
