use sal_sync::services::entity::error::str_err::StrErr;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
///
/// Represents [load class types](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter01_loadClass.png)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoadClass {
    L1,
    L2,
    L3,
    L4,
}
//
//
impl FromStr for LoadClass {
    type Err = StrErr;
    ///
    /// Method translates from string into enuming structure LoadClass
    /// - 's' - value to translate
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "l1" => Ok(Self::L1),
            "l2" => Ok(Self::L2),
            "l3" => Ok(Self::L3),
            "l4" => Ok(Self::L4),
            _ => Err(format!("LoadClass.from_str | Invalid LoadClass: {}", s).into()),
        }
    }
}
//
//
impl Default for LoadClass {
    fn default() -> Self {
        LoadClass::L3
    }
}