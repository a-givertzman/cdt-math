//! # Hoist Mechanisms Filtering Module
//! 
//! This module is responsible for filtering hoist mechanisms based on predefined criteria.
//! It consists of two main components:
//! 
//! - `hoist_mechaism_filter_ctx`: Stores the filtered hoist mechanisms.
//! - `hoist_mechanism_filter`: Implements the filtering logic.
//! 
//! ## Usage
//! 
//! The filtering process selects hoist mechanisms that meet specific conditions related to static load capacity and outer diameter.
//! The results are stored in `BearingFilterCtx` and can be accessed within the algorithm's execution context.
//! 
//! For more details, refer to the design document:
//! [Filtering hoist mechanisms](design/docs/algorithm/part02/chapter_01_choose_hook.md)
//! 
//! ## Example
//! 
//! ```rust
//! use crate::algorithm::context::ctx_result::CtxResult;
//! use crate::kernel::eval::Eval;
//! use crate::algorithm::entities::hoist_mechanism::HoistMechanism;
//! use crate::algorithm::hoist_mechanism::HoistMechanismFilter;
//! 
//! let mut hoist_mechanism_filter = HoistMechanismFilter::new(previous_step);
//! let result = hoist_mechanism_filter.eval();
//! 
//! match result {
//!     CtxResult::Ok(ctx) => log::debug!("Filtered hoist mechanisms: {:?}", ctx),
//!     CtxResult::Err(err) => log::debug!("Error: {}", err),
//!     CtxResult::None => log::debug!("No hoist mechanisms matched the criteria."),
//! }
//! ```
//! 
//! ## Components
//! 
//! - `HoistMechanismFilterCtx`: Stores the list of filtered hoist mechanisms.
//! - `HoistMechanismFilter`: Implements the evaluation logic for filtering hoist mechanisms.
//! 
//! This module is a part of the crane design algorithm and is used to refine component selection.
pub mod hoist_mechanism_filter_ctx;
pub mod hoist_mechanism_filter;