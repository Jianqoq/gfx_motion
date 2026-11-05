//! Per-property priority resolution from Motion's variantPriorityOrder.
use crate::{Error, finite};
use std::collections::BTreeMap;
mod resolver;
pub use resolver::{
    DynamicVariants, VariantData, VariantInputs, VariantResolver, resolve_variants_with,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Property {
    X,
    Y,
    ScaleX,
    ScaleY,
    Rotate,
    Opacity,
    Width,
    Height,
    BorderRadius,
    Blur,
    PathLength,
    PathOffset,
    PathSpacing,
}
impl Property {
    pub fn name(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::ScaleX => "scaleX",
            Self::ScaleY => "scaleY",
            Self::Rotate => "rotate",
            Self::Opacity => "opacity",
            Self::Width => "width",
            Self::Height => "height",
            Self::BorderRadius => "borderRadius",
            Self::Blur => "blur",
            Self::PathLength => "pathLength",
            Self::PathOffset => "pathOffset",
            Self::PathSpacing => "pathSpacing",
        }
    }
    pub fn initial(self) -> f64 {
        match self {
            Self::ScaleX | Self::ScaleY | Self::Opacity | Self::PathLength | Self::PathSpacing => {
                1.0
            }
            _ => 0.0,
        }
    }
    pub fn affects_layout(self) -> bool {
        matches!(self, Self::Width | Self::Height)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visual(pub BTreeMap<Property, f64>);
pub fn visual() -> Visual {
    Visual::default()
}
impl Visual {
    pub fn set(mut self, property: Property, value: f64) -> Self {
        self.0.insert(property, value);
        self
    }
    pub fn x(self, v: f64) -> Self {
        self.set(Property::X, v)
    }
    pub fn y(self, v: f64) -> Self {
        self.set(Property::Y, v)
    }
    pub fn opacity(self, v: f64) -> Self {
        self.set(Property::Opacity, v)
    }
    pub fn scale(self, v: f64) -> Self {
        self.scale_x(v).scale_y(v)
    }
    pub fn scale_x(self, v: f64) -> Self {
        self.set(Property::ScaleX, v)
    }
    pub fn scale_y(self, v: f64) -> Self {
        self.set(Property::ScaleY, v)
    }
    pub fn rotate(self, v: f64) -> Self {
        self.set(Property::Rotate, v)
    }
    pub fn validate(&self) -> Result<(), Error> {
        for value in self.0.values() {
            finite(*value)?;
        }
        Ok(())
    }
    pub fn get(&self, property: Property) -> f64 {
        self.0
            .get(&property)
            .copied()
            .unwrap_or_else(|| property.initial())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnimationType {
    Animate,
    InView,
    Focus,
    Hover,
    Tap,
    Drag,
    Exit,
}
#[derive(Clone, Debug, Default)]
pub struct VariantState {
    base: Visual,
    layers: BTreeMap<AnimationType, (bool, Visual)>,
}
impl VariantState {
    pub fn new(base: Visual) -> Result<Self, Error> {
        base.validate()?;
        Ok(Self {
            base,
            layers: BTreeMap::new(),
        })
    }
    pub fn set(&mut self, kind: AnimationType, active: bool, target: Visual) -> Result<(), Error> {
        target.validate()?;
        self.layers.insert(kind, (active, target));
        Ok(())
    }
    pub fn activate(&mut self, kind: AnimationType, active: bool) {
        if let Some(layer) = self.layers.get_mut(&kind) {
            layer.0 = active;
        }
    }
    pub fn resolve(&self) -> Visual {
        let mut target = self.base.clone();
        for (active, visual) in self.layers.values() {
            if *active {
                target.0.extend(&visual.0);
            }
        }
        target
    }
}
pub type Variants = BTreeMap<String, Visual>;

pub type VariantLabels = BTreeMap<AnimationType, Vec<String>>;
/// Native tree propagation carries labels and active states, never resolved parent values.
/// Each descendant resolves these labels against its own variant definitions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VariantContext {
    pub initial: Option<Vec<String>>,
    pub labels: VariantLabels,
    pub active: std::collections::BTreeSet<AnimationType>,
}
impl VariantContext {
    pub fn extend(
        &mut self,
        labels: &VariantLabels,
        initial: Option<&[String]>,
        active: &std::collections::BTreeSet<AnimationType>,
        inherit: bool,
    ) {
        // The closest controlling node replaces the context as a whole. Accumulating labels
        // from outer controllers leaks their gestures/exit targets through a nested scope.
        if !inherit || !labels.is_empty() || initial.is_some() {
            *self = Self::default();
        }
        self.labels.extend(labels.clone());
        if let Some(initial) = initial {
            self.initial = Some(initial.to_owned());
        }
        self.active.extend(active);
    }
}
/// Ordered label arrays merge per property; unknown labels contribute no target, as upstream.
pub fn resolve_variants(variants: &Variants, labels: &[String]) -> Result<Visual, Error> {
    let mut target = visual();
    for label in labels {
        if let Some(variant) = variants.get(label) {
            variant.validate()?;
            target.0.extend(&variant.0);
        }
    }
    Ok(target)
}
