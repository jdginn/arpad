use uuid::Uuid;

use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "AU: MJUCjr (Klanghelm)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Timing {
    Fast,
    Slow,
    Auto,
}
impl Timing {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Fast => 0f32,
            Self::Slow => 1f32,
            Self::Auto => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Fast),
            1 => Some(Self::Slow),
            2 => Some(Self::Auto),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum VuMode {
    GR,
    VU,
}
impl VuMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::GR => 0f32,
            Self::VU => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::GR),
            1 => Some(Self::VU),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Bypass {
    On,
    Off,
}
impl Bypass {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0f32,
            Self::Off => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::On
        } else {
            Self::Off
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Param {
    Makeup(f32),
    Timing(Timing),
    VuMode(VuMode),
    Compress(f32),
    Bypass(Bypass),
    Bypass2(f32),
    Wet(f32),
    Delta(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ParamFormatted {
    Makeup(String),
    Timing(String),
    VuMode(String),
    Compress(String),
    Bypass(String),
    Bypass2(String),
    Wet(String),
    Delta(String),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Makeup(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value,
        }
        .into(),
        Param::Timing(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.to_raw(),
        }
        .into(),
        Param::VuMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.to_raw(),
        }
        .into(),
        Param::Compress(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.to_raw(),
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Makeup(msg.value)),
        1 => Timing::from_raw(msg.value).map(Param::Timing),
        2 => VuMode::from_raw(msg.value).map(Param::VuMode),
        3 => Some(Param::Compress(msg.value)),
        4 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        5 => Some(Param::Bypass2(msg.value)),
        6 => Some(Param::Wet(msg.value)),
        7 => Some(Param::Delta(msg.value)),
        _ => None,
    }
}
pub fn decode_formatted_trackmsg(msg: track::FXParamValueFormatted) -> Option<ParamFormatted> {
    match msg.param_index {
        0 => Some(ParamFormatted::Makeup(msg.formatted_value)),
        1 => Some(ParamFormatted::Timing(msg.formatted_value)),
        2 => Some(ParamFormatted::VuMode(msg.formatted_value)),
        3 => Some(ParamFormatted::Compress(msg.formatted_value)),
        4 => Some(ParamFormatted::Bypass(msg.formatted_value)),
        5 => Some(ParamFormatted::Bypass2(msg.formatted_value)),
        6 => Some(ParamFormatted::Wet(msg.formatted_value)),
        7 => Some(ParamFormatted::Delta(msg.formatted_value)),
        _ => None,
    }
}
