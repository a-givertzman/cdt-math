use futures::future::BoxFuture;
use sal_sync::services::entity::error::str_err::StrErr;
use crate::{
    algorithm::{
        context::{
            context_access::{
                ContextRead, 
                ContextWrite
            }, 
            ctx_result::CtxResult
        }, entities::{
            hoist::hoist_group::HoistGroup, hoist_mechanism::HoistMechanism, hook::HookBlock,
        }, hoist_mechanism_filter::hoist_mechanism_filter_ctx::HoistMechanismFilterCtx, initial_ctx::initial_ctx::InitialCtx,
    }, kernel::{
        dbgid::dbgid::DbgId, 
        eval::Eval, 
        types::eval_result::EvalResult
    },
};
///
/// Calculation step: [filtering hoist mechanisms](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
pub struct HoistMechanismFilter {
    dbgid: DbgId,
    /// vector of [filtered hoist mechanisms](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter03_chooseHoist.md)
    value: Option<HoistMechanismFilterCtx>,
    /// [Context] instance, where store all info about initial data and each algorithm result's
    ctx: Box<dyn Eval<(), EvalResult> + Send>,
}
//
//
impl  HoistMechanismFilter {
    ///
    /// New instance [HoistMechanismFilter]
    /// - `ctx` - [Context]
    pub fn new(ctx: impl Eval<(), EvalResult> + Send + 'static) -> Self {
        Self {
            dbgid: DbgId("HoistMechanismFilter".to_string()),
            value: None,
            ctx: Box::new(ctx),
        }
    }
}
//
//
impl Eval<(), EvalResult> for HoistMechanismFilter {
    ///
    /// Method of filtering hook blocks by user loading capacity
    /// [reference to filtering documentation](design\docs\algorithm\part02\chapter_01_choose_hook.md)
    fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
        Box::pin(async {
            let result = self.ctx.eval(()).await;
            match result {
                CtxResult::Ok(ctx) => {
                    match self.value.clone() {
                        Some(hoist_mechanism_filter) => ctx.write(hoist_mechanism_filter),
                        None => {
                            let initial = ContextRead::<InitialCtx>::read(&ctx);
                            let user_loading_capacity = initial.hoist_initial.load.clone();
                            let user_mech_work_type = initial.hoist_initial.group.clone();
                            let user_lifting_height = initial.hoist_initial.lifting_height.clone();
                            let user_lifting_speed = initial.hoist_initial.vhmax.clone();
                            let user_travelling_speed = initial.trolley_initial.vhmax.clone();
                            let result: Vec<HoistMechanism> = initial
                                .hoist_mechanisms
                                .iter()
                                .cloned()
                                .filter(|hoist_mechanism| 
                                    hoist_mechanism.capacity >= user_loading_capacity &&
                                    hoist_mechanism.lifting_height >= user_lifting_height &&
                                    hoist_mechanism.v_lifting >= user_lifting_speed &&
                                    hoist_mechanism.v_travelling >= user_travelling_speed &&
                                    hoist_mechanism.work_duty >= user_mech_work_type
                                ).collect();
                            if result.is_empty() {
                                CtxResult::Err(StrErr(format!(
                                    "{}.eval | No available variants of hook for specified requirements",
                                    self.dbgid,
                                )))
                            } else {
                                let result = HoistMechanismFilterCtx { result };
                                self.value = Some(result.clone());
                                ctx.write(result)
                            }
                        }
                    }
                }
                CtxResult::Err(err) => CtxResult::Err(StrErr(format!(
                    "{}.eval | Read context error: {:?}",
                    self.dbgid, err
                ))),
                CtxResult::None => CtxResult::None,
            }
        })
    }
}
//
//
impl std::fmt::Debug for HoistMechanismFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HoistMechanismFilter")
            .field("dbgid", &self.dbgid)
            .field("value", &self.value)
            // .field("ctx", &self.ctx)
            .finish()
    }
}
