use uuid::Uuid;

use crate::modes::bound_param::{Kind, ParamKind};
use crate::modes::reaper_fx_adapters::FxAdapterTyped;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: MJUCjr (Klanghelm)";

pub type Compress = f32;

pub type Makeup = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Timing {
    Fast,
    Slow,
    Auto,
}
impl Timing {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Fast => 0f32 / 2f32,
            Self::Slow => 1f32 / 2f32,
            Self::Auto => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Fast),
            1 => Some(Self::Slow),
            2 => Some(Self::Auto),
            _ => None,
        }
    }
}

impl Kind for Timing {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::GR
        } else {
            Self::VU
        }
    }
}

impl Kind for VuMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Bypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Bypass2 {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Bypass3 = f32;

pub type Wet = f32;

pub type Delta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Compress(Compress),
    Makeup(Makeup),
    Timing(Timing),
    VuMode(VuMode),
    Bypass(Bypass),
    Bypass2(Bypass2),
    Bypass3(Bypass3),
    Wet(Wet),
    Delta(Delta),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Compress(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Makeup(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Timing(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::VuMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Compress(msg.value)),
        1 => Some(Param::Makeup(msg.value)),
        2 => {
            if let Some(value) = Timing::from_raw(msg.value) {
                Some(Param::Timing(value))
            } else {
                None
            }
        }
        3 => Some(Param::VuMode(VuMode::from_raw(msg.value))),
        4 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        5 => Some(Param::Bypass2(Bypass2::from_raw(msg.value))),
        6 => Some(Param::Bypass3(msg.value)),
        7 => Some(Param::Wet(msg.value)),
        8 => Some(Param::Delta(msg.value)),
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
