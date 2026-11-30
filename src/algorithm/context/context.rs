use crate::{
    algorithm::{
        bearing_filter::bearing_filter_ctx::BearingFilterCtx, dynamic_coefficient::dynamic_coefficient_ctx::DynamicCoefficientCtx, hoist_mechanism_filter::hoist_mechanism_filter_ctx::HoistMechanismFilterCtx, hoist_rope_filter::hoist_rope_filter_ctx::HoistRopeFilterCtx, hoisting_tackle::hoisting_tackle_ctx::HoistingTackleCtx, hoisting_tackle_effiency_coefficient::hoist_tackle_eff_coeff_ctx::HoistTackleEffCoeffCtx, hoisting_tackle_multiplicity::hoist_tackle_multi_ctx::HoistTackleMultiCtx, hook_filter::hook_filter_ctx::HookBlockFilterCtx, initial_ctx::initial_ctx::InitialCtx, lifting_speed::lifting_speed_ctx::LiftingSpeedCtx, load_hand_device_mass::load_hand_device_mass_ctx::LoadHandDeviceMassCtx, maximum_force::max_force_ctx::MaxForceCtx, min_break_force::min_break_force_ctx::MinBreakForceCtx, rope_count::rope_count_ctx::RopeCountCtx, rope_effort::rope_effort_ctx::RopeEffortCtx, rope_safety_factor::safety_factor_ctx::SafetyFactorCtx, select_betta_phi::select_betta_phi_ctx::SelectBetPhiCtx, span_girder_filter::span_girder_filter_ctx::SpanGirderFilterCtx, usage_class::usage_class_ctx::UsageClassCtx
    }, kernel::user_setup::{
        user_bearing_ctx::UserBearingCtx, user_hoist_mechanism_ctx::UserHoistMechanismCtx, user_hoist_rope_ctx::UserHoistRopeCtx, user_hook_ctx::UserHookCtx, user_span_girder_ctx::UserSpanGirderCtx
    },
};
use super::testing_ctx::TestingCtx;
///
/// # Calculation context
/// - Provides read/write access to initial
/// - R/W access to the isoleted data of each step of computations
#[derive(Debug, Clone)]
pub struct Context {
    /// where store [initial data](design\docs\algorithm\part01\initial_data.md)
    pub(super) initial: InitialCtx,
    /// result of calculation [steady-state-lifting-speed](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) lifting_speed: LiftingSpeedCtx,
    /// result of calculation [ϕ2(phi) and β2(betta) coefficients](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) select_bet_phi: SelectBetPhiCtx,
    /// result of calculation [dynamic coefficient](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) dynamic_coefficient: DynamicCoefficientCtx,
    /// result of [filtering hooks](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) hook_block_filter: HookBlockFilterCtx,
    /// user [crane hook](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) user_hook: UserHookCtx,
    /// result of [filtering bearings](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) bearing_filter: BearingFilterCtx,
    /// user [bearing hook](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) user_bearing: UserBearingCtx,
    /// result of calculation [total mass and net weight](design\docs\algorithm\part02\chapter_02_choose_another_load_handing_device.md)
    pub(super) load_device_mass: LoadHandDeviceMassCtx,
    /// result of calculation [rope effort](design\docs\algorithm\part02\chapter_03_choose_hoisting_tackle.md)
    pub(super) rope_effort: RopeEffortCtx,
    /// result of calculation [rope count](design\docs\algorithm\part02\chapter_03_choose_hoisting_tackle.md)
    pub(super) rope_count: RopeCountCtx,
    /// result of calculation [hoisting tackle](design\docs\algorithm\part02\chapter_03_choose_hoisting_tackle.md)
    pub(super) hoisting_tackle: HoistingTackleCtx,
    /// result of calculation [hoisting tackle multiplicity](design\docs\algorithm\part02\chapter_03_choose_hoisting_tackle.md)
    pub(super) hoist_tackle_multi: HoistTackleMultiCtx,
    /// result of calculation [hoisting tackle effiency coefficient](design\docs\algorithm\part02\chapter_04_choose_hoist_rope.md)
    pub(super) hoist_tackle_eff_coeff: HoistTackleEffCoeffCtx,
    /// result of calculation [maximum force in hoisting rope](design\docs\algorithm\part02\chapter_04_choose_hoist_rope.md)
    pub(super) max_force: MaxForceCtx,
    /// result of calculation [rope safety factor](design\docs\algorithm\part02\chapter_04_choose_hoist_rope.md)
    pub(super) safety_factor: SafetyFactorCtx,
    /// result of calculation [minimum required breaking force in rope](design\docs\algorithm\part02\chapter_04_choose_hoist_rope.md)
    pub(super) min_break_force: MinBreakForceCtx,
    /// result of [filtering hoisting ropes](design/docs/algorithm/part02/chapter_01_choose_hook.md)
    pub(super) hoist_rope_filter: HoistRopeFilterCtx,
    /// user [hoisting rope](design\docs\algorithm\part02\chapter_04_choose_hoist_rope.md)
    pub(super) user_hoist_rope: UserHoistRopeCtx,
    /// resulf of [usage class](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter01_groupClass.png)
    pub(super) usage_class: UsageClassCtx,
    /// result of [filtering hoist mechanisms](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
    pub(super) hoist_mechanism_filter: HoistMechanismFilterCtx,
    /// user [hoisting mechanism](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
    pub(super) user_hoist_mechanism: UserHoistMechanismCtx,
    /// result of [filtering span girders](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part01_initialization/chapter01_initialData/chapter01_initialData.md)
    pub(super) span_girder_filter: SpanGirderFilterCtx,
    /// user [span girder](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
    pub(super) user_span_girder: UserSpanGirderCtx,
    ///
    /// Uset for testing only
    #[allow(dead_code)]
    pub testing: Option<TestingCtx>,
}
//
//
impl Context {
    ///
    /// New instance [Context]
    /// - 'initial' - [InitialCtx] instance, where store initial data
    pub fn new(initial: InitialCtx) -> Self {
        Self {
            initial,
            lifting_speed: LiftingSpeedCtx::default(),
            select_bet_phi: SelectBetPhiCtx::default(),
            dynamic_coefficient: DynamicCoefficientCtx::default(),
            hook_block_filter: HookBlockFilterCtx::default(),
            user_hook: UserHookCtx::default(),
            bearing_filter: BearingFilterCtx::default(),
            user_bearing: UserBearingCtx::default(),
            load_device_mass: LoadHandDeviceMassCtx::default(),
            rope_effort: RopeEffortCtx::default(),
            rope_count: RopeCountCtx::default(),
            hoisting_tackle: HoistingTackleCtx::default(),
            hoist_tackle_multi: HoistTackleMultiCtx::default(),
            hoist_tackle_eff_coeff: HoistTackleEffCoeffCtx::default(),
            max_force: MaxForceCtx::default(),
            safety_factor: SafetyFactorCtx::default(),
            min_break_force: MinBreakForceCtx::default(),
            hoist_rope_filter: HoistRopeFilterCtx::default(),
            user_hoist_rope: UserHoistRopeCtx::default(),
            usage_class: UsageClassCtx::default(),
            hoist_mechanism_filter: HoistMechanismFilterCtx::default(),
            user_hoist_mechanism: UserHoistMechanismCtx::default(),
            span_girder_filter: SpanGirderFilterCtx::default(),
            user_span_girder: UserSpanGirderCtx::default(),
            testing: None,
        }
    }
}
    