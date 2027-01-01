# gfx_motion

English · [简体中文](README.zh-CN.md)

A standalone Rust animation engine ported from [Motion](https://github.com/motiondivision/motion). It has zero Rust dependencies and runs on timestamps supplied by your app, giving you deterministic `f64` sampling for live animation, replay, or tests.

- **Animate** with springs, keyframes, or inertia. Compose sequences with labels, overlaps, stagger, and playback controls.
- **Drive** derived values, variants, and presence from the same runtime. The runtime reports when it needs another frame or a timed wake.
- **Integrate** with your own window, renderer, or event loop. Retire a scope to remove all the animations it owns. [Host contract and port coverage](docs/port.md)

## Quick start

Use Rust 1.88 or newer. Add this dependency to `Cargo.toml` once `gfx_motion` 0.1.0 is available on crates.io.

```toml
[dependencies]
gfx_motion = "0.1.0"
```

```rust
use gfx_motion::{MotionValue, Runtime, Spring, SpringOptions};

fn main() -> Result<(), gfx_motion::Error> {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let position = MotionValue::new(0.0)?;
    let spring = Spring::new(0.0, 100.0, SpringOptions::default())?;

    runtime.animate(&scope, &position, spring, Default::default())?;
    runtime.update(0.0)?;
    runtime.update(16.0)?;
    println!("{}", position.get());

    runtime.retire(&scope)?;
    Ok(())
}
```

Feed monotonic times in milliseconds to `Runtime::update`. Use `Runtime::wake` to schedule the next update, and retire the scope when its owner goes away. For native widgets in [gfx_ui](https://github.com/Jianqoq/gfx-ui), use the `gfx_ui::motion` adapter.

Before the crates.io release, use the pinned Git revision if you have repository access.

```sh
cargo add gfx_motion --git https://github.com/Jianqoq/gfx_motion.git --rev ed9807a0d35ecf6eb7270b73649fed67b7fce72f
```

## License

MIT. This independent Rust port preserves Motion's copyright and permission notice from upstream revision [`3a1eeca`](https://github.com/motiondivision/motion/tree/3a1eeca4692d5a01db86f70f6647af60816ec846). [License notice](LICENSE-MOTION)
