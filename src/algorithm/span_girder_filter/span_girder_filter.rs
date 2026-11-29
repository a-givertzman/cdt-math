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
        entities::span_girder::SpanGirder, 
        initial_ctx::initial_ctx::InitialCtx, 
        span_girder_filter::span_girder_filter_ctx::SpanGirderFilterCtx
    }, 
    kernel::{
        dbgid::dbgid::DbgId, 
        eval::Eval, 
        types::eval_result::EvalResult
    }
};
///
/// Calculation step: [filtering span girder](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
pub struct SpanGirderFilter {
    dbgid: DbgId,
    /// vector of [filtered bearings](https://github.com/a-givertzman/cdt-math/blob/Docs-metal-construction/design/docs/algorithm_single_ginder_overhead_crane/part03_metal_construction/chapter01_span_girder.md)
    value: Option<SpanGirderFilterCtx>,
    /// [Context] instance, where store all info about initial data and each algorithm result's
    ctx: Box<dyn Eval<(), EvalResult> + Send>,
}
//
//
impl  SpanGirderFilter {
    ///
    /// New instance [SpanGirderFilter]
    /// - `ctx` - [Context]
    pub fn new(ctx: impl Eval<(), EvalResult> + Send + 'static) -> Self {
        Self {
            dbgid: DbgId("SpanGirderFilter".to_string()),
            value: None,
            ctx: Box::new(ctx),
        }
    }
}
//
//
impl  Eval<(), EvalResult> for SpanGirderFilter {
    fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
        Box::pin(async move {
            let result = self.ctx.eval(()).await;
            match result {
                CtxResult::Ok(ctx) => {
                    let initial = ContextRead::<InitialCtx>::read(&ctx);
                    let user_loading_capacity = initial.hoist_initial.load.clone(); 
                    let user_crane_span = initial.overall_crane_initial.crane_span.clone(); 
                    let user_max_height = initial.overall_crane_initial.maximum_vertical_distance_from_the_crane_rail_to_the_top_of_the_crane.unwrap_or(0.0); 
                    let user_span_girder_ride_platform = initial.overall_crane_initial.ride_flatform.clone();
                    let result: Vec<SpanGirder> = initial
                    .span_girders
                    .iter()
                    .cloned()
                    .filter(|span_girder| {
                        span_girder.capacity >= user_loading_capacity &&
                        span_girder.span_length >= user_crane_span &&
                        span_girder.lifting_height >= user_max_height &&
                        span_girder.ride_platform == user_span_girder_ride_platform
                    })
                    .collect();
                    if result.is_empty() {
                        CtxResult::Err(StrErr(format!(
                            "{}.eval | No available variants of span girder for specified requirements",
                            self.dbgid,
                        )))
                    } else {
                        let result = SpanGirderFilterCtx { result };
                        self.value = Some(result.clone());
                        ctx.write(result)
                    }
                },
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
impl std::fmt::Debug for SpanGirderFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpanGirderFilter")
            .field("dbgid", &self.dbgid)
            .field("value", &self.value)
            // .field("ctx", &self.ctx)
            .finish()
    }
}
