#[cfg(test)]
mod span_girder_filter {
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
            entities::span_girder::{RidePlatform, SpanGirder},
            initial_ctx::initial_ctx::InitialCtx,
            span_girder_filter::{
                span_girder_filter::SpanGirderFilter,
                span_girder_filter_ctx::SpanGirderFilterCtx,
            },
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
    /// Helper to create SpanGirder with relevant filter fields
    fn make_girder(
        name: &str,
        capacity: f64,
        span_length: f64,
        lifting_height: f64,
        ride_platform: RidePlatform,
    ) -> SpanGirder {
        SpanGirder {
            name: name.to_string(),
            capacity,
            span_length,
            lifting_height,
            v_lifting: 8.0,
            ride_platform,
        }
    }
    ///
    /// Testing to 'eval()' method
    #[tokio::test(flavor = "multi_thread")]
    async fn eval() {
        DebugSession::init(LogLevel::Info, Backtrace::Short);
        init_once();
        init_each();
        let dbg = DbgId("span_girder_filter".into());
        log::debug!("\n{}", dbg);
        let test_duration = TestDuration::new(&dbg, Duration::from_secs(1));
        test_duration.run().unwrap();

        let g1 = make_girder("G1", 5.0, 16.5, 12.0, RidePlatform::Pharallel);
        let g2 = make_girder("G2", 10.0, 22.5, 18.0, RidePlatform::Pharallel);
        let g_inclined = make_girder("G_inclined", 5.0, 16.5, 12.0, RidePlatform::Inclined);
        let g_low_cap = make_girder("G_low_cap", 3.2, 22.5, 18.0, RidePlatform::Pharallel);
        let g_low_span = make_girder("G_low_span", 10.0, 10.5, 18.0, RidePlatform::Pharallel);
        let g_low_height = make_girder("G_low_height", 10.0, 22.5, 6.0, RidePlatform::Pharallel);

        let test_data: [(
            i32,
            f64,            // load
            f64,            // crane_span
            Option<f64>,    // max_height
            RidePlatform,   // ride_platform
            Vec<SpanGirder>,
            CtxResult<Vec<SpanGirder>, StrErr>,
        ); 8] = [
            // Step 1: Exact boundary match (>= and ==) passes
            (
                1,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g1.clone()],
                CtxResult::Ok(vec![g1.clone()]),
            ),
            // Step 2: Filter out by capacity
            (
                2,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g_low_cap.clone(), g1.clone()],
                CtxResult::Ok(vec![g1.clone()]),
            ),
            // Step 3: Filter out by span_length
            (
                3,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g_low_span.clone(), g2.clone()],
                CtxResult::Ok(vec![g2.clone()]),
            ),
            // Step 4: Filter out by lifting_height
            (
                4,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g_low_height.clone(), g1.clone()],
                CtxResult::Ok(vec![g1.clone()]),
            ),
            // Step 5: Filter out by ride_platform (Inclined != Pharallel)
            (
                5,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g_inclined.clone(), g1.clone()],
                CtxResult::Ok(vec![g1.clone()]),
            ),
            // Step 6: Filter by Inclined ride_platform and None max_height (defaults to 0.0)
            (
                6,
                5.0,
                16.5,
                None,
                RidePlatform::Inclined,
                vec![g1.clone(), g_inclined.clone()],
                CtxResult::Ok(vec![g_inclined.clone()]),
            ),
            // Step 7: Multiple valid girders returned (both exact and higher specs)
            (
                7,
                5.0,
                16.5,
                Some(12.0),
                RidePlatform::Pharallel,
                vec![g1.clone(), g2.clone(), g_low_cap.clone(), g_inclined.clone()],
                CtxResult::Ok(vec![g1.clone(), g2.clone()]),
            ),
            // Step 8: Empty result returns CtxResult::Err
            (
                8,
                20.0,
                30.0,
                Some(25.0),
                RidePlatform::Pharallel,
                vec![g1.clone(), g2.clone(), g_inclined.clone()],
                CtxResult::Err(StrErr::from("Empty")),
            ),
        ];

        for (step, load, crane_span, max_height, ride_platform, data_girders, target) in test_data {
            let mut initial = InitialCtx::default();
            initial.hoist_initial.load = load;
            initial.overall_crane_initial.crane_span = crane_span;
            initial
                .overall_crane_initial
                .maximum_vertical_distance_from_the_crane_rail_to_the_top_of_the_crane = max_height;
            initial.overall_crane_initial.ride_flatform = ride_platform;
            initial.span_girders = data_girders;

            let ctx = MocEval {
                ctx: Context::new(initial),
            };
            let mut filter = SpanGirderFilter::new(ctx);
            let result = filter.eval(()).await;

            match (&result, &target) {
                (CtxResult::Ok(result), CtxResult::Ok(target)) => {
                    let result = &ContextRead::<SpanGirderFilterCtx>::read(result).result;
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
