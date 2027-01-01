use uuid::Uuid;

use crate::fx::channel_strip_adapters::FxAdapterTyped;
use crate::modes::bound_param::{Kind, ParamKind};
use crate::track;
use crate::widget::EncoderTurn;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "JS: 1175 Compressor";

pub type Threshold = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Ratio {
    BlownCapacitor4,
    BlownCapacitor8,
    BlownCapacitor12,
    BlownCapacitor20,
    BlownCapacitorAll,
    _4,
    _8,
    _12,
    _20,
    All,
}
impl Ratio {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::BlownCapacitor4 => 0f32 / 9f32,
            Self::BlownCapacitor8 => 1f32 / 9f32,
            Self::BlownCapacitor12 => 2f32 / 9f32,
            Self::BlownCapacitor20 => 3f32 / 9f32,
            Self::BlownCapacitorAll => 4f32 / 9f32,
            Self::_4 => 5f32 / 9f32,
            Self::_8 => 6f32 / 9f32,
            Self::_12 => 7f32 / 9f32,
            Self::_20 => 8f32 / 9f32,
            Self::All => 9f32 / 9f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 9f32).round() as isize;
        match rounded {
            0 => Some(Self::BlownCapacitor4),
            1 => Some(Self::BlownCapacitor8),
            2 => Some(Self::BlownCapacitor12),
            3 => Some(Self::BlownCapacitor20),
            4 => Some(Self::BlownCapacitorAll),
            5 => Some(Self::_4),
            6 => Some(Self::_8),
            7 => Some(Self::_12),
            8 => Some(Self::_20),
            9 => Some(Self::All),
            _ => None,
        }
    }
}

impl Kind for Ratio {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Gain = f32;

pub type Attack = f32;

pub type Release = f32;

pub type Mix = f32;

pub type ReaperBypass = f32;

pub type ReaperWet = f32;

pub type ReaperDelta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Threshold(Threshold),
    Ratio(Ratio),
    Gain(Gain),
    Attack(Attack),
    Release(Release),
    Mix(Mix),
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
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Mix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperWet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperDelta(value) => track::FXParamValue {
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
        0 => Some(Param::Threshold(msg.value)),
        1 => {
            if let Some(value) = Ratio::from_raw(msg.value) {
                Some(Param::Ratio(value))
            } else {
                None
            }
        }
        2 => Some(Param::Gain(msg.value)),
        3 => Some(Param::Attack(msg.value)),
        4 => Some(Param::Release(msg.value)),
        5 => Some(Param::Mix(msg.value)),
        6 => Some(Param::ReaperBypass(msg.value)),
        7 => Some(Param::ReaperWet(msg.value)),
        8 => Some(Param::ReaperDelta(msg.value)),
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
