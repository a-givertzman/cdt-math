use crate::infrostructure::client::choose_hoist_mechanism::ChooseHoistMechanismQuery;

use super::{
    change_hoisting_tackle::ChangeHoistingTackleQuery,
    choose_hoisting_rope::ChooseHoistingRopeQuery, 
    choose_user_bearing::ChooseUserBearingQuery,
    choose_user_hook::ChooseUserHookQuery,
    choose_span_girder::ChooseSpanGirderQuery,
};
use serde::{Deserialize, Serialize};
///
/// List of all possible requests in Client-Server interface
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Query {
    ///
    /// Request for choosing hook from filtered hooks
    ChooseUserHook(ChooseUserHookQuery),
    ///
    /// Request for choosing bearing from filtered bearings
    ChooseUserBearing(ChooseUserBearingQuery),
    ///
    /// Request for choosing hoisting rope
    ChooseHoistingRope(ChooseHoistingRopeQuery),
    ///
    /// Request for changing hoisting tackle
    ChangeHoistingTackle(ChangeHoistingTackleQuery),
    ///
    /// Request for choosing hoisting mechanism from filtered
    ChooseUserHoistMechanism(ChooseHoistMechanismQuery),
    ///
    /// Request for choosing span girder from filtered
    ChooseUserSpanGirder(ChooseSpanGirderQuery),
}
