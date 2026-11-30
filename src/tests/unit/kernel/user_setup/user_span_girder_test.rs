#[cfg(test)]

mod user_span_girder {
    use std::{sync::Once, time::Duration};
    use testing::stuff::max_test_duration::TestDuration;
    use debugging::session::debug_session::{DebugSession, LogLevel, Backtrace};
    use crate::{
        algorithm::{
            context::{
                context::Context, 
                context_access::ContextRead, 
                ctx_result::CtxResult
            }, entities::span_girder::{RidePlatform, SpanGirder}, initial::Initial, initial_ctx::initial_ctx::InitialCtx, span_girder_filter::span_girder_filter_ctx::SpanGirderFilterCtx, 
        }, infrostructure::client::{
            choose_span_girder::ChooseSpanGirderQuery, query::Query
        }, kernel::{
            eval::Eval, mok_user_reply::mok_user_reply::MokUserReply, request::Request, sync::{
                link::Link, 
                switch::Switch
            }, user_setup::{
                user_span_girder::UserSpanGirder, user_span_girder_ctx::UserSpanGirderCtx
            }
        }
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
    fn init_each() -> () {}
    ///
    /// Testing 'eval'
    #[tokio::test(flavor = "multi_thread")]
    async fn eval() {
        DebugSession::init(LogLevel::Info, Backtrace::Short);
        init_once();
        init_each();
        log::debug!("");
        let dbg = "user_span_girder";
        log::debug!("\n{}", dbg);
        let test_duration = TestDuration::new(dbg, Duration::from_secs(1));
        test_duration.run().unwrap();
        let test_data = [
            (
                1,
                SpanGirder {
                    name: "G1".to_string(),
                    capacity: 5.0,
                    span_length: 16.5,
                    lifting_height: 12.0,
                    v_lifting: 8.0,
                    ride_platform: RidePlatform::Pharallel,
                }
            )
        ];
        let (switch, remote) = Switch::split(dbg);
        let switch_handle = switch.run().await.unwrap();
        let mut mok_user_reply = MokUserReply::new(dbg, remote);
        let mok_user_reply_handle = mok_user_reply.run().await.unwrap();
        for (step, target) in test_data {
            let result = UserSpanGirder::new(
                Request::new(
                        switch.link().await,
                        async |variants: SpanGirderFilterCtx, link: Link| {
                        let query = Query::ChooseUserSpanGirder(ChooseSpanGirderQuery::new(variants.result.clone()));
                        (link.req(query).await.expect("{}.req | Error to send request"), link)
                    },
                ),
            Initial::new(
                Context::new(
                        InitialCtx::default(),
                    ),
                ),
            )
            .eval(())
            .await;
            match result {
                CtxResult::Ok(result) => {
                    let result = ContextRead::<UserSpanGirderCtx>::read(&result)
                        .result
                        .clone();
                    assert!(
                        result == target,
                        "step {} \nresult: {:?}\ntarget: {:?}",
                        step,
                        result,
                        target
                    );
                }
                CtxResult::Err(err) => panic!("step {} \nerror: {:#?}", step, err),
                CtxResult::None => panic!("step {} \nerror: `UserHook` returns None", step),
            }
        }
        switch.exit();
        mok_user_reply.exit();
        mok_user_reply_handle.await.unwrap();
        switch_handle.join_all().await;
        test_duration.exit();
    }
}
