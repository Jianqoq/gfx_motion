# gfx_motion

[English](README.md) · 简体中文

从 [Motion](https://github.com/motiondivision/motion) 移植的独立 Rust 动画引擎。没有第三方 Rust 依赖。应用提供时间戳，引擎以 `f64` 确定性采样，可用于实时动画、回放和测试。

- **编排动画。** 支持弹簧、关键帧和惯性动画。可以按标签、重叠区间和错峰延迟组合时间线，并控制播放。
- **共用同一运行时。** 驱动派生值、变体和元素进出场。运行时会报告何时需要下一帧，或何时定时唤醒。
- **接入自己的宿主。** 可嵌入窗口、渲染器或事件循环。结束一个作用域时可一并移除它拥有的动画。[宿主接口与移植范围](docs/port.md)

## 快速开始

使用 Rust 1.88 或更高版本。`gfx_motion` 0.1.0 发布到 crates.io 后，将以下依赖加入 `Cargo.toml`。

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

将单调递增的毫秒时间戳传给 `Runtime::update`。用 `Runtime::wake` 决定何时进行下一次更新，并在宿主对象销毁时结束其作用域。[gfx_ui](https://github.com/Jianqoq/gfx-ui) 的原生组件通过 `gfx_ui::motion` 适配器接入。

在 crates.io 版本发布前，如果你有仓库访问权限，可以使用固定的 Git 提交。

```sh
cargo add gfx_motion --git https://github.com/Jianqoq/gfx_motion.git --rev ed9807a0d35ecf6eb7270b73649fed67b7fce72f
```

## 许可证

采用 MIT 许可证。此 Rust 移植保留了 Motion 上游提交 [`3a1eeca`](https://github.com/motiondivision/motion/tree/3a1eeca4692d5a01db86f70f6647af60816ec846) 的版权和许可声明。[许可证声明](LICENSE-MOTION)
