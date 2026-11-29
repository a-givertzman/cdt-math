use crate::algorithm::entities::hoist_mechanism::HoistMechanism;
///
/// Calculation context store: [user hoisting mechanism](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
#[derive(Debug, Clone, Default)]
pub struct UserHoistMechanismCtx {
    /// value of [user hoisting mechanism](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
    pub result: HoistMechanism,
}
