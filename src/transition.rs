use crate::{Ease, Error, Generator, Keyframes, PlaybackOptions, Spring, SpringOptions};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Animation {
    Tween { duration: f64, ease: Ease },
    Spring(SpringOptions),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub animation: Animation,
    pub playback: PlaybackOptions,
    /// Authored delay, including explicit zero, overrides a variant's inherited delay.
    pub delay_override: Option<f64>,
}
pub fn spring() -> Transition {
    Transition {
        animation: Animation::Spring(SpringOptions::default()),
        playback: Default::default(),
        delay_override: None,
    }
}
pub fn tween(duration_ms: f64) -> Transition {
    Transition {
        animation: Animation::Tween {
            duration: duration_ms,
            ease: Ease::default(),
        },
        playback: Default::default(),
        delay_override: None,
    }
}
/// Motion's omitted-transition policy, from animation/utils/default-transitions.ts.
/// Explicit `spring()` retains the generator's physics defaults; omitted component transitions
/// choose by property and keyframe count instead of forcing every property into one spring.
pub fn default_transition(value_key: &str, keyframes: &[f64]) -> Transition {
    if keyframes.len() > 2 {
        return tween(800.0);
    }
    if matches!(
        value_key,
        "transformPerspective"
            | "x"
            | "y"
            | "z"
            | "translateX"
            | "translateY"
            | "translateZ"
            | "scale"
            | "scaleX"
            | "scaleY"
            | "scaleZ"
            | "rotate"
            | "rotateX"
            | "rotateY"
            | "rotateZ"
            | "skew"
            | "skewX"
            | "skewY"
            | "pathRotation"
    ) {
        let scale = value_key.starts_with("scale");
        Transition {
            animation: Animation::Spring(
                SpringOptions::default()
                    .stiffness(if scale { 550.0 } else { 500.0 })
                    .damping(if scale {
                        if keyframes.last() == Some(&0.0) {
                            2.0 * 550.0_f64.sqrt()
                        } else {
                            30.0
                        }
                    } else {
                        25.0
                    })
                    .rest_speed(10.0),
            ),
            playback: Default::default(),
            delay_override: None,
        }
    } else {
        tween(300.0).easing(Ease::CubicBezier(0.25, 0.1, 0.35, 1.0))
    }
}

/// Omitted layout transition from projection/node/create-projection-node.ts.
pub fn default_layout_transition() -> Transition {
    tween(450.0).easing(Ease::CubicBezier(0.4, 0.0, 0.1, 1.0))
}
impl Default for Transition {
    fn default() -> Self {
        spring()
    }
}
impl Transition {
    pub fn prepare(self, from: f64, to: f64, velocity: f64) -> Result<crate::Playback, Error> {
        crate::Playback::new(self.generator(from, to, velocity)?, self.playback)
    }
    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.playback.autoplay = autoplay;
        self
    }
    fn physics(mut self, update: impl FnOnce(&mut SpringOptions)) -> Self {
        let Animation::Spring(mut options) = self.animation else {
            return self;
        };
        update(&mut options);
        self.animation = Animation::Spring(options);
        self
    }
    pub fn stiffness(self, value: f64) -> Self {
        self.physics(|o| o.stiffness = Some(value))
    }
    pub fn damping(self, value: f64) -> Self {
        self.physics(|o| o.damping = Some(value))
    }
    /// Initial spring velocity in units per second. Omitted/zero uses the current driver velocity.
    pub fn velocity(self, value: f64) -> Self {
        self.physics(|options| options.velocity = value)
    }
    pub fn mass(self, value: f64) -> Self {
        self.physics(|o| o.mass = Some(value))
    }
    pub fn bounce(self, value: f64) -> Self {
        self.physics(|o| o.bounce = Some(value))
    }
    pub fn duration(mut self, ms: f64) -> Self {
        match &mut self.animation {
            Animation::Spring(o) => o.duration = Some(ms),
            Animation::Tween { duration, .. } => *duration = ms,
        }
        self
    }
    pub fn easing(mut self, easing: Ease) -> Self {
        if let Animation::Tween { ease, .. } = &mut self.animation {
            *ease = easing;
        }
        self
    }
    pub fn delay(mut self, ms: f64) -> Self {
        self.playback.delay = ms;
        self.delay_override = Some(ms);
        self
    }
    pub fn with_inherited_delay(mut self, ms: f64) -> Result<Self, Error> {
        crate::finite(ms)?;
        self.playback.delay = if let Some(delay) = self.delay_override {
            crate::finite(delay)?
        } else if self.playback.delay != 0.0 {
            self.playback.delay
        } else {
            ms
        };
        self.playback.validate()?;
        Ok(self)
    }
    pub fn generator(self, from: f64, to: f64, velocity: f64) -> Result<Generator, Error> {
        self.playback.validate()?;
        Ok(match self.animation {
            Animation::Tween { duration, ease } => {
                Keyframes::new([from, to], duration)?.easing(ease)?.into()
            }
            Animation::Spring(options) => Spring::new(
                from,
                to,
                SpringOptions {
                    velocity: if options.velocity == 0.0 {
                        velocity
                    } else {
                        options.velocity
                    },
                    ..options
                },
            )?
            .into(),
        })
    }
}
