pub mod contract;

use alloc::string::String;

use crate::chandler::contract::{ChandlerAsset, ChandlerContract, ChandlerRefusal};

const CHANDLER_ASSET_PREFIX: &str = "mpv-dev-x86_64-";
const CHANDLER_ASSET_VARIANT: &str = "-v3-";
const CHANDLER_ARCHIVE_EXTENSION: &str = ".7z";
const CHANDLER_ARCHIVE_ZIP: &str = ".zip";
const CHANDLER_ARCHIVE_FALLBACK: &str = "mpv-dev.archive";

const CHANDLER_SHADER_POWER: &str = "pow(c.x, 2.0 - Config.contrast)";
const CHANDLER_SHADER_LEGACY: &str = "(2.0 - Config.contrast)";
const CHANDLER_CHANNEL_SOURCE: &str =
    "c.x = lerp(c.x, pow(c.x, 2.0 - Config.contrast), smoothstep(0.0, 1.0, c.x));";
const CHANDLER_CHANNEL_TARGET: &str = "c.x = (c.x - 0.5) * Config.contrast + 0.5;";
const CHANDLER_COLOR_SOURCE: &str = "c = (c - 0.5) * (2.0 - Config.contrast) + 0.5;";
const CHANDLER_COLOR_TARGET: &str = "c = (c - 0.5) * Config.contrast + 0.5;";
const CHANDLER_CHANNEL_MARKER: &str = "(c.x - 0.5) * Config.contrast + 0.5";
const CHANDLER_COLOR_MARKER: &str = "(c - 0.5) * Config.contrast + 0.5";

pub struct ChandlerEntrance;

impl ChandlerContract for ChandlerEntrance {
    fn chandler_asset_select(
        chandler_assets: &[ChandlerAsset],
    ) -> Result<ChandlerAsset, ChandlerRefusal> {
        for chandler_asset in chandler_assets {
            let chandler_lower_name = chandler_asset.chandler_asset_name.to_ascii_lowercase();
            if !chandler_lower_name.starts_with(CHANDLER_ASSET_PREFIX)
                || chandler_lower_name.contains(CHANDLER_ASSET_VARIANT)
            {
                continue;
            }
            if !chandler_lower_name.ends_with(CHANDLER_ARCHIVE_EXTENSION)
                && !chandler_lower_name.ends_with(CHANDLER_ARCHIVE_ZIP)
            {
                continue;
            }
            if chandler_asset.chandler_asset_address.trim().is_empty() {
                continue;
            }
            return Ok(chandler_asset.clone());
        }
        Err(ChandlerRefusal::ChandlerReasonAsset(String::from(
            "No x86_64 libmpv asset was found in the latest mpv-winbuild release.",
        )))
    }

    fn chandler_archive_resolve(chandler_address: &str) -> String {
        let chandler_without_fragment = chandler_address
            .split('#')
            .next()
            .unwrap_or(chandler_address);
        let chandler_without_query = chandler_without_fragment
            .split('?')
            .next()
            .unwrap_or(chandler_without_fragment);
        let chandler_tail = chandler_without_query
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim();
        if chandler_tail.is_empty() {
            String::from(CHANDLER_ARCHIVE_FALLBACK)
        } else {
            String::from(chandler_tail)
        }
    }

    fn chandler_shader_match(chandler_content: &str) -> bool {
        chandler_content.contains(CHANDLER_SHADER_POWER)
            || chandler_content.contains(CHANDLER_SHADER_LEGACY)
            || chandler_content.contains(CHANDLER_CHANNEL_MARKER)
            || chandler_content.contains(CHANDLER_COLOR_MARKER)
    }

    fn chandler_shader_apply(chandler_content: &str) -> Result<Option<String>, ChandlerRefusal> {
        let chandler_result = chandler_content
            .replace(CHANDLER_CHANNEL_SOURCE, CHANDLER_CHANNEL_TARGET)
            .replace(CHANDLER_COLOR_SOURCE, CHANDLER_COLOR_TARGET);
        if chandler_result == chandler_content {
            if chandler_content.contains(CHANDLER_CHANNEL_MARKER)
                || chandler_content.contains(CHANDLER_COLOR_MARKER)
            {
                return Ok(None);
            }
            return Err(ChandlerRefusal::ChandlerReasonShader(String::from(
                "Flyleaf contrast shader formula was not found.",
            )));
        }
        Ok(Some(chandler_result))
    }
}
