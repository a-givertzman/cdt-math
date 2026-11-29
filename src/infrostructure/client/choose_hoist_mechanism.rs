use serde::{Deserialize, Serialize};
use crate::algorithm::entities::hoist_mechanism::HoistMechanism;
///
/// User request | Asks user for choose [HoistMechanism] from filtered
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChooseHoistMechanismQuery {
    /// vector of hoisting mechanisms filtered by user characteristics
    pub variants: Vec<HoistMechanism>,
}
//
//
impl ChooseHoistMechanismQuery {
    ///
    /// New instance [ChooseHoistMechanismQuery]
    pub fn new(variants: Vec<HoistMechanism>) -> Self {
        Self {
            variants,
        }
    }
}
///
/// Reply to [ChooseHoistMechanismQuery]
#[derive(Debug, Serialize, Deserialize)]
pub struct ChooseHoistMechanismReply {
    pub answer: HoistMechanism,
}
//
//
impl ChooseHoistMechanismReply {
    ///
    /// New instance [ChooseHoistMechanismReply]
    pub fn new(choosen: HoistMechanism) -> Self {
        Self { 
            answer: choosen
        }
    }
}
