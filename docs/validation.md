# Validation record — Windows, 2026-11-05

All tests below run in release mode. These are observed results, not full Motion export or
cross-backend certification. The port revision is `3a1eeca4692d5a01db86f70f6647af60816ec846`.

| Area | Command / observed result |
| --- | --- |
| Independent crate | 122 release unit/integration tests, 2 runnable documentation examples and 1 removed-easing compile-fail contract; 1 native-adapter example intentionally ignored |
| Pinned source comparison | 580 generator + 90 easing + 63 interpolation-range + 27 raw RGBA + 170 complex-value + 158 gesture + 313 scroll + 748 sequence + 385 keyboard-press + 591 projection/shared-layout + 280 SVG attributes + 736 defaults + 2835 stagger samples = 6976, executed from unmodified pinned TypeScript source |
| Pure-crate quality | `cargo fmt --check` and `cargo clippy --release --all-targets -- -D warnings` passed |
| Independent packaging | `cargo package --allow-dirty --no-verify` produced the standalone crate; no Rust/UI/OS dependencies |
| Native Core | `cargo test --release -p gfx_ui --features dx12`: 1439 library tests passed, 1 existing ignored; integration/documentation tests passed, including both removed-module compile-fail contracts |
| Native application | `cargo test --release -p td_components -p td`: all three suites passed (17, 1761 and 88 tests) |
| Host/application quality | `cargo fmt --check` and `cargo clippy --release --all-targets` passed on the affected packages; host warnings described below remain |
| Existing component library | `cargo test --release -p gfx_components --features gfx_components/dx12 --lib`: 1388 passed, 5 failed, 2 existing ignored; the same five failures reproduce on the baseline below |

Native acceptance creates a real DX12 window/device. Motion GPU readback compares immediate and
retained output and expected opacity at 0/25/50/75/100ms, at 1x/1.25x/2x DPI, for ordinary rendering,
nested drag previews and a wrapper used as the preview root (45 combinations). Actual native hit
geometry is checked at each sampled position. Owner removal leaves no running Motion work.
The root-preview regression first failed with fully opaque red at 25ms before its dispatch fix.

The opacity integration also pins published Core `afb0c35829ab23f19416a9b568af40c612235b04`
and Tileink `7660d7a6c900b8bcd1668e92f274acda7fea63ff`. Motion now uses unclipped `OpacityGroup`
with alpha-only retained revisions. Another 15 frames (three DPIs, five sampled times) render
`Motion<Content>` with a 4x4 half-alpha Rect and overlapping overflowing red/blue children. The
actual GPU output must apply nested group alpha once, preserve visible overflow, match immediate
rendering and retain the original 4x4 semantic bounds. Before this integration the first frame
failed with black pixels where the red child should be visible. The native baseline removed seven
obsolete layout-mask bounds tests; the observed library count reflects that upstream cleanup.

Another 15 Presence exit frames use the same time/DPI matrix. A real retained subtree keeps
painting after logical close while hit and semantic traversal exclude it; terminal frames remove
its native node and scope. Paused exits initially unmounted early; the regression now requires the
last accepted terminal sample rather than an absence of running frame work. Combined coverage is
75 sampled GPU frames. Another 15 sequence frames bind two compiled MotionValues to native
translation and opacity, with an overlapping alpha clip. The same three DPIs/five timestamps compare
actual retained and immediate GPU output, expected colors and native hit geometry. Total90 frames.

Named/function variant regressions cover nearest controlling ancestry, explicit child override,
initial-state inheritance, ordered labels, custom/current/velocity snapshots and invalid-result
atomicity. Gesture release restores an authored initial base. Resolver replacement and actual
owner removal release captures outside the node borrow and break controller reference cycles.
The Windows first-window DPI race is exercised deterministically in a fresh subprocess with a
post-read barrier; a competing successful V2 initialization no longer becomes access denied.

Native drag tests exercise final coalesced movement, last-button release, outside release, capture
cancellation, direction lock, rigid/elastic bounds, snap, default inertia and driver replacement.
They check exact transformed hit bounds, per-press click suppression and native MouseUp delivery.
Nested drags follow innermost hit ancestry; per-axis locks are atomic and window-local. Reference
constraints follow parent resizing/scaling and reject foreign/self/retired references. Regressions
first failed for stale down-point transforms, pan-only click suppression, failed-callback leases,
unrelated looping tracks blocking completion, delayed resize bounds and retained unmounted
geometry subscriptions. The corrected native frame retries apply geometry changes before paint;
subscription/lock retirement occurs on actual owner removal even when Rust widget values survive.

Scroll acceptance covers fractional controller input, coalesced changes, same-frame derived/native
bindings, viewport-unit resize, source/output destruction, self-stopping callbacks and finite
reentrant snapshots. A source attached at an existing position starts with zero velocity. Direct
pinned samples distinguish raw container progress from explicit intersections on empty/overscrolled
ranges. An extreme finite division saturates before validation. A separate regression first showed
derived output failure delivering completion early; pending terminal joins now retry without
resampling already accepted task outputs. Host binding rejection likewise defers completion until
the final native value is accepted. Seeking away and retiring a rejected join cannot complete it.

