use uuid::Uuid;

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Param {
    Threshold(f32),
    Ratio(f32),
    Attack(f32),
    Release(f32),
    PreComp(f32),
    Resvd(f32),
    Lowpass(f32),
    Hipass(f32),
    SignIn(f32),
    AudIn(f32),
    Dry(f32),
    Wet(f32),
    FilterPreview(FilterPreview),
    RMSSize(f32),
    Knee(f32),
    AutoMakeUpGain(AutoMakeUpGain),
    AutoRelease(AutoRelease),
    LegacyAttackKneeOptions(LegacyAttackKneeOptions),
    DeprecatedBrokenAntiAlias(f32),
    MultichannelMode(f32),
    MeteringIndex(f32),
    Bypass(f32),
    Wet2(f32),
    Delta(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ParamFormatted {
    Threshold(String),
    Ratio(String),
    Attack(String),
    Release(String),
    PreComp(String),
    Resvd(String),
    Lowpass(String),
    Hipass(String),
    SignIn(String),
    AudIn(String),
    Dry(String),
    Wet(String),
    FilterPreview(String),
    RMSSize(String),
    Knee(String),
    AutoMakeUpGain(String),
    AutoRelease(String),
    LegacyAttackKneeOptions(String),
    DeprecatedBrokenAntiAlias(String),
    MultichannelMode(String),
    MeteringIndex(String),
    Bypass(String),
    Wet2(String),
    Delta(String),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value,
        }
        .into(),
        Param::Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value,
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value,
        }
        .into(),
        Param::PreComp(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value,
        }
        .into(),
        Param::Resvd(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value,
        }
        .into(),
        Param::Lowpass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value,
        }
        .into(),
        Param::Hipass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value,
        }
        .into(),
        Param::SignIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value,
        }
        .into(),
        Param::AudIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value,
        }
        .into(),
        Param::Dry(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value,
        }
        .into(),
        Param::FilterPreview(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
        }
        .into(),
        Param::RMSSize(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value,
        }
        .into(),
        Param::Knee(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value,
        }
        .into(),
        Param::AutoMakeUpGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
        }
        .into(),
        Param::AutoRelease(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.to_raw(),
        }
        .into(),
        Param::LegacyAttackKneeOptions(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
        }
        .into(),
        Param::DeprecatedBrokenAntiAlias(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value,
        }
        .into(),
        Param::MultichannelMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value,
        }
        .into(),
        Param::MeteringIndex(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value,
        }
        .into(),
        Param::Wet2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Threshold(msg.value)),
        1 => Some(Param::Ratio(msg.value)),
        2 => Some(Param::Attack(msg.value)),
        3 => Some(Param::Release(msg.value)),
        4 => Some(Param::PreComp(msg.value)),
        5 => Some(Param::Resvd(msg.value)),
        6 => Some(Param::Lowpass(msg.value)),
        7 => Some(Param::Hipass(msg.value)),
        8 => Some(Param::SignIn(msg.value)),
        9 => Some(Param::AudIn(msg.value)),
        10 => Some(Param::Dry(msg.value)),
        11 => Some(Param::Wet(msg.value)),
        12 => Some(Param::FilterPreview(FilterPreview::from_raw(msg.value))),
        13 => Some(Param::RMSSize(msg.value)),
        14 => Some(Param::Knee(msg.value)),
        15 => Some(Param::AutoMakeUpGain(AutoMakeUpGain::from_raw(msg.value))),
        16 => Some(Param::AutoRelease(AutoRelease::from_raw(msg.value))),
        17 => LegacyAttackKneeOptions::from_raw(msg.value).map(Param::LegacyAttackKneeOptions),
        18 => Some(Param::DeprecatedBrokenAntiAlias(msg.value)),
        19 => Some(Param::MultichannelMode(msg.value)),
        20 => Some(Param::MeteringIndex(msg.value)),
        21 => Some(Param::Bypass(msg.value)),
        22 => Some(Param::Wet2(msg.value)),
        23 => Some(Param::Delta(msg.value)),
        _ => None,
    }
}
pub fn decode_formatted_trackmsg(msg: track::FXParamValueFormatted) -> Option<ParamFormatted> {
    match msg.param_index {
        0 => Some(ParamFormatted::Threshold(msg.formatted_value)),
        1 => Some(ParamFormatted::Ratio(msg.formatted_value)),
        2 => Some(ParamFormatted::Attack(msg.formatted_value)),
        3 => Some(ParamFormatted::Release(msg.formatted_value)),
        4 => Some(ParamFormatted::PreComp(msg.formatted_value)),
        5 => Some(ParamFormatted::Resvd(msg.formatted_value)),
        6 => Some(ParamFormatted::Lowpass(msg.formatted_value)),
        7 => Some(ParamFormatted::Hipass(msg.formatted_value)),
        8 => Some(ParamFormatted::SignIn(msg.formatted_value)),
        9 => Some(ParamFormatted::AudIn(msg.formatted_value)),
        10 => Some(ParamFormatted::Dry(msg.formatted_value)),
        11 => Some(ParamFormatted::Wet(msg.formatted_value)),
        12 => Some(ParamFormatted::FilterPreview(msg.formatted_value)),
        13 => Some(ParamFormatted::RMSSize(msg.formatted_value)),
        14 => Some(ParamFormatted::Knee(msg.formatted_value)),
        15 => Some(ParamFormatted::AutoMakeUpGain(msg.formatted_value)),
        16 => Some(ParamFormatted::AutoRelease(msg.formatted_value)),
        17 => Some(ParamFormatted::LegacyAttackKneeOptions(msg.formatted_value)),
        18 => Some(ParamFormatted::DeprecatedBrokenAntiAlias(
            msg.formatted_value,
        )),
        19 => Some(ParamFormatted::MultichannelMode(msg.formatted_value)),
        20 => Some(ParamFormatted::MeteringIndex(msg.formatted_value)),
        21 => Some(ParamFormatted::Bypass(msg.formatted_value)),
        22 => Some(ParamFormatted::Wet2(msg.formatted_value)),
        23 => Some(ParamFormatted::Delta(msg.formatted_value)),
        _ => None,
    }
}
