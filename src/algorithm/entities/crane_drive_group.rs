use sal_sync::services::entity::error::str_err::StrErr;
use serde::{
    Deserialize, 
    Serialize
};
use std::str::FromStr;
///
/// Represents [mechanism work types](design/docs/algorithm_single_ginger_overhead_crane/part01_initialization/chapter01_initialData/chapter01_initialData.md)
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CraneDriveGroup {
    M1,
    M2,
    M3,
    M4,
    M5,
    M6,
    M7,
    M8,
}
//
//
impl FromStr for CraneDriveGroup {
    type Err = StrErr;
    ///
    /// Method translates from string into enuming structure CraneDriveGroup
    /// - 's' - value to translate
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "m1" => Ok(Self::M1),
            "m2" => Ok(Self::M2),
            "m3" => Ok(Self::M3),
            "m4" => Ok(Self::M4),
            "m5" => Ok(Self::M5),
            "m6" => Ok(Self::M6),
            "m7" => Ok(Self::M7),
            "m8" => Ok(Self::M8),
            _ => Err(format!(
                "CraneDriveGroup.from_str | Invalid CraneDriveGroup: {}",
                s
            )
            .into()),
        }
    }
}
//
//
impl ToString for CraneDriveGroup {
    ///
    /// Method translates from enuming structure `CraneDriveGroup` into string
    fn to_string(&self) -> String {
        match self {
            CraneDriveGroup::M1 => "M1".to_string(),
            CraneDriveGroup::M2 => "M2".to_string(),
            CraneDriveGroup::M3 => "M3".to_string(),
            CraneDriveGroup::M4 => "M4".to_string(),
            CraneDriveGroup::M5 => "M5".to_string(),
            CraneDriveGroup::M6 => "M6".to_string(),
            CraneDriveGroup::M7 => "M7".to_string(),
            CraneDriveGroup::M8 => "M8".to_string(),
        }
    }
}
//
//
impl Default for CraneDriveGroup {
    fn default() -> Self {
        CraneDriveGroup::M1
    }
}