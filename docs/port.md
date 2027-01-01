# Motion port contract

## Source and independence

- Repository: https://github.com/motiondivision/motion
- Revision: `3a1eeca4692d5a01db86f70f6647af60816ec846`.
- License: MIT, retained verbatim in `LICENSE-MOTION`.
- No Rust dependencies or UI/OS types. The host injects finite monotonic timestamps.
- Core calculations use `f64`; conversion/pixel fitting belongs to the final native presentation.

This is a native port, with platform-specific React/DOM/WAAPI entry points expressed by native
node, input, layout and rendering APIs. The JavaScript export inventory includes internal utilities,
types and reexports; it is not a one-to-one Rust symbol count.
DOM selectors, React hooks, CSS measurement and WAAPI cannot be copied into this crate as platform
dependencies; their native counterparts belong at the host boundary.
`upstream-exports.json` enumerates all entry-point symbols using TypeScript's module resolver:
53 in motion-utils, 525 in motion-dom and 710 in framer-motion (including types/reexports).
Each symbol records its actual declaration file and line. Regenerate it with
`node tools/export-inventory.mjs <pinned-checkout> [typescript-prefix]`; this inventory does not
represent a claim that every export already has a native implementation.

## Source mapping and current coverage

| Pinned source | Native implementation | Evidence / limits |
| --- | --- | --- |
| `motion-utils/src/easing/` | `easing` | 90 direct upstream samples; steps and custom easing also have semantic validation |
| `motion-dom/src/animation/generators/keyframes.ts` | `generators::Keyframes` | Upstream samples include segment offsets, duplicate offsets, zero duration and overshoot |
| `motion-dom/src/animation/generators/spring.ts` | `generators::Spring` | Upstream physics, time-defined/visual springs, negative bounce, fallback, analytical velocity and thresholds |
| `motion-dom/src/animation/generators/inertia.ts` | `generators::Inertia` | Free friction, target modification, boundary capture and bounce sampled directly against upstream |
| `motion-dom/src/utils/interpolate.ts`, `utils/mix/color.ts` | `interpolate` | 63 range samples (singleton, reversed, repeated offsets, extrapolation) and 27 raw RGBA color samples |
| `motion-dom/src/animation/JSAnimation.ts` | `playback` | Clock, delay, repeat/reverse/mirror, pause/play/speed, seeking, complete, stop and cancel semantic tests |
| `motion-dom/src/value/index.ts` | `MotionValue`, `ValueGraph` | Frame velocity, subscriptions, single driver, coalesced diamond dependencies and immediate producer retirement |
| `motion-dom/src/render/utils/variant-props.ts`, `get-variant-context.ts`, `animation-state.ts`, `resolve-variants.ts` | `variants`, native Motion registry | Per-property priority, ordered labels, nearest controlling source, explicit child override, typed custom/function variants, current/velocity snapshots and lifetime-safe native propagation |
| `framer-motion/src/components/AnimatePresence/` | `presence`, native `AnimatePresence<K>` | Stable keys, sync/wait/pop-layout, generation-bound manual/descendant joins, real native subtree retention and logical retirement |
| `motion-dom/src/value/types/complex`, `utils/mix/complex.ts` | `complex` | Compiled token interpolation, opaque variables, resolved RGB/HSL/hex colors, native path/transform/shadow strings and divisor-safe animatable-none; 170 upstream samples |
| `motion-dom/src/projection/geometry/delta-calc.ts`, `shared/stack.ts`, `animation/mix-values.ts`, `styles/scale-*` | `layout` | Axis/box projection, ordered shared-layout stacks, compressed crossfade curves, typed radius mixing/correction and shadow geometry; 591 direct source samples |
| `motion-dom/src/gestures/pan/PanSession.ts`, `gestures/drag/utils/constraints.ts` | `gestures`, native drag adapter | Threshold, pre-update history velocity, hold-then-flick correction, cancellation, per-edge elasticity and viewport constraints; 158 direct pinned samples |
| `motion-dom/src/gestures/press/utils/keyboard.ts` | `gestures::KeyboardPress`, native focus-scoped keyboard adapter | 385 direct source samples across 11 focus/press plans; Enter, repeated down/up, pointer overlap, ignored keys, blur, reused focus, native command consumption and owner/window retirement |
| `framer-motion/src/render/dom/scroll/info.ts`, `scroll/offsets/` | `scroll`, native scrollbar/target sources | Typed edge/unit intersections, presets, reversed/duplicate ranges, raw container mode and 50ms velocity; 313 direct pinned samples, including default zero-range/overscroll behavior; native targets use transform-free committed layout |
| `framer-motion/src/animation/sequence/create.ts`, `sequence/utils/` | `timeline::{Sequence, TimelineTrack, SegmentOptions, SegmentTiming}`, `AnimationGroup` | 748 direct samples over 37 plans: splice/overlap, nulls, relative/exact-label timing, nesting, parallel properties, spring easing and repeat rules; compiled tracks use the existing Playback/Runtime and native owner scope |

