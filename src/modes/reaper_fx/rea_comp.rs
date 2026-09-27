use uuid::Uuid;

use crate::modes::reaper_fx_adapters::FxAdapterTyped;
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
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::PreComp(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Resvd(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Lowpass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Hipass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::SignIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::AudIn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Dry(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::FilterPreview(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::RMSSize(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Knee(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::AutoMakeUpGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AutoRelease(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LegacyAttackKneeOptions(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DeprecatedBrokenAntiAlias(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::MultichannelMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::MeteringIndex(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Wet2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value,
            formatted_value: None,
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
        17 => {
            if let Some(value) = LegacyAttackKneeOptions::from_raw(msg.value) {
                Some(Param::LegacyAttackKneeOptions(value))
            } else {
                None
            }
        }
        18 => Some(Param::DeprecatedBrokenAntiAlias(msg.value)),
        19 => Some(Param::MultichannelMode(msg.value)),
        20 => Some(Param::MeteringIndex(msg.value)),
        21 => Some(Param::Bypass(msg.value)),
        22 => Some(Param::Wet2(msg.value)),
        23 => Some(Param::Delta(msg.value)),
        _ => None,
    }
}
pub struct Adapter {}

impl FxAdapterTyped for Adapter {
    type Msg = Param;
    fn id(&self) -> &'static str {
        FX_NAME
    }
    fn fx_names(&self) -> &'static [&'static str] {
        &[FX_NAME]
    }
    fn to_track_typed(&self, track: Uuid, fx_index: i32, msg: Self::Msg) -> Vec<track::TrackMsg> {
        vec![encode_trackmsg(track, fx_index, msg)]
    }
    fn from_track_typed(&self, msg: track::FXParamValue) -> Vec<Self::Msg> {
        if let Some(param) = decode_trackmsg(msg) {
            vec![param]
        } else {
            vec![]
        }
    }
}
