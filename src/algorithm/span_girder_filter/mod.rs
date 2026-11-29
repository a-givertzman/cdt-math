//! # SpanGirder Filtering Module
//! 
//! This module is responsible for filtering span girder based on predefined criteria.
//! It consists of two main components:
//! 
//! - `bearing_filter_ctx`: Stores the filtered span girder.
//! - `bearing_filter`: Implements the filtering logic.
//! 
//! ## Usage
//! 
//! The filtering process selects span girder that meet specific conditions related to static load capacity and outer diameter.
//! The results are stored in `BearingFilterCtx` and can be accessed within the algorithm's execution context.
//! 
//! For more details, refer to the design document:
//! [Filtering span girder](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
//! 
//! ## Example
//! 
//! ```rust
//! use crate::algorithm::context::ctx_result::CtxResult;
//! use crate::kernel::eval::Eval;
//! use crate::algorithm::entities::span_girder::SpanGirder;
//! use crate::algorithm::span_girder_filter::SpanGirderFilter;
//! 
//! let mut span_girder_filter = SpanGirderFilter::new(previous_step);
//! let result = span_girder_filter.eval();
//! 
//! match result {
//!     CtxResult::Ok(ctx) => log::debug!("Filtered span_girders: {:?}", ctx),
//!     CtxResult::Err(err) => log::debug!("Error: {}", err),
//!     CtxResult::None => log::debug!("No span_girders matched the criteria."),
//! }
//! ```
//! 
//! ## Components
//! 
//! - `SpanGirderFilterCtx`: Stores the list of filtered span_girders.
//! - `SpanGirderFilter`: Implements the evaluation logic for filtering span_girders.
//! 
//! This module is a part of the crane design algorithm and is used to refine component selection.
pub mod span_girder_filter_ctx;
pub mod span_girder_filter;