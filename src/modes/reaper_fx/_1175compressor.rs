use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "JS: 1175 Compressor";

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
            Self::BlownCapacitor4 => 0f32,
            Self::BlownCapacitor8 => 1f32,
            Self::BlownCapacitor12 => 2f32,
            Self::BlownCapacitor20 => 3f32,
            Self::BlownCapacitorAll => 4f32,
            Self::_4 => 5f32,
            Self::_8 => 6f32,
            Self::_12 => 7f32,
            Self::_20 => 8f32,
            Self::All => 9f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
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

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Threshold(BoundParam<f32>),
    Ratio(BoundParam<Ratio>),
    Gain(BoundParam<f32>),
    Attack(BoundParam<f32>),
    Release(BoundParam<f32>),
    Mix(BoundParam<f32>),
    Bypass(BoundParam<f32>),
    Wet(BoundParam<f32>),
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
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Mix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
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
        1 => {
            if let Some(value) = Ratio::from_raw(msg.value) {
                Some(Param::Ratio(BoundParam::<Ratio> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        2 => Some(Param::Gain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        3 => Some(Param::Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => Some(Param::Mix(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        6 => Some(Param::Bypass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        7 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        8 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
