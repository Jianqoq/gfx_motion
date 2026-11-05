//! Function variants receive explicit snapshots; their custom payload has no UI dependency.
use super::{Variants, Visual};
use crate::Error;
use std::{any::Any, collections::BTreeMap, fmt, rc::Rc};

#[derive(Clone)]
pub struct VariantData(Rc<dyn Any>);
impl VariantData {
    pub fn new<T: Any>(value: T) -> Self {
        Self(Rc::new(value))
    }
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}
impl PartialEq for VariantData {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl fmt::Debug for VariantData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VariantData(..)")
    }
}

#[derive(Clone, Copy)]
pub struct VariantInputs<'a> {
    pub custom: Option<&'a VariantData>,
    pub current: &'a Visual,
    pub velocity: &'a Visual,
}
impl VariantInputs<'_> {
    pub fn custom<T: Any>(&self) -> Option<&T> {
        self.custom?.get()
    }
}
type Resolve = dyn for<'a> Fn(VariantInputs<'a>) -> Result<Visual, Error>;
#[derive(Clone)]
pub struct VariantResolver(Rc<Resolve>);
impl VariantResolver {
    pub fn new(
        resolve: impl for<'a> Fn(VariantInputs<'a>) -> Result<Visual, Error> + 'static,
    ) -> Self {
        Self(Rc::new(resolve))
    }
    pub fn resolve(&self, inputs: VariantInputs<'_>) -> Result<Visual, Error> {
        let resolved = (self.0)(inputs)?;
        resolved.validate()?;
        Ok(resolved)
    }
}
impl PartialEq for VariantResolver {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl fmt::Debug for VariantResolver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VariantResolver(..)")
    }
}
pub type DynamicVariants = BTreeMap<String, VariantResolver>;

pub fn resolve_variants_with(
    variants: &Variants,
    dynamic: &DynamicVariants,
    labels: &[String],
    inputs: VariantInputs<'_>,
) -> Result<Visual, Error> {
    let mut target = Visual::default();
    for label in labels {
        if let Some(resolve) = dynamic.get(label) {
            target.0.extend(resolve.resolve(inputs)?.0);
        } else if let Some(value) = variants.get(label) {
            value.validate()?;
            target.0.extend(&value.0);
        }
    }
    Ok(target)
}
