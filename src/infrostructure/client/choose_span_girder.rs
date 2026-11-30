use serde::{Deserialize, Serialize};
use crate::algorithm::entities::span_girder::SpanGirder;
///
/// User request | Asks user for choose [SpanGirder] from filtered
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChooseSpanGirderQuery {
    /// vector of span girder filtered by user characteristics
    pub variants: Vec<SpanGirder>,
}
//
//
impl ChooseSpanGirderQuery {
    ///
    /// New instance [ChooseSpanGirderQuery]
    pub fn new(variants: Vec<SpanGirder>) -> Self {
        Self {
            variants,
        }
    }
}
///
/// Reply to [ChooseSpanGirderQuery]
#[derive(Debug, Serialize, Deserialize)]
pub struct ChooseSpanGirderReply {
    pub choosen: SpanGirder,
}
//
//
impl ChooseSpanGirderReply {
    ///
    /// New instance [ChooseSpanGirderReply]
    pub fn new(choosen: SpanGirder) -> Self {
        Self { 
            choosen: choosen
        }
    }
}
