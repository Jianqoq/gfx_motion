# Motion port contract

## Source and independence

- Repository: https://github.com/motiondivision/motion
- Revision: `3a1eeca4692d5a01db86f70f6647af60816ec846`.
- License: MIT, retained verbatim in `LICENSE-MOTION`.
- No Rust dependencies or UI/OS types. The host injects finite monotonic timestamps.
- Core calculations use `f64`; conversion/pixel fitting belongs to the final native presentation.

This is a staged native port, not an assertion that every JavaScript/React export is implemented.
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
736 default-transition and 2835 stagger samples (6976 total). They are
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

## Runtime invariants

1. One runtime belongs to one host scope/window. Scope identity includes its runtime and never
   reuses task identities. Foreign or retired scopes cannot register work.
2. One `MotionValue` has one animation driver. Replacement retires the old driver immediately.
   A control handle is weak; dropping it does not unmount the node or cancel its scope.
3. `Runtime::update` processes a finite command snapshot. Commands from outputs/completion
   callbacks wait until the next frame. All sampled outputs precede completion callbacks.
4. Failed outputs do not complete a track. A failed terminal output remains retryable.
5. Only active/pending tracks and dirty dependencies are sampled. Finished tracks retain their
   reusable handles but do not keep the window refreshing. Delays expose a wake deadline.
6. Derivations evaluate in creation/topological order once per flush. Outputs own producer leases;
   output destruction, graph destruction and subscription destruction release captured resources
   without another frame. No user callback or destructor runs under a value's registry borrow.
7. Spring interruption retains exact position/analytical velocity. Time-defined springs ignore
   inherited velocity, as upstream does. Rounding never feeds back into physics.
8. Upstream cancellation rewinds to the initial keyframe. `retire` releases a driver without
   publishing. `stop` is terminal; `complete` is unavailable for infinite timelines.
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

`gfx_ui -> gfx_motion` is the only dependency direction. `gfx_ui::motion::Motion<W>` forwards the
wrapped widget's identity, styles, scene, input, tracing and retirement. It adds no Taffy node.
The UI adapter submits its inherited affine through the same scene geometry used by painting,
clipping, hit testing and semantics. Opacity uses the existing retained native opacity layer;
it uses standard alpha compositing and native text masks.

The window samples the native reactive-track adapter and Motion tracks using one `Instant` per
frame before layout. The public `gfx_ui::animation` module and its old type names are removed.
Native numeric/Brush binding consumers now use `gfx_ui::motion::binding`, `motion_manager`,
`MotionPolicy`, `NumberMotion` and `BrushMotion`. They retain live endpoints, atomic paired commits,
completion isolation and freeze-on-cancel; execution delegates to `Playback`. Components awaiting
later extraction keep their authored motion behavior. The explicit migration map is in the host's
`docs/development/motion-bindings.md`, with compile-fail evidence that the old module is unavailable.

Easing is also unified: native bindings take `gfx_motion::Ease`, not f32 function pointers. The
legacy library, duplicate Bezier solver and native easing reexport are deleted. Standard pinned
Motion in/out/in-out definitions replace all former aliases; the old formulas are not a behavior
reference. Explicit application custom curves use f64 `Ease::Custom`. This fixes the root split
between identically named but different easing algorithms rather than retaining a compatibility
implementation. Compile-fail docs assert that both removed easing module paths are unavailable.

Native keyframe domains and progress use f64. The cached `InterpolationRange` selects a segment
from raw time before applying local Motion easing; overshoot is retained. Native conversion and
validation happen at the final output. Brush animation uses the core Motion color mixer;
`BrushTrack::with_interpolator` selects an explicit component color space such as CSS OKLab.
The renderer retains its separately specified premultiplied paint interpolation API.

The app calendar now uses the shared spring directly: stiffness 400, damping 28.8, mass 1 and an
explicit 720ms ceiling. Its former local formula, normalized clock and velocity cache are removed.
This is a root replacement, not a wrapper around that local sampler.

## Native coverage still outstanding

- The generic wrapper currently binds x/y, scale x/y, rotation and opacity. Native Brush/number
  callers remain supported through their existing typed binding adapter.
- Parent/child layout projection, `LayoutGroup`, shared `layout_id` handoffs/crossfades, lead
  pointer ownership, current-pose interruption, dependency equality and Presence joins are connected.
  Authored translation and scroll transport the projection basis independently of Taffy changes.
  Native rounded paint, pointer geometry, clips and CSS Outer shadows now use core correction.
  Complete portal/angle acceptance and automatic shared corner/angle interpolation remain native work.
