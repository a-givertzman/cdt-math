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
        hoist_mechanism_filter::hoist_mechanism_filter_ctx::HoistMechanismFilterCtx
    }, 
    infrostructure::client::choose_hoist_mechanism::ChooseHoistMechanismReply, 
    kernel::{
        dbgid::dbgid::DbgId, eval::Eval, 
        request::Request, 
        types::eval_result::EvalResult, 
        user_setup::user_hoist_mechanism_ctx::UserHoistMechanismCtx
    },
};
///
/// Represents user bearing and make request to user for choosing one
pub struct UserHoistMechanism {
    dbgid: DbgId,
    /// value of user hook
    value: Option<UserHoistMechanismCtx>,
    /// Event interface
    req: Request<HoistMechanismFilterCtx, ChooseHoistMechanismReply>,
    /// [Context] instance, where store all info about initial data and each algorithm result's
    ctx: Box<dyn Eval<(), EvalResult> + Send>,
}
//
//
impl UserHoistMechanism {
    ///
    /// New instance [UserHoistMechanism]
    /// - `ctx` - [Context]
    /// - `req` - [Request] for user
    pub fn new(req: Request<HoistMechanismFilterCtx, ChooseHoistMechanismReply>, ctx: impl Eval<(), EvalResult> + Send + 'static) -> Self {
        Self { 
            dbgid: DbgId("UserHoistMechanism".to_string()), 
            value: None,
            req,
            ctx: Box::new(ctx),
        }
    }
}
//
//
impl Eval<(), EvalResult> for UserHoistMechanism {
    fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
        Box::pin(async {
            let result = self.ctx.eval(()).await;
            match result {
                CtxResult::Ok(ctx) => {
                    let variants: &HoistMechanismFilterCtx = ctx.read();
                    let variants = variants.to_owned();
                    let reply = self.req.fetch(variants).await;
                    let result = UserHoistMechanismCtx { result: reply.answer };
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
impl std::fmt::Debug for UserHoistMechanism {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserHoistMechanism")
            .field("dbgid", &self.dbgid)
            .field("value", &self.value)
            .finish()
    }
}