The golden files contain 580 generator, 90 easing, 63 range, 27 color, 170 complex-value, 158 gesture,
313 scroll, 748 sequence, 385 keyboard, 591 projection/shared-layout, 280 SVG attribute,
736 default-transition, 2835 stagger, 240 accepted orchestration and 96 shared-angle snapshots
(7312 core samples total). They are
executions of unmodified pinned source, not another handwritten reference algorithm.
Regenerate with `npm install --prefix tools`, then
`node tools/reference.mjs <checkout-at-the-pinned-revision>` and `cargo fmt`.
Regenerate complex samples with `node tools/complex-reference.mjs <checkout-at-the-pinned-revision>`.
Regenerate gestures with `node tools/gesture-reference.mjs <pinned-checkout> <typescript-prefix> <output.rs>`.
Regenerate keyboard samples with `node tools/keyboard-reference.mjs <pinned-checkout> <typescript-prefix> [output.rs]`.
Regenerate scroll samples with `node tools/scroll-reference.mjs <pinned-checkout> <typescript-prefix> <output.rs>`
and `node tools/scroll-regression.mjs <pinned-checkout> <typescript-prefix> <output.rs>`.
Regenerate sequence samples with `node tools/sequence-reference.mjs <pinned-checkout> <typescript-prefix> <output.rs>`;
it executes the original compiler, wildcard resolver, spring and keyframe generator together.
Regenerate projection samples with `node tools/layout-reference.mjs <pinned-checkout> <typescript-prefix> [output.rs]`.
The sample generators share one pinned-source loader; an optional third argument supplies the directory
containing the development TypeScript dependency.
The script refuses any different revision. TypeScript 5.9.3 is only a development dependency.

Native velocity-preserving retargets can read the analytic slope of a linear or cubic easing.
The eased value and its derivative share the pinned Bézier time inversion. A caller can use
the derivative to construct a new timing curve at the existing playback position without
changing the upstream finite-window velocity convention of ordinary keyframe generators.

## Runtime invariants

1. One runtime belongs to one host scope/window. Scope identity includes its runtime and never
   reuses task identities. Foreign or retired scopes cannot register work.
2. One `MotionValue` has one animation driver. Replacement retires the old driver immediately.
   A control handle is weak; dropping it does not unmount the node or cancel its scope.
3. `Runtime::update` processes a finite command snapshot. Commands from outputs/completion
   callbacks wait until the next frame. All sampled outputs precede completion callbacks.
4. Failed outputs do not complete a track. A rejected sample keeps a frame wake until accepted,
   including at zero speed or during a delay.
5. Only active/pending tracks and dirty dependencies are sampled. Finished tracks retain their
   reusable handles but do not keep the window refreshing. Delays expose a wake deadline.
6. Derivations evaluate in creation/topological order once per flush. Outputs own producer leases;
   output destruction, graph destruction and subscription destruction release captured resources
   without another frame. No user callback or destructor runs under a value's registry borrow.
7. Spring interruption retains exact position/analytical velocity and reapplies the transition's
   signed delay. Time-defined springs ignore inherited velocity, as upstream does. Rounding never
   feeds back into physics.
8. Upstream cancellation rewinds to the initial keyframe. `retire` releases a driver without
   publishing. `stop` is terminal. Infinite timelines can reverse from a finite playhead and
   complete at the initial endpoint. Forward completion requires a finite endpoint.
   A zero-duration repeat uses the final iteration's direction at completion, even when the
   previous iteration and the endpoint share a boundary.