- Finite zero/negative scale and zero crossings are native presentation states. Native scene
  contexts retain inherited rank loss before affine composition; empty paint/hits/clips and
  unavailable geometry/text selection do not retire logical focus or semantic ownership.
- Native `AnimatePresence<K>` now joins descendant Motion exits and manual generation-bound work,
  retains real subtrees, and temporarily owns popped layout declarations without losing reactive
  subscriptions. Logical input/semantics/modal/scroll availability retires independently of paint.
- Named/static/function variants, nearest-controller propagation, explicit overrides, custom
  data and finite snapshots are implemented. Resolver/custom resources retire outside the node
  borrow, including reference cycles; gesture removal restores the authored initial base.
- Native drag/pan now uses one shared physical pointer stream, coalesces moves, supports direction
  lock, relative/reference constraints, elasticity, snap-to-origin and Motion's 750ms release
  inertia defaults. Axis leases replace declarative drivers and are revoked by new targets/Exit.
  Nested input uses real hit ancestry and per-window axis locks; explicit propagation is opt-in.
  Scope checks, failed-callback cleanup, native geometry retry and immediate unmount subscription
  retirement are tested. Further upstream drag syntaxes and full input/backend acceptance remain.
- Native scroll controllers now feed position/progress/range MotionValues through coalesced
  owner-scoped sources. Window viewport units resize reactively. Same-frame numeric bindings and
  derived graphs commit before completions; post-measurement source updates use normal scene
  retries without ticking clocks or replaying animation commands. Source/output destruction and
  owner retirement unsubscribe immediately. `ScrollOptions::target(ScrollTarget)` measures an
  element relative to its content root using committed Taffy positions, independent of animated
  transforms and physical pixel fitting. Unmeasured geometry keeps initial zero progress; explicitly
  measured empty geometry retains upstream completion behavior. Target/source retirement removes
  observers even when output values survive. Compiled SVG geometry/stroke/path binding is connected.
  Complex interpolation is implemented;
  environment-dependent units/variables still require host resolution, as upstream does.
- Unsupported generic native properties return errors. They must not
  be silently accepted or represented as implemented by a static screenshot.
- Automatic before/after-children Variant orchestration uses the accepted-completion FSM and
  native preparation, documented in `orchestration.md`. Child delay/stagger is in document order;
  static, function and inherited variants share existing tracks and priority resolution.
- DX12 validation covers real native-window GPU rendering and hit geometry, including retained
  versus immediate output at several sampled times and DPI values. Metal acceptance is unavailable
  on this Windows host. Vulkan compiled, but its acceptance run could not create a device because
  VK_LAYER_KHRONOS_validation is missing. It did not reach Motion drawing. Successful Vulkan evidence,
  full native input scenarios and the requested CPU/layout/paint/GPU/frame-distribution benchmark
  matrix still require separate evidence.

The shadcn port owns its component rules and pinned parameters. Its integration requirements
are in the sibling `gfx_ui_shadcn/docs/motion-integration.md`. It is not changed by this port.

The shared pointer observer seam was integrated from published Core
`a8e183d94cd0e4035e19c6819f4b1f367a6924a6`. Native while-tap feedback uses the window's first/last
button transaction and cancellation, including blank space and Other buttons. A raw Left MouseUp
is not a pointer-up while another button is held. The callback publishes a native reactive value;
ordinary preparation resolves the animation target. No separate global button state or clock is
introduced. Focus/keyboard activation stays with the wrapped control; full keyboard-tap parity
is not claimed by the pointer acceptance cases.
Published follow-up `2fe48ec3709d995431abbbb61cbadfea28329c0e` also reconciles uncaptured hover
against post-layout geometry, while preserving primary draggable capture.

Native opacity integration includes published Core `afb0c35829ab23f19416a9b568af40c612235b04`
and its Tileink pin `7660d7a6c900b8bcd1668e92f274acda7fea63ff`. Motion uses the same unclipped
`OpacityGroup` as native Rect/Callout, with alpha-only retained revisions and no viewport mask.
Overflowing descendants participate in one subtree composite without changing layout or text/color
sampling. A native Motion/Rect nested-alpha regression first failed with black pixels outside a
4x4 parent, then validates group RGB and unchanged semantic bounds across three DPIs/five times.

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
