#[cfg(test)]
mod hoist_mechanism_filter {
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
                ctx_result::CtxResult,
            },
            entities::{
                hoist::hoist_group::HoistGroup,
                hoist_mechanism::HoistMechanism,
            },
            hoist_mechanism_filter::{
                hoist_mechanism_filter::HoistMechanismFilter,
                hoist_mechanism_filter_ctx::HoistMechanismFilterCtx,
            },
            initial_ctx::initial_ctx::InitialCtx,
        },
        kernel::{
            dbgid::dbgid::DbgId,
            eval::Eval,
            types::eval_result::EvalResult,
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
    /// Helper to create HoistMechanism with relevant filter fields
    fn make_hoist(
        name: &str,
        capacity: f64,
        work_duty: HoistGroup,
        lifting_height: f64,
        v_lifting: f64,
        v_travelling: f64,
    ) -> HoistMechanism {
        HoistMechanism {
            name: name.to_string(),
            capacity,
            work_duty,
            lifting_height,
            v_lifting,
            v_travelling,
            ..Default::default()
        }
    }
    ///
    /// Testing to 'eval()' method
    #[tokio::test(flavor = "multi_thread")]
    async fn eval() {
        DebugSession::init(LogLevel::Info, Backtrace::Short);
        init_once();
        init_each();
        let dbg = DbgId("hoist_mechanism_filter".into());
        log::debug!("\n{}", dbg);
        let test_duration = TestDuration::new(&dbg, Duration::from_secs(1));
        test_duration.run().unwrap();

        let h1 = make_hoist("H1", 5.0, HoistGroup::M3, 12.0, 8.0, 20.0);
        let h2 = make_hoist("H2", 10.0, HoistGroup::M5, 18.0, 10.0, 30.0);
        let h_low_cap = make_hoist("H_low_cap", 3.2, HoistGroup::M5, 18.0, 10.0, 30.0);
        let h_low_duty = make_hoist("H_low_duty", 10.0, HoistGroup::M2, 18.0, 10.0, 30.0);
        let h_low_height = make_hoist("H_low_height", 10.0, HoistGroup::M5, 6.0, 10.0, 30.0);
        let h_low_vlift = make_hoist("H_low_vlift", 10.0, HoistGroup::M5, 18.0, 4.0, 30.0);
        let h_low_vtrav = make_hoist("H_low_vtrav", 10.0, HoistGroup::M5, 18.0, 10.0, 15.0);

        let test_data: [(
            i32,
            f64,
            HoistGroup,
            f64,
            f64,
            f64,
            Vec<HoistMechanism>,
            CtxResult<Vec<HoistMechanism>, StrErr>,
        ); 7] = [
            // Step 1: Exact boundary match (>=) passes
            (
                1,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h1.clone()],
                CtxResult::Ok(vec![h1.clone()]),
            ),
            // Step 2: Filter out by capacity
            (
                2,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h_low_cap.clone(), h1.clone()],
                CtxResult::Ok(vec![h1.clone()]),
            ),
            // Step 3: Filter out by work_duty (M2 < M3)
            (
                3,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h_low_duty.clone(), h2.clone()],
                CtxResult::Ok(vec![h2.clone()]),
            ),
            // Step 4: Filter out by lifting_height
            (
                4,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h_low_height.clone(), h1.clone()],
                CtxResult::Ok(vec![h1.clone()]),
            ),
            // Step 5: Filter out by v_lifting and v_travelling
            (
                5,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h_low_vlift.clone(), h_low_vtrav.clone(), h2.clone()],
                CtxResult::Ok(vec![h2.clone()]),
            ),
            // Step 6: Multiple valid hoists returned (both exact and higher specs)
            (
                6,
                5.0,
                HoistGroup::M3,
                12.0,
                8.0,
                20.0,
                vec![h1.clone(), h2.clone(), h_low_cap.clone()],
                CtxResult::Ok(vec![h1.clone(), h2.clone()]),
            ),
            // Step 7: Empty result returns CtxResult::Err
            (
                7,
                20.0,
                HoistGroup::M8,
                30.0,
                16.0,
                40.0,
                vec![h1.clone(), h2.clone()],
                CtxResult::Err(StrErr::from("Empty")),
            ),
        ];

        for (step, load, group, lifting_height, vhmax_hoist, vhmax_trolley, data_hoists, target) in test_data {
            let mut initial = InitialCtx::default();
            initial.hoist_initial.load = load;
            initial.hoist_initial.group = group;
            initial.hoist_initial.lifting_height = lifting_height;
            initial.hoist_initial.vhmax = vhmax_hoist;
            initial.trolley_initial.vhmax = vhmax_trolley;
            initial.hoist_mechanisms = data_hoists;

            let ctx = MocEval {
                ctx: Context::new(initial),
            };
            let mut filter = HoistMechanismFilter::new(ctx);
            let result = filter.eval(()).await;

            match (&result, &target) {
                (CtxResult::Ok(result), CtxResult::Ok(target)) => {
                    let result = &ContextRead::<HoistMechanismFilterCtx>::read(result).result;
                    assert!(
                        result == target,
                        "step {} \nresult: {:?}\ntarget: {:?}",
                        step,
                        result,
                        target
                    );
                }
                (CtxResult::Err(_), CtxResult::Err(_)) => {}
                (CtxResult::None, CtxResult::None) => {}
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
            Box::pin(async { CtxResult::Ok(self.ctx.clone()) })
        }
    }
}
