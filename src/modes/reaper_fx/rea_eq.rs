use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST: ReaEQ (Cockos)";

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    FreqLowShelf(BoundParam<f32>),
    GainLowShelf(BoundParam<f32>),
    BWLowShelf(BoundParam<f32>),
    FreqBand2(BoundParam<f32>),
    GainBand2(BoundParam<f32>),
    BWBand2(BoundParam<f32>),
    FreqBand3(BoundParam<f32>),
    GainBand3(BoundParam<f32>),
    BWBand3(BoundParam<f32>),
    FreqHighShelf4(BoundParam<f32>),
    GainHighShelf4(BoundParam<f32>),
    BWHighShelf4(BoundParam<f32>),
    FreqHighPass5(BoundParam<f32>),
    GainHighPass5(BoundParam<f32>),
    BWHighPass5(BoundParam<f32>),
    GlobalGain(BoundParam<f32>),
    Bypass(BoundParam<f32>),
    Wet(BoundParam<f32>),
    Delta(BoundParam<f32>),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::FreqLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GainLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::BWLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::FreqBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GainBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::BWBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::FreqBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GainBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::BWBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::FreqHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GainHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::BWHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::FreqHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GainHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::BWHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::GlobalGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::FreqLowShelf(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        1 => Some(Param::GainLowShelf(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        2 => Some(Param::BWLowShelf(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        3 => Some(Param::FreqBand2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::GainBand2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => Some(Param::BWBand2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        6 => Some(Param::FreqBand3(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        7 => Some(Param::GainBand3(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        8 => Some(Param::BWBand3(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        9 => Some(Param::FreqHighShelf4(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        10 => Some(Param::GainHighShelf4(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        11 => Some(Param::BWHighShelf4(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        12 => Some(Param::FreqHighPass5(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        13 => Some(Param::GainHighPass5(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        14 => Some(Param::BWHighPass5(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        15 => Some(Param::GlobalGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        16 => Some(Param::Bypass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        17 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        18 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
