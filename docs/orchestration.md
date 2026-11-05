# Variant orchestration

`OrchestrationRun` ports the promise ordering in pinned Motion `animateVariant`. The native host
supplies accepted `CompletionStatus` values for self and child joins. `When::Together` starts both;
`BeforeChildren` waits for self, and `AfterChildren` waits for every child. Empty joins complete
immediately. Started cancellation cancels the run without starting dependents. Pausing or an
infinite driver keeps a join pending and introduces no clock or spring-duration estimate.

A `CompletionToken` identifies one accepted driver run. Completion is published after all graph
and host outputs commit, before the callback. A rejected output leaves the token pending for retry.
Pause/resume and redundant play retain it. Retarget, jump, stop/cancel and actual retirement invalidate
unfinished work; a completed token stays complete even after replay or retirement. Replay receives
a fresh token. Jump prepares a dormant run and rearms completion for a subsequent play.

`ChildrenTiming` supplies signed millisecond delay/stagger values in document order, with optional
reverse ordering. `Transition::with_inherited_delay` supplies a default; an authored `.delay(0.0)`
explicitly overrides it. For sequential `when`, upstream starts the second side without forwarding
the parent's inherited delay. Together forwards that delay to the child timing calculation.

`tools/orchestration-reference.mjs` executes the unmodified pinned source using controlled value
completion promises. The 240 snapshots cover all three orders, empty parents, 0/1/3 children,
forward/reverse completion order and repeated completion. Native tests additionally cover initial
state, deferred function resolution, priority, cancellation and failed-start retry.

`Inertia::with_resolved_target` lets a native host resolve a captured target modifier once when
an axis is released. It uses the same validation and friction/bounce construction as the ordinary
modifier path, without retaining a host callback in the generator. Native configuration probing
must not call that modifier.


Native mount state follows `makeUseVisualState`: omitted initial keeps current native values;
explicit initial applies its values/labels; `MotionProps::initially_target` represents initial=false.
A controlling child starts a whole variant scope, including initial state. The native regression
matrix contains 48 snapshots from the unmodified React visual-state hook using the real React
server renderer. `tools/initial-state-reference.mjs` takes a React package prefix as its fifth
argument (after the output file); it does not modify the upstream source or add Rust dependencies.


Initial values also precede animate function resolution. Native planning exposes the locally
prepared initial snapshot to `VariantInputs.current` while preserving the live accepted controller
until the entire target transaction validates. Thus initial x=10 and a resolver returning
current.x+100 targets110, not100. The regression first observed0 instead of10 in resolver inputs.
