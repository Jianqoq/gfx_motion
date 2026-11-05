//! Per-property priority resolution from Motion's variantPriorityOrder.
use crate::{Error, finite};
use std::collections::BTreeMap;
mod orchestration;
mod resolver;
pub use orchestration::{ChildrenTiming, OrchestrationAction, OrchestrationRun, When};
pub use resolver::{
    DynamicVariants, VariantData, VariantInputs, VariantResolver, resolve_variants_with,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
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
    BorderTopLeftRadius,
    BorderTopRightRadius,
    BorderBottomLeftRadius,
    BorderBottomRightRadius,
    PaddingLeft,
    PaddingRight,
    PaddingTop,
    PaddingBottom,
    MarginLeft,
    MarginRight,
    MarginTop,
    MarginBottom,
    GapX,
    GapY,
    BackdropBlur,
}
impl Property {
    pub const ALL: [Self; 28] = [
        Self::X,
        Self::Y,
        Self::ScaleX,
        Self::ScaleY,
        Self::Rotate,
        Self::Opacity,
        Self::Width,
        Self::Height,
        Self::BorderRadius,
        Self::Blur,
        Self::PathLength,
        Self::PathOffset,
        Self::PathSpacing,
        Self::BorderTopLeftRadius,
        Self::BorderTopRightRadius,
        Self::BorderBottomLeftRadius,
        Self::BorderBottomRightRadius,
        Self::PaddingLeft,
        Self::PaddingRight,
        Self::PaddingTop,
        Self::PaddingBottom,
        Self::MarginLeft,
        Self::MarginRight,
        Self::MarginTop,
        Self::MarginBottom,
        Self::GapX,
        Self::GapY,
        Self::BackdropBlur,
    ];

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
            Self::BorderTopLeftRadius => "borderTopLeftRadius",
            Self::BorderTopRightRadius => "borderTopRightRadius",
            Self::BorderBottomLeftRadius => "borderBottomLeftRadius",
            Self::BorderBottomRightRadius => "borderBottomRightRadius",
            Self::PaddingLeft => "paddingLeft",
            Self::PaddingRight => "paddingRight",
            Self::PaddingTop => "paddingTop",
            Self::PaddingBottom => "paddingBottom",
            Self::MarginLeft => "marginLeft",
            Self::MarginRight => "marginRight",
            Self::MarginTop => "marginTop",
            Self::MarginBottom => "marginBottom",
            Self::GapX => "columnGap",
            Self::GapY => "rowGap",
            Self::BackdropBlur => "backdropBlur",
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
        matches!(
            self,
            Self::Width
                | Self::Height
                | Self::PaddingLeft
                | Self::PaddingRight
                | Self::PaddingTop
                | Self::PaddingBottom
                | Self::MarginLeft
                | Self::MarginRight
                | Self::MarginTop
                | Self::MarginBottom
                | Self::GapX
                | Self::GapY
        )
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
    pub fn width(self, value: f64) -> Self {
        self.set(Property::Width, value)
    }
    pub fn height(self, value: f64) -> Self {
        self.set(Property::Height, value)
    }
    pub fn border_radius(self, value: f64) -> Self {
        self.set(Property::BorderRadius, value)
    }
    pub fn backdrop_blur(self, value: f64) -> Self {
        self.set(Property::BackdropBlur, value)
    }
    pub fn blur(self, value: f64) -> Self {
        self.set(Property::Blur, value)
    }
    pub fn path_length(self, value: f64) -> Self {
        self.set(Property::PathLength, value)
    }
    pub fn path_offset(self, value: f64) -> Self {
        self.set(Property::PathOffset, value)
    }
    pub fn path_spacing(self, value: f64) -> Self {
        self.set(Property::PathSpacing, value)
    }
    pub fn padding_left(self, value: f64) -> Self {
        self.set(Property::PaddingLeft, value)
    }
    pub fn padding_right(self, value: f64) -> Self {
        self.set(Property::PaddingRight, value)
    }
    pub fn padding_top(self, value: f64) -> Self {
        self.set(Property::PaddingTop, value)
    }
    pub fn padding_bottom(self, value: f64) -> Self {
        self.set(Property::PaddingBottom, value)
    }
    pub fn margin_left(self, value: f64) -> Self {
        self.set(Property::MarginLeft, value)
    }
    pub fn margin_right(self, value: f64) -> Self {
        self.set(Property::MarginRight, value)
    }
    pub fn margin_top(self, value: f64) -> Self {
        self.set(Property::MarginTop, value)
    }
    pub fn margin_bottom(self, value: f64) -> Self {
        self.set(Property::MarginBottom, value)
    }
    pub fn gap_x(self, value: f64) -> Self {
        self.set(Property::GapX, value)
    }
    pub fn gap_y(self, value: f64) -> Self {
        self.set(Property::GapY, value)
    }
    pub fn padding(self, value: f64) -> Self {
        self.padding_left(value)
            .padding_right(value)
            .padding_top(value)
            .padding_bottom(value)
    }
    pub fn margin(self, value: f64) -> Self {
        self.margin_left(value)
            .margin_right(value)
            .margin_top(value)
            .margin_bottom(value)
    }
    pub fn gap(self, value: f64) -> Self {
        self.gap_x(value).gap_y(value)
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
    pub block_initial: bool,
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