9. `SpringOptions::max_duration` is an explicit native extension, distinct from the upstream
   duration/bounce solver. It preserves component-specific ceilings without changing default
   rest-based springs. A ceiling between 50ms duration probes is still an exact deadline.
   Explicit ceilings past the upstream 20s probe limit remain finite. An uncapped slow spring
   that settles after the limit retains its finite observed playhead rather than infinity.
10. Global pause/resume consumes commands in order, including several controls before one frame.
    A queued stop remains terminal. Resume does not replay finished or cancelled tracks.
11. Inertia validates derived amplitude and peak boundary velocity, not just authored finite
    options. Otherwise an accepted extreme range can panic when a later frame captures a bound.
12. Retiring through the wrong runtime rejects the foreign scope before touching either runtime.
    A failed retarget cannot re-arm a completion already delivered for the prior run.
13. A single-point interpolation is constant. A zero-width first segment retains its leading
    value before the step when extrapolating; it must not jump early via equal-range progress.
14. Actual owner retirement removes its queued task IDs as well as task resources. It cannot
    demand a redundant cleanup frame or consume another owner's pending commands.
15. Pan history preserves the pointer-down origin and the last sample older than the 100ms
    velocity window. It drops older movement samples without changing the upstream reverse-scan
    result. A release never adds history; cancellation uses the last move point. The host flushes
    a final coalesced move before release. Invalid input is rejected before mutating the session.
16. Scroll measurements compile intersections only when geometry changes. Container-only progress
    and explicit intersections retain their distinct degenerate-range behavior. Clamp after the
    ratio so extreme finite overscroll reaches the endpoint. Rejected input preserves all cached
    geometry/history. `sample_frame` shares one timestamp and previous-frame velocity baseline
    across same-frame geometry passes; stale epochs/times reject atomically. This fixes late
    layout remeasurement clearing velocity. Native attachment uses `jump` and `MotionValue::new_at`
    to seed one zero-velocity history, including sources that attach after initial measurement.
17. `MotionValue::downgrade` and `attach_source` let a host source retain resources without retaining
    its outputs. Replacement/destruction/last-output drop releases the source outside value borrows.
    A host must use weak output references to avoid a source/value ownership cycle.
18. Ready completions remain pending if the derived value graph or `Runtime::update_with_commit`
    rejects the frame. Finished task outputs are not sampled again merely to retry completion.
    Seeking away, retargeting and retirement invalidate stale terminal joins. The native host's
    input → graph → output binding → completion order fixes premature completion at its root.
19. Sequence clips splice absolute keyframes, erase strict interiors, preserve boundary order and
    later original frames, and hydrate nulls from bindings/previous frames. Shorter overlapping
    clips must not permanently supersede the old track. Planning retains upstream second-domain
    arithmetic before converting API timestamps to milliseconds; otherwise discontinuous repeat
    boundaries move by an ULP. No epsilon changes their ordering. Public timing remains milliseconds.
20. SegmentTiming contains delay/repeat data; autoplay/speed/pause are group playback controls.
    Nested and parallel planning reject atomically. Invalid/missing/aliased bindings validate
    before claiming any driver. Compiled tracks become ordinary Generator::Timeline tasks; no
    sequence-specific frame clock exists. Dropping AnimationGroup does not retire its owner.
21. Accepted Play/Resume/Retarget runs have monotonic identities. Group completion joins each
    current run once after all outputs/graph/host binding acceptance, including individual replay.
    Commands queued by completion callbacks belong to the next frame and cannot suppress the
    current run's already accepted completion. Actual owner/driver retirement invalidates it.
22. Both new registration and old-driver replacement may wake user code. Value attachment
    revalidates value/scope liveness after the displaced driver's callback, and failed group
    attachment rolls back every new task. This fixes success handles for already-retired work.

## Native adapter and migration

`gfx_ui -> gfx_motion` is the only dependency direction. `gfx_ui::motion` supplies explicit
`Motion<W>` wrappers and typed native bindings; the independent crate has no UI/OS dependency.
Wrappers retain the real Taffy ID. Painting, hits, clips and semantics share accepted presentation.

Native coverage includes property/initial/priority resolution, named/function variants and
accepted before/after-children joins, live-count grid/center/edge stagger plans, Presence
sync/wait/pop-layout, drag/pan and release target modification, cursor snapping, scroll sources,
compiled sequences, ordinary/shared layout projection, radius/rotation handoffs and typed SVG
morph/stroke/fill-box transform binding. Numeric dimensions, Auto dimensions, padding, margins and
gaps bind real Taffy layout; corners/backdrop bind capable roots. Foreground blur and opacity
composite complete subtrees without clipping their overflow. Unsupported root properties reject.

