use crate::
    algorithm::entities::usage_class::UsageClass
;
///
/// Calculation context store: [usage class](design\docs\algorithm_single_ginger_overhead_crane\part02_hoistMechanism\chapter01_groupClass.png)
#[derive(Debug, Clone, Default)]
pub struct UsageClassCtx {
    /// value of [usage class](design\docs\algorithm_single_ginger_overhead_crane\part02_hoistMechanism\chapter01_groupClass.png)
    pub result: UsageClass,
}