# Validation evidence

Source: unmodified Motion `3a1eeca4692d5a01db86f70f6647af60816ec846`, MIT.
Native implementation and evidence are separate from the JavaScript export inventory.

| Area | Evidence |
| --- | --- |
| Independent core | 138 release semantic/integration tests +3 passing documentation tests; no Rust dependencies; Rust1.88 release passes |
| Cross-platform core | Windows, Linux and macOS release/format/strict Clippy passed in [CI run42070999699](https://github.com/Jianqoq/gfx_motion/actions/runs/42070999699) |
| Pinned algorithms | 7312 direct source samples/snapshots: generators580, easing90, ranges63, colors27, complex170, gestures158, scroll313, sequence748, keyboard385, projection/shared591, SVG attributes280, default transitions736, stagger2835, orchestration240, angles96 |
| Native source snapshots | 288 compiled native SVG-template mixer samples +48 actual pinned React visual-state initial snapshots |
| Native semantic release | 1508 UI library tests, all public integration/doc suites, 1394 component tests and20 macro tests passed after merging the cooperating renderer branch; all3029 tests across these crates and their integration/documentation suites pass |
| DX12 | Real native window, 195 sampled Motion frames over three DPIs, retained/immediate GPU comparisons and hit/clip/semantic checks passed |
| Vulkan | The same native GPU/window acceptance passed with official Khronos validation layers |
| Metal | macOS release semantics and main-thread native-window harness compilation passed in [run42067912598](https://github.com/Jianqoq/renderer/actions/runs/42067912598). Actual supported-GPU rendering awaits an available Apple Silicon runner |
| Application | 1880 release unit/integration tests +1 documentation test passed across td, td_components and td_gallery; format and release all-target Clippy passed |
| shadcn migration | 869 release tests passed, including all component integrations and an independent source-installed consumer with warnings denied;3 existing Taffy-related ignores |
| Renderer capability | 935 release unit tests,53 explicit physical-GPU retained renderer tests; all example builds and strict all-target Clippy passed |
| SVG regression | All1712 SVG fixtures rendered with unchanged renderer7660d7a6 and the new blur renderer:0 PNG byte differences |
| Performance |64 real nodes in each of visual, layout-projection and real-dimension workloads;30 warmup +300 samples each; CPU/layout/paint/GPU/frame-start distributions and raw samples retained |

Core CI intentionally ignores one native-adapter documentation example because the independent
crate has no gfx_ui dependency. The native adapter compiles its own examples and tests. Explicit
profiling and physical-GPU tests remain opt-in; their successful runs are listed above.

Core generators, interpolation and control tests cover interruption velocity, repeat/reverse/mirror,
delay/seek/speed, invalid/degenerate input, frame callback order, failed terminal publication,
retirement, value graph diamonds, scroll history and sequence splicing. Accepted completion tokens
are invalidated by changed runs, not by pause or a rejected host frame. Source oracle scripts load
the untouched checkout and refuse another revision; handwritten copies are not reference evidence.

Native tests cover inherited/function/priority targets, initial=false and absent initial, empty and
paused parent-child joins, live child membership, deferred resolver errors, intrinsic source/final
measurement, numeric/Auto transitions, live content after Auto completion, percentage gap bases,
content-box dimensions, shared radius/angle interruption, portal coordinates, collapsed/negative
scales, keyboard/pointer cancellation, drag geometry readiness, cursor snapping, one-shot release
target modification, Presence reopen/retirement, typed SVG fill origins and scope/resource teardown.
Paused native binding seeks publish once without resuming playback; failed samples retry and
cancel/removal clears pending work. Application initial poses seed their reusable endpoints as
well as their displayed values, preventing seeks from reviving constructor zero geometry.
Every discovered implementation bug has a focused regression; fixes address ownership, ordering,
geometry or algorithm semantics rather than substituting fixture-specific values.

Five pre-existing component failures are resolved. Grid row headers use explicit SAFE_CENTER to
preserve their leading index on overflow. Chart text tests now verify actual shaped tabular
advances and the nearest possible physical-pixel center; hinted ink silhouettes need not have equal
width, and exact ink centering is not always compatible with an integer physical origin. Existing
pixel-aligned production glyph placement is retained and tested at multiple DPIs.

The DX12 performance artifact is renderer's
`docs/development/benchmarks/motion-dx12-2026-11-05.json` with its adjacent report and reproducible
ignored test. GPU values are hardware timestamp differences. A queue gate excludes CPU recording
gaps; render uploads/passes are included and presentation copies are excluded. CPU frame-start
intervals are not monitor scanout latency. This serial, validation-enabled workload is evidence
for the stated machine/configuration, not a universal throughput guarantee.

The official Windows Vulkan validation archive used here is
[Khronos nightly Windows64](https://github.com/KhronosGroup/Vulkan-ValidationLayers/releases/tag/nightly),
SHA256 `17da63e4e5ed24170fb32cabae21c8c535aee539ed4f4c3d493789906d380df9`.
No system-wide layer setting or validation bypass was installed. Native Metal validation uses an
isolated private CI branch with pinned dependency source snapshots; no cross-repository token or
private deploy key is added to the repository.

Reproduction: `cargo +1.88.0 test --release`, `cargo +1.99.0 fmt --all --check`,
`cargo +1.99.0 clippy --release --all-targets -- -D warnings`. Native release commands select exactly
one backend (`dx12`, `vulkan` or `metal`); AppKit window acceptance uses the main-thread
`macos_window_backend` target with `native-window-tests`. Motion uses the existing native window
clock and update/measurement/commit phases in every backend.

The standard macos-15 host exposes an Apple Paravirtual device (Apple7=false, argument-buffer
tier1), below this renderer's required Apple7/tier2 capability. The supported M2 `macos-15-xlarge`
job [42059513562](https://github.com/Jianqoq/renderer/actions/runs/42059513562) was refused before
startup by GitHub because account payments failed or the spending limit must be increased. No
billing settings, paid runner pool or renderer capability requirement was changed. Metal runtime
pixels remain explicitly unverified until that external runner prerequisite is available.
