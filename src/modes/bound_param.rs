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
        BoundParam {
            raw,
            formatted: formatted,
        }
    }
}

pub trait TryExtract<T> {
    fn try_extract(&self) -> Option<BoundParam<T>>;
}
