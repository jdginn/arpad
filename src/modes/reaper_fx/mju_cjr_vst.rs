use uuid::Uuid;

use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: MJUCjr (Klanghelm)";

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
    VU,
    GR,
}
impl VuMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::VU => 0f32,
            Self::GR => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::VU
        } else {
            Self::GR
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

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Bypass2 {
    On,
    Off,
}
impl Bypass2 {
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
    Compress(f32),
    Makeup(f32),
    Timing(Timing),
    VuMode(VuMode),
    Bypass(Bypass),
    Bypass2(Bypass2),
    Bypass3(f32),
    Wet(f32),
    Delta(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ParamFormatted {
    Compress(String),
    Makeup(String),
    Timing(String),
    VuMode(String),
    Bypass(String),
    Bypass2(String),
    Bypass3(String),
    Wet(String),
    Delta(String),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Compress(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value,
        }
        .into(),
        Param::Makeup(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value,
        }
        .into(),
        Param::Timing(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.to_raw(),
        }
        .into(),
        Param::VuMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.to_raw(),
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
            value: value.to_raw(),
        }
        .into(),
        Param::Bypass3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Compress(msg.value)),
        1 => Some(Param::Makeup(msg.value)),
        2 => Timing::from_raw(msg.value).map(Param::Timing),
        3 => Some(Param::VuMode(VuMode::from_raw(msg.value))),
        4 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        5 => Some(Param::Bypass2(Bypass2::from_raw(msg.value))),
        6 => Some(Param::Bypass3(msg.value)),
        7 => Some(Param::Wet(msg.value)),
        8 => Some(Param::Delta(msg.value)),
        _ => None,
    }
}
pub fn decode_formatted_trackmsg(msg: track::FXParamValueFormatted) -> Option<ParamFormatted> {
    match msg.param_index {
        0 => Some(ParamFormatted::Compress(msg.formatted_value)),
        1 => Some(ParamFormatted::Makeup(msg.formatted_value)),
        2 => Some(ParamFormatted::Timing(msg.formatted_value)),
        3 => Some(ParamFormatted::VuMode(msg.formatted_value)),
        4 => Some(ParamFormatted::Bypass(msg.formatted_value)),
        5 => Some(ParamFormatted::Bypass2(msg.formatted_value)),
        6 => Some(ParamFormatted::Bypass3(msg.formatted_value)),
        7 => Some(ParamFormatted::Wet(msg.formatted_value)),
        8 => Some(ParamFormatted::Delta(msg.formatted_value)),
        _ => None,
    }
}
