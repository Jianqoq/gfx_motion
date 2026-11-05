# gfx_motion

独立的 Rust 原生动画核心。零第三方依赖，不依赖 `gfx_ui`、DOM、React、窗口、GPU 或操作系统接口。
所有采样接受调用者提供的时间，计算使用 `f64`。时间以毫秒计，速度以每秒为单位；
`SpringOptions::visual_duration` 与上游一致，以秒计。

上游固定为 [Motion 3a1eeca4692d5a01db86f70f6647af60816ec846](https://github.com/motiondivision/motion/tree/3a1eeca4692d5a01db86f70f6647af60816ec846)。
来源、契约与移植范围见 [移植记录](docs/port.md)，MIT 许可证见 [LICENSE-MOTION](LICENSE-MOTION)。
发布模式与原生后端验证结果见 [验证记录](docs/validation.md)。可通过私有 Git 仓库依赖；正式工程应锁定完整提交：

```toml
[dependencies]
gfx_motion = { git = "https://github.com/Jianqoq/gfx_motion.git", rev = "4fd2b96044c350e190d556e9028595333d7ca301" }
```

```rust
use gfx_motion::{MotionValue, Runtime, Spring, SpringOptions};

let mut runtime = Runtime::new();
let scope = runtime.scope();
let x = MotionValue::new(0.0)?;
let playback = runtime.animate(
    &scope, &x,
    Spring::new(0.0, 100.0, SpringOptions::default().stiffness(260.0).damping(24.0))?,
    Default::default(),
)?;
runtime.update(16.0)?;
playback.pause()?;
runtime.update(32.0)?;
scope.retire();
# Ok::<(), gfx_motion::Error>(())
```

`Scope` 负责资源生命周期；释放控制句柄不会取消动画。窗口或节点销毁时退役 scope。
`Runtime::wake` 返回刷新需求和下一次延迟边界，空闲时不需要持续请求帧。
`Runtime::values` 提供合并更新的派生值图，订阅和派生计算随所属值释放。

时间线在配置时合并关键帧，支持标签、相对时间、重叠、嵌套、并行和片段重复。
`SegmentTiming` 定义片段时序；整组的自动播放、暂停、定位和速度由同一运行时控制：

```rust
use gfx_motion::{MotionValue, Runtime, timeline::{Position, Sequence}};
use std::collections::BTreeMap;

let mut runtime = Runtime::new();
let scope = runtime.scope();
let x = MotionValue::new(0.0)?;
let mut sequence = Sequence::default();
sequence.keyframes(1, [None, Some(100.0)], Default::default(), Position::Absolute(0.0))?;
let group = runtime.animate_sequence(
    &scope, &sequence, &BTreeMap::from([(1, x.clone())]), Default::default(), None,
)?;
group.pause()?;
group.seek(150.0)?;
runtime.update(16.0)?;
runtime.retire(&scope)?;
# Ok::<(), gfx_motion::Error>(())
```

组控制只保留弱句柄，每个值沿用现有驱动及“一个值一个动画驱动”的规则。
最后的派生值和原生属性提交成功后才通知整组完成；节点卸载会退役所有成员。

本地 `gfx_ui` 通过 `gfx_ui::motion` 提供 `Motion<W>`、`MotionProps` 和
`BuildContext::motion(owner)`。包装类型沿用原节点的布局身份；UI 层负责渲染、命中、
输入和卸载，动画核心不反向依赖 UI。

```rust,ignore
card.configure_motion(ctx, MotionProps::new()
    .initial(visual().opacity(0.0).y(12.0))
    .animate(visual().opacity(1.0).y(0.0))
    .while_hover(visual().scale(1.02))
    .transition(spring().stiffness(260.0).damping(24.0)))?;
```

目前已包含数值生成器、值依赖图、时间控制、复杂字符串插值、命名与函数 Variants、
Presence 编排、平移手势与拖拽约束。原生适配器接入了真实子树退出保留、拖拽与惯性、
引用组件边界和普通布局投影；旧动画入口已移除，现有组件的动画行为保留并迁入 Motion。
滚动源、目标元素滚动跟踪、可播放时间线与原生属性绑定也接入同一帧事务。
布局组与共享元素交接、编译后的 SVG 路径形变/描边、布局圆角/裁剪和 CSS 阴影修正已接入原生适配器。
核心还提供属性默认过渡与缓存的 Stagger 计划（网格、边缘、缓动和注入随机）。
父子 Variant 自动编排、实时子节点 stagger、Auto 尺寸测量、前景子树模糊、共享圆角/旋转和 SVG 填充盒原点也已接入。
React/DOM 导出通过原生宿主能力表达；具体契约和平台边界见移植记录。
固定版本的公开符号清单保存在 [上游导出清单](docs/upstream-exports.json)。

验证：`cargo test --release`、`cargo fmt --check`、`cargo clippy --release --all-targets -- -D warnings`。
重建上游数值样本需要 Node 和开发工具中的 TypeScript，常规 Rust 构建不需要它们。
