use serde::{Deserialize, Serialize};
use crate::algorithm::entities::hoist::hoist_group::HoistGroup;
///
/// Represents a [hoist mechanism](docs/catalogsPurchasedEquipment.xlsx) with technical specifications and load capacities.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct HoistMechanism {
    /// Hoist type / model name
    name: String,
    /// Lifting capacity
    capacity: f64,
    /// Operating duty group
    work_duty: HoistGroup,
    /// Rope reeving ratio / number of falls
    rope_reeving: f64,
    /// Lifting height
    lifting_height: f64,
    /// Lifting speed
    v_lifting: f64,
    /// Travelling speed
    v_travelling: f64,
    /// Rated supply voltage
    u: f64,
    /// Power supply frequency
    f: f64,
    /// Rated power
    p: f64,
    /// Rated current
    i: f64,
}
