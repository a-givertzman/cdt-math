use serde::{Deserialize, Serialize};
use crate::algorithm::entities::hoist::hoist_group::HoistGroup;
///
/// Represents a [hoist mechanism](docs/catalogsPurchasedEquipment.xlsx) with technical specifications and load capacities.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct HoistMechanism {
    /// Hoist type / model name
    pub name: String,
    /// Lifting capacity
    pub capacity: f64,
    /// Operating duty group
    pub work_duty: HoistGroup,
    /// Rope reeving ratio / number of falls
    pub rope_reeving: f64,
    /// Lifting height
    pub lifting_height: f64,
    /// Lifting speed
    pub v_lifting: f64,
    /// Travelling speed
    pub v_travelling: f64,
    /// Rated supply voltage
    pub u: f64,
    /// Power supply frequency
    pub f: f64,
    /// Rated power
    pub p: f64,
    /// Rated current
    pub i: f64,
}
