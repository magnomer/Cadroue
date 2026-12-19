use alloc::{string::String, vec::Vec};

use cadroue_domain::forge::contract::job_process::{
    JobProcessAdjustment, JobProcessChain, JobProcessRecipe,
};

pub trait ForgeContract: Send + Sync {
    fn forge_argument_write(&self, forge_recipe: &JobProcessRecipe) -> Vec<String>;

    fn forge_chain_format(&self, forge_chain: &JobProcessChain) -> String;

    fn forge_picture_format(&self, forge_adjustments: &[JobProcessAdjustment]) -> String;

    fn forge_list_format(&self, forge_parts: &[String]) -> String;
}
