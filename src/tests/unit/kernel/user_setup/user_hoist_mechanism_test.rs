#[cfg(test)]

mod user_hoist_mechanism {
    use std::{sync::Once, time::Duration};
    use testing::stuff::max_test_duration::TestDuration;
    use debugging::session::debug_session::{DebugSession, LogLevel, Backtrace};
    use crate::{
        algorithm::{
            context::{
                context::Context, 
                context_access::ContextRead, 
                ctx_result::CtxResult
            }, 
            entities::{
                hoist::hoist_group::HoistGroup, 
                hoist_mechanism::HoistMechanism
            }, 
            hoist_mechanism_filter::hoist_mechanism_filter_ctx::HoistMechanismFilterCtx, 
            initial::Initial, 
            initial_ctx::initial_ctx::InitialCtx, 
        }, infrostructure::client::{
            choose_hoist_mechanism::ChooseHoistMechanismQuery, 
            query::Query
        }, kernel::{
            eval::Eval, mok_user_reply::mok_user_reply::MokUserReply, request::Request, sync::{
                link::Link, 
                switch::Switch
            }, user_setup::{
                user_hoist_mechanism::UserHoistMechanism, 
                user_hoist_mechanism_ctx::UserHoistMechanismCtx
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
        let dbg = "user_hoist_mechanism";
        log::debug!("\n{}", dbg);
        let test_duration = TestDuration::new(dbg, Duration::from_secs(1));
        test_duration.run().unwrap();
        let test_data = [
            (
                1,
                HoistMechanism { 
                    name: "H1".to_string(), 
                    capacity: 5.0, 
                    work_duty: HoistGroup::M3, 
                    rope_reeving: 12.0, 
                    lifting_height: 8.0, 
                    v_lifting: 2.0, 
                    ..Default::default()
                }
            )
        ];
        let (switch, remote) = Switch::split(dbg);
        let switch_handle = switch.run().await.unwrap();
        let mut mok_user_reply = MokUserReply::new(dbg, remote);
        let mok_user_reply_handle = mok_user_reply.run().await.unwrap();
        for (step, target) in test_data {
            let result = UserHoistMechanism::new(
                Request::new(
                        switch.link().await,
                        async |variants: HoistMechanismFilterCtx, link: Link| {
                        let query = Query::ChooseUserHoistMechanism(ChooseHoistMechanismQuery::new(variants.result.clone()));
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
                    let result = ContextRead::<UserHoistMechanismCtx>::read(&result)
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
