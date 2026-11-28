//! # Module of choice usage class
//!
//! This module constist method of choosing usage class
//! and their processing in the system.
//! [reference to choice documentation](design\docs\algorithm_single_ginger_overhead_crane\part02_hoistMechanism\chapter01_groupClass.png)
//! It includes:
//! - choosing method of usage class (`usage_class`)
//!
//! ## Example of using
//! ```rust
//! use crate::algorithm::usage_class::usage_class::UsageClass
//! use crate::kernel::initial_data::initial_data::InitialData;
//! let path = "..."
//! let usage_class = UsageClass::new(Arc::new(
//!                                 RwLock::new(
//!                                     Context::new(
//!                                     InitialCtx::new(&mut Storage::new(path,)).unwrap())).clone()).eval()
//! println!("UsageClass: {}", total);
//! ```
pub mod usage_class_ctx;
pub mod usage_class;