Native target-scroll tests cover horizontal/vertical intersections, default All offsets, same-frame
layout reflow, presentation-transform independence, hidden/reopened targets, foreign/retired handles
and immediate source cleanup with retained outputs. Unmeasured versus measured-empty ranges and
first-measurement velocity were observed failing before their attachment-state fixes. Same-frame
metadata remeasurement likewise first cleared velocity; the frame-epoch baseline now preserves both
the axis snapshot and position MotionValue history. Rejected or partial metric sets cannot attach.

Feedback removal first left Motion's hover/focus/drag handlers installed. Individual observer leases
now invalidate older dispatch snapshots and release captures without removing component callbacks.
Paired handlers recover from partial group replacement without duplicates. Retiring feedback also
clears stale active state inside the accepted target transaction; a regression first showed a second
resolver invocation failing after configuration had already committed. Hover capabilities owned by
Motion retire independently of authored callbacks and later pointer-tracking policy.

Sequence validation executes 37 upstream plans and 748 samples using the original compiler,
wildcard resolver and generators. Two regressions first showed latest-clip selection erasing later
keyframes and the interpolation leading into an inserted clip. A repeat-edge sample then exposed
unit-conversion rounding changing a discontinuous boundary; planning now preserves source arithmetic.
Semantic tests cover invalid/overflowing plans, nested/parallel rollback, wildcard hydration,
existing runtime controls and finite owner retirement.

AnimationGroup tests cover native output rejection/retry, graph acceptance, one driver per value,
weak controls, scope identity, binding preflight, reentrant registration rollback, reverse/mirror
playback and once-per-run completion, including individual replay. Replacement wake callbacks first
returned success for a retired value/scope; post-attachment liveness validation now rejects it. A
separate regression first lost completion when an earlier callback queued Pause; callback commands
are now consistently deferred to the next frame. Native unmount releases group callback captures.

The native host now includes the collaborating input port's published commits
`a8e183d94cd0e4035e19c6819f4b1f367a6924a6` and
`2fe48ec3709d995431abbbb61cbadfea28329c0e`. Motion tap feedback consumes that shared pointer
observer. Real native-window/hit tests exercise Left+Right and Left+Other presses, a secondary
Left press, release outside the owner, cancellation while disabled, feature removal/readding and
actual unmount. No raw MouseUp adapter is left to terminate feedback on an intermediate release.
Headless semantic tests cover press-surface removal and preserving independently authored focus
and raw-input capabilities. Keyboard-tap parity remains outside this pointer evidence.

The independent tests also cover reentrant registration/cleanup, stale exit generations,
scope identity, failed output retry, atomic native configuration, queued pause/resume, finite
late spring completion, explicit deadlines after 20s, derived-value producer lifetime, failed
retarget completion and overflowing inertia boundary capture.

## Existing component failures

Baseline: clean `gfx_ui` commit `d4f4d4348326eab77979ac11657c86c8a600a8d7`, tested in a separate
detached worktree with the same target/dependency/backend configuration. Both full runs report
1388 passed / 5 failed / 2 ignored. The baseline test harness received only the same explicit
`MouseUp.modifiers` and `MouseUp.cancelled` constructor fields needed to compile three Modal tests;
no layout, text, rendering or animation implementation was changed in the baseline.

- `data_grid_row::tests::row_index_is_centered_by_its_cell_in_both_axes` — expected Safe alignment,
  actual Default safety.
- `financial_chart::paint::tests::bottom_axis_edge_ticks_remain_centered_and_use_text_clipping`.
- `financial_chart::paint::tests::bottom_axis_interior_tick_glyphs_center_on_their_grid_line`.
- `financial_chart::paint::tests::y_axis_edge_ticks_remain_centered_and_use_text_clipping`.
- `financial_chart::paint::tests::axis_glyphs_use_equal_digit_widths_for_ticks_badges_and_dates` —
  observed glyph width 51 versus 52.

These failures are recorded, not suppressed or represented as passing. The animation migration's
Popup/Tooltip/indicator/progress/split-pane tests pass in the final component run.

The native host's stricter `-D warnings` run exposed existing `chunks_exact_to_as_chunks` warnings
in `src/window/native_cursor/hand.rs` and `src/rendering/gpu/text_transform_tests.rs`. The component
library also reports an existing `needless_borrows_for_generic_args` at
`gfx_components/src/financial_chart/component/objects.rs:26`. These diagnostics precede this
port. The repository-required normal Clippy command passes; the pure independent crate also
passes with `-D warnings`. Application Clippy reports no warnings.

Easing unification removes the old four legacy-only tests with the deleted implementation.
Pinned Motion easing samples remain the correctness reference. New native adapter tests require
standard Motion EaseIn/EaseOut/EaseInOut results and an atomic error for invalid f64 custom output.
The new bindings accept the same core Ease type; former cubic/quintic aliases are migrated to
standard Motion directions rather than copied as compatibility formulas. Retired module paths
are covered by compile-fail documentation.

