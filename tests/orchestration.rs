use gfx_motion::{
    CompletionStatus as S, Error,
    variants::{ChildrenTiming, OrchestrationAction as A, OrchestrationRun, When},
};
#[test]
fn when_orders_actual_completion_instead_of_elapsed_time() {
    for when in [When::Together, When::BeforeChildren, When::AfterChildren] {
        let mut run = OrchestrationRun::new(when);
        let start = run.advance(S::Pending, S::Pending).collect::<Vec<_>>();
        assert_eq!(
            start,
            match when {
                When::Together => vec![A::StartSelf, A::StartChildren],
                When::BeforeChildren => vec![A::StartSelf],
                When::AfterChildren => vec![A::StartChildren],
            }
        );
        for _ in 0..10 {
            assert!(run.advance(S::Pending, S::Pending).next().is_none());
        }
        if when == When::BeforeChildren {
            assert_eq!(
                run.advance(S::Complete, S::Pending).collect::<Vec<_>>(),
                vec![A::StartChildren]
            );
        }
        if when == When::AfterChildren {
            assert_eq!(
                run.advance(S::Pending, S::Complete).collect::<Vec<_>>(),
                vec![A::StartSelf]
            );
        }
        assert_eq!(
            run.advance(S::Complete, S::Complete).collect::<Vec<_>>(),
            vec![A::Complete]
        );
        assert!(run.is_finished());
        assert!(run.advance(S::Complete, S::Complete).next().is_none());
    }
}
#[test]
fn cancelling_started_work_never_begins_its_dependents() {
    for when in [When::BeforeChildren, When::AfterChildren] {
        let mut run = OrchestrationRun::new(when);
        run.advance(S::Pending, S::Pending).for_each(drop);
        let (own, children) = if when == When::BeforeChildren {
            (S::Cancelled, S::Pending)
        } else {
            (S::Pending, S::Cancelled)
        };
        assert_eq!(
            run.advance(own, children).collect::<Vec<_>>(),
            vec![A::Cancel]
        );
        assert!(run.advance(S::Complete, S::Complete).next().is_none());
    }
}
#[test]
fn ordered_child_delay_keeps_signed_intervals_and_checks_overflow() {
    let timing = ChildrenTiming {
        delay: 20.0,
        stagger: 50.0,
        reverse: false,
    };
    assert_eq!(
        (0..3)
            .map(|i| timing.delay_for(i, 3).unwrap())
            .collect::<Vec<_>>(),
        vec![20.0, 70.0, 120.0]
    );
    let reverse = ChildrenTiming {
        reverse: true,
        ..timing
    };
    assert_eq!(reverse.delay_for(0, 3).unwrap(), 120.0);
    assert_eq!(
        ChildrenTiming {
            stagger: -10.0,
            ..timing
        }
        .delay_for(2, 3)
        .unwrap(),
        0.0
    );
    assert_eq!(timing.delay_for(0, 0), Err(Error::InvalidBounds));
    assert!(
        ChildrenTiming {
            stagger: f64::MAX,
            ..timing
        }
        .delay_for(2, 3)
        .is_err()
    );
}
