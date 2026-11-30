use serde::{Deserialize, Serialize};
///
/// 
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RidePlatform {
    Pharallel,
    Inclined
}
//
//
impl Default for RidePlatform {
    fn default() -> Self {
        RidePlatform::Pharallel
    }
}
///
/// Represents a [span girder](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md) with technical specifications and load capacities.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct SpanGirder {
    pub name: String,
    pub capacity: f64,
    pub span_length: f64,
    pub lifting_height: f64,
    pub v_lifting: f64,
    pub ride_platform: RidePlatform,
}
