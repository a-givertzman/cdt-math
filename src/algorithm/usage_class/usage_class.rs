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
        }, 
        entities::{
            self, 
            hoist::hoist_group::HoistGroup
        }, 
        initial_ctx::initial_ctx::InitialCtx, 
        usage_class::usage_class_ctx::UsageClassCtx,
    }, kernel::{
        dbgid::dbgid::DbgId, 
        eval::Eval, 
        types::eval_result::EvalResult
    },
};
///
/// Calculation step: [usage class](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter01_groupClass.png)
pub struct UsageClass {
    dbgid: DbgId,
    /// [UsageClassCtx] instance, where store value of usage class
    value: Option<UsageClassCtx>,
    /// [Context] instance, where store all info about initial data and each algorithm result's
    ctx: Box<dyn Eval<(), EvalResult> + Send>,
}
//
//
impl UsageClass {
    ///
    /// New instance [UsageClass]
    /// - 'ctx' - [Context] instance, where store all info about initial data and each algorithm result's
    pub fn new(ctx: impl Eval<(), EvalResult> + Send + 'static) -> Self {
        Self {
            dbgid: DbgId("UsageClass".to_string()),
            value: None,
            ctx: Box::new(ctx),
        }
    }
}
//
//
impl Eval<(), EvalResult> for UsageClass {
    ///
    /// Method make choice usage class, based on user [mechanism work types](design/docs/algorithm_single_ginger_overhead_crane/part01_initialization/chapter01_initialData/chapter01_initialData.md)
    /// [reference to usage class documentation](design/docs/algorithm_single_ginder_overhead_crane/part02_hoistMechanism/chapter01_groupClass.png)
    fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
        Box::pin(async {
            let result = self.ctx.eval(()).await;
            match result {
                CtxResult::Ok(ctx) => {
                    let initial = ContextRead::<InitialCtx>::read(&ctx);
                    let result = match initial.hoist_initial.group {
                        HoistGroup::M1 => { entities::usage_class::UsageClass::T0 },
                        HoistGroup::M2 => { entities::usage_class::UsageClass::T1 },
                        HoistGroup::M3 => { entities::usage_class::UsageClass::T2 },
                        HoistGroup::M4 => { entities::usage_class::UsageClass::T3 },
                        HoistGroup::M5 => { entities::usage_class::UsageClass::T4 },
                        HoistGroup::M6 => { entities::usage_class::UsageClass::T5 },
                        HoistGroup::M7 => { entities::usage_class::UsageClass::T6 },
                        HoistGroup::M8 => { entities::usage_class::UsageClass::T7 },
                        HoistGroup::M9 => { entities::usage_class::UsageClass::T8 },
                    };
                    let result = UsageClassCtx { result };
                    self.value = Some(result.clone());
                    ctx.write(result)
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
impl std::fmt::Debug for UsageClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsageClass")
            .field("dbgid", &self.dbgid)
            .field("value", &self.value)
            .finish()
    }
}
