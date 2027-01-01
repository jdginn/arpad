use uuid::Uuid;

use crate::fx::channel_strip_adapters::FxAdapterTyped;
use crate::modes::bound_param::{Kind, ParamKind};
use crate::track;
use crate::widget::EncoderTurn;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST: ReaComp (Cockos)";

pub type Threshold = f32;

pub type Ratio = f32;

pub type Attack = f32;

pub type Release = f32;

pub type PreComp = f32;

pub type Resvd = f32;

pub type Lowpass = f32;

pub type Hipass = f32;

pub type SignIn = f32;

pub type AudIn = f32;

pub type Dry = f32;

pub type Wet = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum FilterPreview {
    _1,
    _0,
}
impl FilterPreview {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_1 => 0.0,
            Self::_0 => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::_0
        } else {
            Self::_1
        }
    }
}

impl Kind for FilterPreview {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type RMSSize = f32;

pub type Knee = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum AutoMakeUpGain {
    _1,
    _0,
}
impl AutoMakeUpGain {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_1 => 0.0,
            Self::_0 => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::_0
        } else {
            Self::_1
        }
    }
}

impl Kind for AutoMakeUpGain {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::_1 => 0.0,
            Self::_0 => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::_0
        } else {
            Self::_1
        }
    }
}

impl Kind for AutoRelease {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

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
            Self::_000 => 0f32 / 4f32,
            Self::_025 => 1f32 / 4f32,
            Self::_050 => 2f32 / 4f32,
            Self::_075 => 3f32 / 4f32,
            Self::_100 => 4f32 / 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 4f32).round() as isize;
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

impl Kind for LegacyAttackKneeOptions {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type DeprecatedBrokenAntiAlias = f32;

pub type MultichannelMode = f32;

pub type MeteringIndex = f32;

pub type ReaperBypass = f32;

pub type ReaperWet = f32;

pub type ReaperDelta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Threshold(Threshold),
    Ratio(Ratio),
    Attack(Attack),
    Release(Release),
    PreComp(PreComp),
    Resvd(Resvd),
    Lowpass(Lowpass),
    Hipass(Hipass),
    SignIn(SignIn),
    AudIn(AudIn),
    Dry(Dry),
    Wet(Wet),
    FilterPreview(FilterPreview),
    RMSSize(RMSSize),
    Knee(Knee),
    AutoMakeUpGain(AutoMakeUpGain),
    AutoRelease(AutoRelease),
    LegacyAttackKneeOptions(LegacyAttackKneeOptions),
    DeprecatedBrokenAntiAlias(DeprecatedBrokenAntiAlias),
    MultichannelMode(MultichannelMode),
    MeteringIndex(MeteringIndex),
    ReaperBypass(ReaperBypass),
    ReaperWet(ReaperWet),
    ReaperDelta(ReaperDelta),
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
        Param::ReaperBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperWet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperDelta(value) => track::FXParamValue {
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
        21 => Some(Param::ReaperBypass(msg.value)),
        22 => Some(Param::ReaperWet(msg.value)),
        23 => Some(Param::ReaperDelta(msg.value)),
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
