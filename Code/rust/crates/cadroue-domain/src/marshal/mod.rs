pub mod contract;

use crate::marshal::contract::MarshalContract;

pub struct MarshalEntrance;

impl MarshalContract for MarshalEntrance {
    fn marshal_token_check(marshal_token: u64) -> bool {
        marshal_token != 0
    }
}
