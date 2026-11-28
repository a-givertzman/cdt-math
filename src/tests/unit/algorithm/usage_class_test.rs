#[cfg(test)]

mod usage_class {
    use debugging::session::debug_session::{Backtrace, DebugSession, LogLevel};
    use futures::future::BoxFuture;
    use sal_sync::services::entity::error::str_err::StrErr;
    use std::{
        sync::Once,
        time::Duration,
    };
    use testing::stuff::max_test_duration::TestDuration;
    use crate::{
        algorithm::{
            context::{
                context::Context, 
                context_access::ContextRead, 
                ctx_result::CtxResult
            }, 
            entities::self, 
            initial_ctx::initial_ctx::InitialCtx, 
            usage_class::{
                usage_class::UsageClass, 
                usage_class_ctx::UsageClassCtx
            },
        }, 
        kernel::{
            dbgid::dbgid::DbgId, 
            eval::Eval, 
            types::eval_result::EvalResult
        },
    };
    ///
    ///
    static INIT: Once = Once::new();
    ///
    /// once called initialisation
    fn init_once() {
        INIT.call_once(|| {
            // implement your initialisation code to be called only once for current test file
        })
    }
    ///
    /// returns:
    ///  - ...
    fn init_each() {}
    ///
    /// Testing to 'eval()' method
    #[tokio::test(flavor = "multi_thread")]
    async fn eval() {
        DebugSession::init(LogLevel::Info, Backtrace::Short);
        init_once();
        init_each();
        let dbg = DbgId("usage_class".into());
        log::debug!("\n{}", dbg);
        let test_duration = TestDuration::new(&dbg, Duration::from_secs(1));
        test_duration.run().unwrap();
        let test_data: [(i32, entities::hoist::hoist_group::HoistGroup, CtxResult<entities::usage_class::UsageClass, StrErr>); 3] = [
            (
                1,
                entities::hoist::hoist_group::HoistGroup::M1,
                CtxResult::Ok(entities::usage_class::UsageClass::T0),
            ),
            (
                2,
                entities::hoist::hoist_group::HoistGroup::M2,
                CtxResult::Ok(entities::usage_class::UsageClass::T1),
            ),
            (
                3,
                entities::hoist::hoist_group::HoistGroup::M3,
                CtxResult::Ok(entities::usage_class::UsageClass::T2),

            ),
        ];
        for (step, hoist_group, target) in test_data {
            let mut initial = InitialCtx::default();
            initial.hoist_initial.group = hoist_group; 
            let ctx = MocEval {
                ctx: Context::new(initial),
            };
            let mut usage_class = UsageClass::new(ctx);
            let result = usage_class.eval(()).await;
            match (&result, &target) {
                (CtxResult::Ok(result), CtxResult::Ok(target)) => {
                    let result = &ContextRead::<UsageClassCtx>::read(result)
                        .result;
                    assert!(
                        result == target,
                        "step {} \nresult: {:?}\ntarget: {:?}",
                        step,
                        result,
                        target
                    );
                }
                (CtxResult::Err(_), CtxResult::Err(_)) => {},
                (CtxResult::None, CtxResult::None) => {},
                _ => panic!("step {} \nresult: {:?}\ntarget: {:?}", step, result, target),
            }
        }
        test_duration.exit();
    }
    ///
    ///
    #[derive(Debug)]
    struct MocEval {
        pub ctx: Context,
    }
    //
    //
    impl Eval<(), EvalResult> for MocEval {
        fn eval(&mut self, _: ()) -> BoxFuture<'_, EvalResult> {
            Box::pin(async {
                CtxResult::Ok(self.ctx.clone())
            })
        }
    }
}
