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
        }, span_girder_filter::span_girder_filter_ctx::SpanGirderFilterCtx
    }, infrostructure::client::choose_span_girder::ChooseSpanGirderReply, kernel::{
        dbgid::dbgid::DbgId, eval::Eval, request::Request, types::eval_result::EvalResult, user_setup::user_span_girder_ctx::UserSpanGirderCtx
    },
};
///
/// Represents user span girder and make request to user for choosing one
pub struct UserSpanGirder {
    dbgid: DbgId,
    /// value of user span girder
    value: Option<UserSpanGirderCtx>,
    /// Event interface
    req: Request<SpanGirderFilterCtx, ChooseSpanGirderReply>,
    /// [Context] instance, where store all info about initial data and each algorithm result's
    ctx: Box<dyn Eval<(), EvalResult> + Send>,
}
//
//
impl UserSpanGirder {
    ///
    /// New instance [UserHook]
    /// - `ctx` - [Context]
    /// - `req` - [Request] for user
    pub fn new(req: Request<SpanGirderFilterCtx, ChooseSpanGirderReply>, ctx: impl Eval<(), EvalResult> + Send + 'static) -> Self{
        Self { 
            dbgid: DbgId("UserSpanGirder".to_string()), 
            value: None,
            req: req,
            ctx: Box::new(ctx),
        }
    }
}
//
//
impl Eval<(), EvalResult> for UserSpanGirder {
    fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
        Box::pin(async {
            let result = self.ctx.eval(()).await;
            match result {
                CtxResult::Ok(ctx) => {
                    let variants: &SpanGirderFilterCtx = ctx.read();
                    let reply = self.req.fetch(variants.to_owned()).await;
                    let result = UserSpanGirderCtx { result: reply.choosen };
                    self.value = Some(result.clone());
                    ctx.write(result)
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
impl std::fmt::Debug for UserSpanGirder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserSpanGirder")
            .field("dbgid", &self.dbgid)
            .field("value", &self.value)
            // .field("ctx", &self.ctx)
            .finish()
    }
}