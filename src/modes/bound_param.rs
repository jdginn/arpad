pub trait Formatted {
    fn formatted(&self) -> Option<String>;
}

/// A parameter value with optional formatted display.
/// Raw can go upstream; Formatted is display-only.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundParam<P> {
    pub raw: P,
    pub formatted: Option<String>,
}

impl<P> BoundParam<P> {
    pub fn raw_only(raw: P) -> Self {
        BoundParam {
            raw,
            formatted: None,
        }
    }

    pub fn with_formatted(raw: P, formatted: Option<String>) -> Self {
        BoundParam { raw, formatted }
    }
}

impl<P> Formatted for BoundParam<P> {
    fn formatted(&self) -> Option<String> {
        self.formatted.clone()
    }
}

/// Internal trait implemented once for each extractable target type.
pub trait TryExtractImpl<T> {
    fn try_extract_impl(&self) -> Option<BoundParam<T>>;
}

/// Ergonomic public API.
pub trait TryExtract {
    fn try_extract<T>(&self) -> Option<BoundParam<T>>
    where
        Self: TryExtractImpl<T>,
    {
        <Self as TryExtractImpl<T>>::try_extract_impl(self)
    }
}

impl<M> TryExtract for M {}

pub trait TryExtractLeaf<T> {
    fn try_extract_leaf(&self) -> Option<T>;
}

pub enum ParamKind {
    Continuous,
    Toggle,
    Enum,
}

pub trait Kind {
    fn kind(&self) -> ParamKind;
}

impl Kind for f32 {
    fn kind(&self) -> ParamKind {
        ParamKind::Continuous
    }
}
