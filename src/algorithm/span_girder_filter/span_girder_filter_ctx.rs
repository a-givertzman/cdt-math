use crate::algorithm::entities::span_girder::SpanGirder;
///
/// Calculation context store: [filtered bearings](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
#[derive(Debug, Clone, Default)]
pub struct SpanGirderFilterCtx {
    /// vector of [filtered bearings](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
    pub result: Vec<SpanGirder>,
}
