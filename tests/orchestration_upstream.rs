use gfx_motion::{
    CompletionStatus as S,
    variants::{OrchestrationAction as A, OrchestrationRun, When},
};
include!("fixtures/orchestration.rs");
#[test]
fn actual_source_promise_joins_match_all_completion_orders() {
    for &(when, empty, count, steps) in CASES {
        let mut run = OrchestrationRun::new(match when {
            0 => When::Together,
            1 => When::BeforeChildren,
            _ => When::AfterChildren,
        });
        let mut started = 0_u32;
        let mut own = if empty { S::Complete } else { S::Pending };
        let mut children = vec![false; count];
        let mut children_started = false;
        let mut complete = false;
        for &(event, expected_started, expected_complete) in steps {
            if event == 0 && started & 1 != 0 {
                own = S::Complete;
            }
            if event > 0 && started & (1 << event) != 0 {
                children[event as usize - 1] = true;
            }
            loop {
                let child_status = if children_started && children.iter().all(|done| *done) {
                    S::Complete
                } else {
                    S::Pending
                };
                let actions = run.advance(own, child_status).collect::<Vec<_>>();
                if actions.is_empty() {
                    break;
                }
                for action in actions {
                    match action {
                        A::StartSelf => {
                            if !empty {
                                started |= 1;
                            }
                        }
                        A::StartChildren => {
                            children_started = true;
                            for index in 0..count {
                                started |= 1 << (index + 1);
                            }
                        }
                        A::Complete => complete = true,
                        A::Cancel => panic!("source never cancelled"),
                    }
                }
            }
            assert_eq!(
                (started, complete),
                (expected_started, expected_complete),
                "when={when} empty={empty} count={count} event={event}"
            );
        }
    }
}