Finite collapse adds seven semantic/regression tests and 21 native GPU frames: three DPIs at
five sampled positive/zero/negative scale values, then local primitive collapse and recovery.
All 135 Motion GPU frames compare immediate and retained output. The regressions first failed
on rejected zero endpoints, invalid zero-crossing hit queries and selectable text manufactured
by an invertible rounded product. Coverage now includes empty clips, unavailable geometry/text
ranges, parent-basis drag cancellation, actual focus retention and recovery, and preservation of
overflow-visible child paint for an ordinary locally collapsed container. Non-finite geometry
and unrepresentable noncollapsed inverses still fail. Old native tests now use non-finite input
when testing an error; real zero area has separate acceptance tests. Tabs/navigation use their
actual zero scale instead of positive/identity substitutes.

Keyboard press adds 385 unmodified source samples and two independent-crate tests. Six native
regressions cover opt-in allocation, focusability, handler ownership/reconfiguration, observer
resource release, context destruction and resolver cycles. The real-window test exercises repeated
Enter, ignored Space feedback with preserved native activation, consumed shortcut repeat/key-up,
focus changes, window deactivation, close during a press and reopen with invalid old controllers.
Before keyboard binding, Enter activated the control but left tap opacity at 1. Before the weak
retirement guard, a controller still reported alive after its window/context dropped. Cleanup now
also runs when a window discards its unmount registration without invoking the callback.

## Limits

The core is published as the private `Jianqoq/gfx_motion` repository. Native corner/shadow/clip
correction and compiled SVG geometry/stroke binding have acceptance coverage below. Remaining
backend and performance evidence is recorded in `port.md`; no unexecuted backend is counted as a
pass. The completion worktree uses a temporary sibling path while preparing the next exact Git pin.


Native bindings now select f64 keyframe segments before applying Motion easing. Failed-first
regressions covered precision lost near zero, retimed intermediate keyframes, erased BackOut
overshoot and old color mixing. Motion now mixes solid and gradient animation in the same core;
an explicit pure BrushInterpolator preserves a component's specified color space.

Nested Motion modifiers retain one physical layout node and independent logical/presentation IDs.
The variant test first failed with opacity1 instead of0.4; the GPU recorder first stopped on reused
opacity identity. Nine frames across three DPIs verify nested transforms and alpha.

Shared layouts add 15 retained/immediate GPU frames across three DPIs. Tests cover scoped IDs,
foreign windows, dependency equality, disabled crossfade, lead reassignment, interrupted poses,
paused exits and actual Presence removal after the new lead's accepted terminal layout sample.
Parent/child resizing first double-scaled a10px child to5px; parent translation was also mistaken
for a new layout change. Both now use the same transform-free Taffy measurement and a projection
transported through the current authored basis. Unrepresentable easing output is rejected before
accepting projection progress.

The custom-mixer regression first accepted a valid red output while its reactive endpoint was
malformed. Endpoint validity is now checked before invoking any selected color-space function;
custom interpolation cannot hide invalid input. The prior output and playback remain unchanged.

## Final core and native additions

Rust 1.88.0 (the declared minimum) and Rust 1.99.0 both pass the independent release suite.
Strict all-target Clippy passes for the core. Native normal Clippy retains only the baseline warnings.
The final native DX12 run includes all integration/documentation suites and 165 sampled Motion GPU
frames. The additional SVG frames morph typed paths, animate normalized dash length, and move a
real CanvasView at three DPIs/five times. Another 15 frames test nonuniform projected corners,
descendant clipping and a hard CSS shadow, comparing retained and immediate pixels.

SVG has 280 core attribute cases plus 288 normalized host morph cases from unmodified pinned
source. Mirror templates, 0..100 spring thresholds, negative completion, owner retirement,
failed-output completion and native-coordinate overflow have focused semantic/regression tests.
Related values bind as one validated snapshot, preserving aliases while deduplicating subscriptions.
The group holds weak inputs; input or owner retirement unsubscribes all members immediately.

The Vulkan feature compiles on this host. Its native acceptance fails during device creation with
`Layer specified does not exist`, before any Motion frame, because the test-required Khronos
validation layer is absent. No validation bypass or fallback renderer was added. Metal cannot run
on Windows. Cross-backend certification and the full CPU/layout/paint/GPU/frame-distribution
benchmark matrix remain outstanding; these results do not claim them.

The native hierarchy regressions first showed stationary external children and child opacity 128
instead of the expected composed 64. Complete root bases and balanced intrinsic presentation hooks
now cover macro-declared children and nested aliases without extra Taffy nodes. All 20 component
generator tests pass. Independent packaging verifies the extracted crate (106 files, 1.2MiB raw,
about 161KiB compressed), with no runtime dependencies.


The completion-token and orchestration additions include 240 direct snapshots from the pinned,
unmodified `animateVariant`, plus semantic tests for rejected final output, replay, dormant jump,
pause/resume, cancellation/retirement and explicit zero delay. Resolved inertia targets are compared
at six sample times against the original function-modifier construction.
