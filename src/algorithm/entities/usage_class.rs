use sal_sync::services::entity::error::str_err::StrErr;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
///
/// Represents [usage class types](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter01_groupClass.png)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UsageClass {
    T0,
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
    T8,
    T9,

}
//
//
impl FromStr for UsageClass {
    type Err = StrErr;
    ///
    /// Method translates from string into enuming structure UsageClass
    /// - 's' - value to translate
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "t1" => Ok(Self::T1),
            "t2" => Ok(Self::T2),
            "t3" => Ok(Self::T3),
            "t4" => Ok(Self::T4),
            "t5" => Ok(Self::T5),
            "t6" => Ok(Self::T6),
            "t7" => Ok(Self::T7),
            "t8" => Ok(Self::T8),
            "t9" => Ok(Self::T9),
            _ => Err(format!("UsageClass.from_str | Invalid UsageClass: {}", s).into()),
        }
    }
}
//
//
impl Default for UsageClass {
    fn default() -> Self {
        UsageClass::T0
    }
}