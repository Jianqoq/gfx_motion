//! Motion's ordered shared-layout stack. Hosts retain snapshots and real owner lifetimes.
use crate::{
    Ease, Error, finite,
    interpolate::{mix_number, progress},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Promotion<K> {
    pub lead: K,
    pub previous: Option<K>,
}

#[derive(Clone, Debug)]
pub struct NodeStack<K> {
    members: Vec<K>,
    lead: Option<K>,
    previous_lead: Option<K>,
}
impl<K> Default for NodeStack<K> {
    fn default() -> Self {
        Self {
            members: Vec::new(),
            lead: None,
            previous_lead: None,
        }
    }
}
impl<K: Copy + Eq> NodeStack<K> {
    pub fn members(&self) -> &[K] {
        &self.members
    }
    pub fn lead(&self) -> Option<K> {
        self.lead
    }
    pub fn previous_lead(&self) -> Option<K> {
        self.previous_lead
    }

    pub fn add(&mut self, node: K) {
        if !self.members.contains(&node) {
            self.members.push(node);
        }
    }

    /// Called when adding a member, after the host has inspected connection/snapshot state.
    /// Current and previous leads retain their handoff even while logically disconnected.
    pub fn prune_disconnected(
        &mut self,
        added: K,
        mut without_snapshot: impl FnMut(K) -> bool,
    ) -> Vec<K> {
        let mut removed = Vec::new();
        for i in (0..self.members.len()).rev() {
            let node = self.members[i];
            if node != added
                && Some(node) != self.lead
                && Some(node) != self.previous_lead
                && without_snapshot(node)
            {
                removed.push(self.members.remove(i));
            }
        }
        removed
    }

    pub fn promote(&mut self, node: K) -> Option<Promotion<K>> {
        if self.lead == Some(node) {
            return None;
        }
        self.previous_lead = self.lead;
        self.lead = Some(node);
        Some(Promotion {
            lead: node,
            previous: self.previous_lead,
        })
    }

    pub fn remove(&mut self, node: K) -> Option<Promotion<K>> {
        self.members.retain(|&member| member != node);
        if self.previous_lead == Some(node) {
            self.previous_lead = None;
        }
        if self.lead == Some(node)
            && let Some(&previous) = self.members.last()
        {
            return self.promote(previous);
        }
        // The source keeps the last lead reference until its empty stack is discarded.
        None
    }

    pub fn relegate(
        &mut self,
        node: K,
        mut available: impl FnMut(K) -> bool,
    ) -> Option<Promotion<K>> {
        let index = self.members.iter().position(|&member| member == node)?;
        let previous = self.members[..index]
            .iter()
            .rev()
            .copied()
            .find(|&member| available(member))?;
        self.promote(previous)
    }
}

/// Shared-layout alpha curves from projection/animation/mix-values.ts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossfade {
    pub lead: f64,
    pub follow: f64,
}
impl Crossfade {
    pub fn sample(follow_opacity: f64, lead_opacity: f64, p: f64) -> Result<Self, Error> {
        finite(follow_opacity)?;
        finite(lead_opacity)?;
        finite(p)?;
        let compressed = |min, max| progress(min, max, p).clamp(0.0, 1.0);
        Ok(Self {
            lead: finite(mix_number(
                0.0,
                lead_opacity,
                Ease::CircOut.sample(compressed(0.0, 0.5))?,
            ))?,
            follow: finite(mix_number(follow_opacity, 0.0, compressed(0.5, 0.95)))?,
        })
    }
}

/// Rotation/skew values in mix-values.ts use direct numeric interpolation, including turns
/// crossing +/-180 degrees; choosing a shortest arc changes authored Motion semantics.
pub fn mix_angle(from: f64, to: f64, p: f64) -> Result<f64, Error> {
    finite(from)?;
    finite(to)?;
    finite(p)?;
    finite(from + (to - from) * p)
}
