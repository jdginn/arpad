use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST: ReaComp (Cockos)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum LegacyAttackKneeOptions {
    _000,
    _025,
    _050,
    _075,
    _100,
}
impl LegacyAttackKneeOptions {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_000 => 0f32,
            Self::_025 => 1f32,
            Self::_050 => 2f32,
            Self::_075 => 3f32,
            Self::_100 => 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::_000),
            1 => Some(Self::_025),
            2 => Some(Self::_050),
            3 => Some(Self::_075),
            4 => Some(Self::_100),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum FilterPreview {
    _1,
    _0,
}
impl FilterPreview {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_1 => 0f32,
            Self::_0 => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::_1
        } else {
            Self::_0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum AutoMakeUpGain {
    _1,
    _0,
}
impl AutoMakeUpGain {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_1 => 0f32,
            Self::_0 => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::_1
        } else {
            Self::_0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum AutoRelease {
    _1,
    _0,
}
impl AutoRelease {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_1 => 0f32,
            Self::_0 => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::_1
        } else {
            Self::_0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Threshold(BoundParam<f32>),
    Ratio(BoundParam<f32>),
    Attack(BoundParam<f32>),
    Release(BoundParam<f32>),
    PreComp(BoundParam<f32>),
    Resvd(BoundParam<f32>),
    Lowpass(BoundParam<f32>),
    Hipass(BoundParam<f32>),
    SignIn(BoundParam<f32>),
    AudIn(BoundParam<f32>),
    Dry(BoundParam<f32>),
    Wet(BoundParam<f32>),
    FilterPreview(BoundParam<FilterPreview>),
    RMSSize(BoundParam<f32>),
    Knee(BoundParam<f32>),
    AutoMakeUpGain(BoundParam<AutoMakeUpGain>),
    AutoRelease(BoundParam<AutoRelease>),
    LegacyAttackKneeOptions(BoundParam<LegacyAttackKneeOptions>),
    DeprecatedBrokenAntiAlias(BoundParam<f32>),
    MultichannelMode(BoundParam<f32>),
    MeteringIndex(BoundParam<f32>),
    Bypass(BoundParam<f32>),
    Wet2(BoundParam<f32>),
    Delta(BoundParam<f32>),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::PreComp(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Resvd(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Lowpass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Hipass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::SignIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::AudIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Dry(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::FilterPreview(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::RMSSize(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Knee(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::AutoMakeUpGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AutoRelease(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LegacyAttackKneeOptions(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DeprecatedBrokenAntiAlias(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MultichannelMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MeteringIndex(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Threshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        1 => Some(Param::Ratio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        2 => Some(Param::Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        3 => Some(Param::Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::PreComp(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => Some(Param::Resvd(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        6 => Some(Param::Lowpass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        7 => Some(Param::Hipass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        8 => Some(Param::SignIn(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        9 => Some(Param::AudIn(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        10 => Some(Param::Dry(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        11 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        12 => Some(Param::FilterPreview(BoundParam::<FilterPreview> {
            raw: FilterPreview::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        13 => Some(Param::RMSSize(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        14 => Some(Param::Knee(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        15 => Some(Param::AutoMakeUpGain(BoundParam::<AutoMakeUpGain> {
            raw: AutoMakeUpGain::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        16 => Some(Param::AutoRelease(BoundParam::<AutoRelease> {
            raw: AutoRelease::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        17 => {
            if let Some(value) = LegacyAttackKneeOptions::from_raw(msg.value) {
                Some(Param::LegacyAttackKneeOptions(BoundParam::<
                    LegacyAttackKneeOptions,
                > {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        18 => Some(Param::DeprecatedBrokenAntiAlias(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        19 => Some(Param::MultichannelMode(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        20 => Some(Param::MeteringIndex(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        21 => Some(Param::Bypass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        22 => Some(Param::Wet2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        23 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
