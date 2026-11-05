use super::{
    Position,
    segment::{Prepared, SegmentOptions, SegmentTiming, ValueSegment},
    track::{Knot, TimelineTrack},
};
use crate::{Error, Generator, Sample, finite, interpolate::mix_number};
use std::collections::BTreeMap;

/// A configuration-time compiler. Later segments splice keyframes, rather than selecting clips.
/// Public timestamps are milliseconds. Planning retains upstream second-domain arithmetic:
/// changing units before multiplication moves discontinuous repeat boundaries by an ULP.
#[derive(Clone, Default)]
pub struct Sequence {
    tracks: BTreeMap<u64, Vec<Knot>>,
    labels: BTreeMap<String, f64>,
    previous_start: f64,
    previous_end: f64,
    base: f64,
    nested_end: Vec<f64>,
    duration: f64,
    compiled: Option<Vec<(u64, TimelineTrack)>>,
    output: Vec<(u64, Sample)>,
}
impl Sequence {
    pub fn track_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.tracks.keys().copied()
    }
    pub fn label(
        &mut self,
        name: impl Into<String>,
        position: Position,
    ) -> Result<&mut Self, Error> {
        let time = self.resolve(position)?;
        self.labels.insert(name.into(), time);
        Ok(self)
    }
    pub fn label_time(&self, name: &str) -> Option<f64> {
        self.labels.get(name).map(|time| time * 1000.0)
    }
    fn resolve(&self, position: Position) -> Result<f64, Error> {
        let seconds = finite(match position {
            Position::Absolute(time) => self.base + finite(time)? / 1000.0,
            Position::AfterPrevious(offset) => {
                finite(self.previous_end + finite(offset)? / 1000.0)?.max(0.0)
            }
            Position::WithPrevious(offset) => {
                finite(self.previous_start + finite(offset)? / 1000.0)?.max(0.0)
            }
            Position::Label(name, offset) => finite(
                self.labels.get(&name).ok_or(Error::InvalidTime)? + finite(offset)? / 1000.0,
            )?
            .max(0.0),
            Position::Text(text) => {
                if let Some(time) = self.labels.get(&text) {
                    *time
                } else if text == "<" {
                    self.previous_start
                } else if let Some(offset) = text.strip_prefix('<') {
                    finite(
                        self.previous_start
                            + finite(offset.parse::<f64>().map_err(|_| Error::InvalidTime)?)?
                                / 1000.0,
                    )?
                    .max(0.0)
                } else if text.starts_with(['+', '-']) {
                    finite(
                        self.previous_end
                            + finite(text.parse::<f64>().map_err(|_| Error::InvalidTime)?)?
                                / 1000.0,
                    )?
                    .max(0.0)
                } else {
                    text.char_indices()
                        .rev()
                        .find_map(|(index, ch)| {
                            if index == 0 || !matches!(ch, '+' | '-') {
                                return None;
                            }
                            if !text[index + 1..]
                                .bytes()
                                .all(|byte| byte.is_ascii_digit() || byte == b'.')
                            {
                                return None;
                            }
                            Some((
                                self.labels.get(&text[..index])?,
                                text[index..].parse::<f64>().ok()?,
                            ))
                        })
                        .map_or(self.previous_end, |(time, offset)| {
                            (time + offset / 1000.0).max(0.0)
                        })
                }
            }
        })?;
        finite(seconds * 1000.0)?;
        Ok(seconds)
    }
    pub fn add(
        &mut self,
        track: u64,
        generator: impl Into<Generator>,
        options: SegmentTiming,
        position: Position,
    ) -> Result<&mut Self, Error> {
        let prepared = Prepared::generator(generator.into())?.repeated(options)?;
        self.insert(track, prepared, options.delay, position)?;
        Ok(self)
    }
    pub fn keyframes(
        &mut self,
        track: u64,
        values: impl IntoIterator<Item = Option<f64>>,
        options: SegmentOptions,
        position: Position,
    ) -> Result<&mut Self, Error> {
        let prepared = Prepared::keyframes(values.into_iter().collect(), &options)?
            .repeated(options.timing)?;
        self.insert(track, prepared, options.timing.delay, position)?;
        Ok(self)
    }
    fn insert(
        &mut self,
        track: u64,
        prepared: Prepared,
        delay: f64,
        position: Position,
    ) -> Result<(), Error> {
        let cursor = self.resolve(position)?;
        let delay = finite(delay)? / 1000.0;
        let start = finite(cursor + delay)?;
        let end = finite(start + prepared.duration)?;
        finite(start * 1000.0)?;
        finite(end * 1000.0)?;
        let next = finite(cursor + finite(delay + prepared.duration)?.max(0.0))?;
        let knots: Result<Vec<_>, Error> = prepared
            .values
            .into_iter()
            .zip(prepared.times)
            .enumerate()
            .map(|(index, (value, time))| {
                Ok(Knot {
                    value,
                    at: finite(mix_number(start, end, time))?,
                    curve: prepared.ease[index % prepared.ease.len()].clone(),
                })
            })
            .collect();
        let knots = knots?;
        let track = self.tracks.entry(track).or_default();
        // Strict interior erasure keeps both boundary declarations and later original frames.
        track.retain(|knot| !(knot.at > start && knot.at < end));
        track.extend(knots);
        self.previous_start = cursor;
        self.previous_end = next;
        self.duration = self.duration.max(end);
        for nested in &mut self.nested_end {
            *nested = nested.max(self.previous_end);
        }
        self.compiled = None;
        Ok(())
    }
    pub fn parallel(
        &mut self,
        segments: impl IntoIterator<Item = ValueSegment>,
        position: Position,
    ) -> Result<&mut Self, Error> {
        let start = self.resolve(position)?;
        let mut candidate = self.clone();
        let mut end = start;
        for segment in segments {
            candidate.keyframes(
                segment.track,
                segment.values,
                segment.options,
                Position::Absolute((start - self.base) * 1000.0),
            )?;
            end = end.max(candidate.previous_end);
        }
        candidate.previous_start = start;
        candidate.previous_end = end;
        *self = candidate;
        Ok(self)
    }
    pub fn nested(
        &mut self,
        position: Position,
        build: impl FnOnce(&mut Self) -> Result<(), Error>,
    ) -> Result<&mut Self, Error> {
        let start = self.resolve(position)?;
        let mut candidate = self.clone();
        let base = candidate.base;
        candidate.base = start;
        candidate.previous_start = start;
        candidate.previous_end = start;
        candidate.nested_end.push(start);
        build(&mut candidate)?;
        candidate.previous_end = candidate.nested_end.pop().unwrap();
        candidate.previous_start = start;
        candidate.base = base;
        *self = candidate;
        Ok(self)
    }
    pub fn compile(
        &self,
        initial: &BTreeMap<u64, f64>,
    ) -> Result<Vec<(u64, TimelineTrack)>, Error> {
        self.tracks
            .iter()
            .map(|(key, knots)| {
                Ok((
                    *key,
                    TimelineTrack::compile(
                        knots.clone(),
                        self.duration,
                        initial.get(key).copied(),
                    )?,
                ))
            })
            .collect()
    }
    pub fn sample(&mut self, time: f64) -> Result<&[(u64, Sample)], Error> {
        finite(time)?;
        if self.compiled.is_none() {
            let compiled = self.compile(&BTreeMap::new())?;
            self.output = compiled
                .iter()
                .map(|(key, _)| (*key, Sample::default()))
                .collect();
            self.compiled = Some(compiled);
        }
        for ((_, track), (_, sample)) in self
            .compiled
            .as_mut()
            .unwrap()
            .iter_mut()
            .zip(&mut self.output)
        {
            *sample = track.sample(time)?;
        }
        Ok(&self.output)
    }
    pub fn duration(&self) -> f64 {
        self.duration * 1000.0
    }
}
