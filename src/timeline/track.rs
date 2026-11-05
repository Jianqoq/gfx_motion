use super::curve::Curve;
use crate::{Error, Sample, finite, interpolate::mix_number};

#[derive(Clone, Debug)]
pub(super) struct Knot {
    pub value: Option<f64>,
    pub at: f64,
    pub curve: Curve,
}

/// One merged subject/property track, sampled by the ordinary Playback/Runtime clock.
#[derive(Clone, Debug)]
pub struct TimelineTrack {
    pub(super) knots: Vec<Knot>,
    pub(super) duration: f64,
}
impl TimelineTrack {
    pub(super) fn compile(
        mut knots: Vec<Knot>,
        duration: f64,
        initial: Option<f64>,
    ) -> Result<Self, Error> {
        knots.sort_by(|a, b| {
            a.at.total_cmp(&b.at)
                .then_with(|| a.value.is_none().cmp(&b.value.is_none()))
        });
        let mut previous = initial;
        for knot in &mut knots {
            if knot.value.is_none() {
                knot.value = previous;
            }
            let value = knot.value.ok_or(Error::InvalidKeyframes)?;
            finite(value)?;
            previous = Some(value);
        }
        for knot in &mut knots {
            knot.at = if duration == 0.0 {
                1.0
            } else {
                knot.at / duration
            };
        }
        if knots[0].at != 0.0 {
            knots.insert(
                0,
                Knot {
                    at: 0.0,
                    value: knots[0].value,
                    curve: Curve::Ease(crate::Ease::EaseInOut),
                },
            );
        }
        if knots.last().unwrap().at != 1.0 {
            knots.push(Knot {
                at: 1.0,
                value: previous,
                curve: Curve::Ease(crate::Ease::EaseOut),
            });
        }
        Ok(Self {
            knots,
            duration: duration * 1000.0,
        })
    }
    pub fn duration_ms(&self) -> f64 {
        self.duration
    }
    pub(crate) fn initial(&self) -> f64 {
        self.knots[0].value.unwrap()
    }
    fn at(&mut self, p: f64) -> Result<f64, Error> {
        let p = p.clamp(self.knots[0].at, self.knots.last().unwrap().at);
        // Like upstream interpolate, duplicate boundaries choose the later segment.
        let mut index = 0;
        while index < self.knots.len() - 2 && self.knots[index + 1].at <= p {
            index += 1;
        }
        let (a, b) = (self.knots[index].at, self.knots[index + 1].at);
        let local = if a == b { 1.0 } else { (p - a) / (b - a) };
        let eased = self.knots[index].curve.sample(local)?;
        finite(mix_number(
            self.knots[index].value.unwrap(),
            self.knots[index + 1].value.unwrap(),
            eased,
        ))
    }
    pub fn sample(&mut self, time: f64) -> Result<Sample, Error> {
        finite(time)?;
        let p = if self.duration == 0.0 {
            1.0
        } else {
            time / self.duration
        };
        let value = self.at(p)?;
        let delta = 5.0_f64.min(time.max(0.0));
        let velocity = if delta > 0.0 && time < self.duration {
            (value - self.at((time - delta) / self.duration)?) * 1000.0 / delta
        } else {
            0.0
        };
        finite(velocity)?;
        Ok(Sample {
            value,
            velocity,
            done: time >= self.duration,
        })
    }
    pub(crate) fn mirrored(&self) -> Self {
        let mut mirrored = self.clone();
        for (output, input) in mirrored.knots.iter_mut().zip(self.knots.iter().rev()) {
            output.value = input.value;
        }
        mirrored
    }
}
