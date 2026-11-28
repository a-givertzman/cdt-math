use sal_sync::services::entity::error::str_err::StrErr;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
///
/// Represents [loading combination types](design/docs/algorithm/part02/chapter_01_choose_hook.md)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoadingCombination {
    A1,
    B1,
    C1,
}
//
//
impl FromStr for LoadingCombination {
    type Err = StrErr;
    ///
    /// Method translates from string into enuming structure LoadingCombination
    /// - 's' - value to translate
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "a1" => Ok(Self::A1),
            "b1" => Ok(Self::B1),
            "c1" => Ok(Self::C1),
            _ => Err(format!(
                "LoadingCombination.from_str | Invalid LoadingCombination: {}",
                s
            )
            .into()),
        }
    }
}
//
//
impl Default for LoadingCombination {
    fn default() -> Self {
        LoadingCombination::A1
    }
}
