//! Configuration-time distance plans from Motion's utils/stagger.ts.
use crate::{Ease, Error, finite};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum StaggerOrigin {
    #[default]
    First,
    Last,
    Center,
    Edges,
    Random,
    Index(f64),
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaggerOptions {
    pub start_delay: f64,
    pub from: StaggerOrigin,
    pub ease: Option<Ease>,
    pub grid: Option<[usize; 2]>,
}
/// Cached distances for one ordered child count. Randomness is injected once at configuration;
/// evaluating delays never reshuffles the group or reads a platform random source.
#[derive(Clone, Debug, PartialEq)]
pub struct Stagger {
    interval: f64,
    options: StaggerOptions,
    distances: Vec<f64>,
    normalization: f64,
}
impl Stagger {
    pub fn new(interval: f64, count: usize, options: StaggerOptions) -> Result<Self, Error> {
        Self::prepare(interval, count, options, None)
    }
    pub fn with_random(
        interval: f64,
        count: usize,
        options: StaggerOptions,
        random: &mut dyn FnMut() -> f64,
    ) -> Result<Self, Error> {
        Self::prepare(interval, count, options, Some(random))
    }
    fn prepare(
        interval: f64,
        count: usize,
        options: StaggerOptions,
        mut random: Option<&mut dyn FnMut() -> f64>,
    ) -> Result<Self, Error> {
        finite(interval)?;
        finite(options.start_delay)?;
        if let Some(ease) = options.ease {
            ease.validate()?;
        }
        if let StaggerOrigin::Index(index) = options.from {
            finite(index)?;
        }
        if count == 0
            || options.grid.is_some_and(|[columns, _]| columns == 0)
            || options.from == StaggerOrigin::Random && random.is_none()
        {
            return Err(Error::InvalidBounds);
        }
        let [columns, rows] = options
            .grid
            .map_or([f64::INFINITY, 1.0], |[columns, rows]| {
                [columns as f64, rows as f64]
            });
        let last_x = columns.min(count as f64) - 1.0;
        let last_y = rows.max((count as f64 / columns).ceil()) - 1.0;
        let (origin_x, origin_y) = if let StaggerOrigin::Index(index) = options.from {
            (index % columns, (index / columns).floor())
        } else {
            let scale = match options.from {
                StaggerOrigin::First => 0.0,
                StaggerOrigin::Last => 1.0,
                _ => 0.5,
            };
            (last_x * scale, last_y * scale)
        };
        let mut distances = Vec::new();
        distances
            .try_reserve_exact(count)
            .map_err(|_| Error::InvalidBounds)?;
        for index in 0..count {
            let x = index as f64 % columns;
            let y = (index as f64 / columns).floor();
            if options.from == StaggerOrigin::Random {
                let random = finite(random.as_mut().unwrap()())?;
                if !(0.0..1.0).contains(&random) {
                    return Err(Error::InvalidBounds);
                }
                let slot = (random * (index + 1) as f64).floor() as usize;
                distances.push(if slot == index {
                    index as f64
                } else {
                    distances[slot]
                });
                distances[slot] = index as f64;
            } else {
                let edge_x = x.min(last_x - x);
                let edge_y = y.min(last_y - y);
                distances.push(finite(if options.from == StaggerOrigin::Edges {
                    (if last_x != 0.0 { edge_x } else { edge_y }).min(if last_y != 0.0 {
                        edge_y
                    } else {
                        edge_x
                    })
                } else {
                    (x - origin_x).hypot(y - origin_y)
                })?);
            }
        }
        // Root cause: the one-dimensional source normalizes easing by total, even when
        // the furthest actual distance is total - 1 (or a centered half-distance).
        let normalization = if options.grid.is_some() {
            distances.iter().copied().fold(0.0, f64::max)
        } else {
            count as f64
        };
        Ok(Self {
            interval,
            options,
            distances,
            normalization,
        })
    }
    pub fn delay(&self, index: usize) -> Result<f64, Error> {
        let distance = *self.distances.get(index).ok_or(Error::InvalidBounds)?;
        let mut delay = finite(self.interval * distance)?;
        let maximum = finite(self.interval * self.normalization)?;
        if let Some(ease) = self.options.ease.filter(|_| maximum != 0.0) {
            delay = finite(ease.sample(delay / maximum)? * maximum)?;
        }
        finite(self.options.start_delay + delay)
    }
    pub fn len(&self) -> usize {
        self.distances.len()
    }
    pub fn is_empty(&self) -> bool {
        self.distances.is_empty()
    }
}