The host batches intrinsic source/end measurement before scene publication. Coupled Auto nodes
measure the same final subtree, and ContentBox dimensions exclude padding/borders. A pending
request owns frozen resolver output, can be superseded or cancelled, and replays controls through
ordinary Playback after endpoint preparation. Completion releases Auto ownership back to live
intrinsic content. No transient geometry reaches paint, hit tests or semantics, and no extra
animation clock or sampler is introduced.

Omitted initial preserves current native values. Explicit initial=false blocks mount animation,
including spring velocity; controlling variant children start a complete inherited scope. Initial
values precede animate resolver snapshots. Native scope retirement destroys pending requests,
callbacks, subscriptions and drivers outside mutable node borrows. Completed no-op drivers may
retire while declaration ownership still remembers a later return to the authored base.

The removed `gfx_ui::animation` engine, duplicate native sampler, private app calendar oscillator,
old f32 easing functions and `easing::legacy` are gone. Number/Brush native adapters preserve
required reactive/output/cancellation semantics while executing core Playback. Existing components
remain usable for extraction. The shadcn transition/cycle/Dialog/Accordion drivers use the published native Motion bindings,
retaining their authored durations, explicit CSS curves, reversal shortening, premultiplied
OKLab and interaction rules. Its source-installed consumers compile the same implementation;
cooperating renderer changes are merged while preserving separate worktree ownership.

Rendering/source evidence and backend status are recorded in [validation](validation.md). Native
usage, measurement/geometry invariants and stage distributions live in renderer's
`docs/development/motion.md` and `docs/development/benchmarks/`. Environment-dependent units,
variables, selectors and platform animation accelerators belong to explicit host resolution;
unsupported native declarations never silently succeed.

## Defaults, SVG and stagger additions

- `transition::default_transition` ports the omitted-property policy: ordinary transforms use
  500/25 springs with rest speed 10; scale uses 550/30, with critical damping when targeting zero.
  Other properties use 300ms cubic-bezier(.25,.1,.35,1); more than two keyframes use 800ms.
  `default_layout_transition` is the separate 450ms cubic-bezier(.4,0,.1,1) projection default.
  Explicit generator defaults remain distinct from omitted component transitions.
- `timeline::Stagger` caches 1D/grid distances, edges/center/index origins and injected random
  permutations. It preserves signed intervals, start delay and the source's different 1D/grid
  easing normalization. The former scalar helper incorrectly normalized by maximum distance;
  a failing-first regression and 2835 direct samples establish the root replacement.
- `svg::PathStroke` ports normalized path drawing without clamping overshoot. Native resolution
  validates negative patterns and finite curve units. SVG all-zero dash patterns are solid, per
  [SVG Painting](https://www.w3.org/TR/SVG/painting). Geometry remains a typed host responsibility.
- `Complex::parts` exposes borrowed literals/tokens so a native adapter can compile a program once.
  Native `SvgPathData` expands SVG commands into its Bezier representation at configuration;
  `SvgPathMorph` mixes numeric lanes with Motion's target-template/count rules. 288 additional
  host samples execute the pinned complex mixer on these normalized native templates.
- `Runtime::register_with_phase` publishes the resolved repeat definition with each sample.
  Mirror swaps keyframe templates, whereas reverse/negative speed move through time. A terminal
  rejected output retains its phase for retry. Native SVG spring mixing uses the source's 0..100
  nonnumeric domain. Reverse explicit completion now publishes `done = true` at time zero;
  forward phase completion alone previously lost its callback.

Regenerate additions with `tools/svg-reference.mjs`, `tools/defaults-reference.mjs`,
`tools/stagger-reference.mjs` and `tools/svg-morph-reference.mjs`, using the same pinned checkout
and TypeScript prefix as the existing tools. These are development tools, not Rust dependencies.

`svg::Transform` resolves fractional/pixel origins against an explicit box. Native leaf paths
supply their cached tight fill bounds; SVG viewports supply their own view box. Affine composition
matches Motion's translate/scale/rotate order, including nonuniform and negative scales. Native
geometry/matrix representability validates before publication.
