pub mod contract;

mod picture;
mod recipe;
mod repair;
mod sound;

use alloc::{string::String, vec::Vec};

use cadroue_domain::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessChain, JobProcessRecipe,
};

use crate::forge::contract::ForgeContract;

pub struct ForgeEntrance;

impl ForgeContract for ForgeEntrance {
    fn forge_argument_write(&self, forge_recipe: &JobProcessRecipe) -> Vec<String> {
        recipe::forge_recipe_write(forge_recipe)
    }

    fn forge_chain_format(&self, forge_chain: &JobProcessChain) -> String {
        sound::forge_chain_write(forge_chain)
    }

    fn forge_picture_format(&self, forge_adjustments: &[JobProcessAdjustment]) -> String {
        picture::forge_adjustment_write(forge_adjustments)
    }

    fn forge_list_format(&self, forge_parts: &[String]) -> String {
        recipe::forge_list_write(forge_parts)
    }
}
