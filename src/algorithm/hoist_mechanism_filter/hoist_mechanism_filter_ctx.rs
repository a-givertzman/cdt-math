use crate::algorithm::entities::hoist_mechanism::HoistMechanism;
///
/// Calculation context store: [filtered hoist mechanisms](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
#[derive(Debug, Clone, Default)]
pub struct HoistMechanismFilterCtx {
    /// vector of [filtered hook blocks](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
    pub result: Vec<HoistMechanism>,
}
