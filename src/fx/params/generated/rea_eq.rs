use uuid::Uuid;

use crate::fx::channel_strip_adapters::FxAdapterTyped;
use crate::modes::bound_param::{Kind, ParamKind};
use crate::track;
use crate::widget::EncoderTurn;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST: ReaEQ (Cockos)";

pub type FreqLowShelf = f32;

pub type GainLowShelf = f32;

pub type BWLowShelf = f32;

pub type FreqBand2 = f32;

pub type GainBand2 = f32;

pub type BWBand2 = f32;

pub type FreqBand3 = f32;

pub type GainBand3 = f32;

pub type BWBand3 = f32;

pub type FreqHighShelf4 = f32;

pub type GainHighShelf4 = f32;

pub type BWHighShelf4 = f32;

pub type FreqHighPass5 = f32;

pub type GainHighPass5 = f32;

pub type BWHighPass5 = f32;

pub type GlobalGain = f32;

pub type ReaperBypass = f32;

pub type ReaperWet = f32;

pub type ReaperDelta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    FreqLowShelf(FreqLowShelf),
    GainLowShelf(GainLowShelf),
    BWLowShelf(BWLowShelf),
    FreqBand2(FreqBand2),
    GainBand2(GainBand2),
    BWBand2(BWBand2),
    FreqBand3(FreqBand3),
    GainBand3(GainBand3),
    BWBand3(BWBand3),
    FreqHighShelf4(FreqHighShelf4),
    GainHighShelf4(GainHighShelf4),
    BWHighShelf4(BWHighShelf4),
    FreqHighPass5(FreqHighPass5),
    GainHighPass5(GainHighPass5),
    BWHighPass5(BWHighPass5),
    GlobalGain(GlobalGain),
    ReaperBypass(ReaperBypass),
    ReaperWet(ReaperWet),
    ReaperDelta(ReaperDelta),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::FreqLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GainLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::BWLowShelf(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::FreqBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GainBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::BWBand2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::FreqBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GainBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::BWBand3(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::FreqHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GainHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::BWHighShelf4(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::FreqHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GainHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::BWHighPass5(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::GlobalGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperWet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperDelta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::FreqLowShelf(msg.value)),
        1 => Some(Param::GainLowShelf(msg.value)),
        2 => Some(Param::BWLowShelf(msg.value)),
        3 => Some(Param::FreqBand2(msg.value)),
        4 => Some(Param::GainBand2(msg.value)),
        5 => Some(Param::BWBand2(msg.value)),
        6 => Some(Param::FreqBand3(msg.value)),
        7 => Some(Param::GainBand3(msg.value)),
        8 => Some(Param::BWBand3(msg.value)),
        9 => Some(Param::FreqHighShelf4(msg.value)),
        10 => Some(Param::GainHighShelf4(msg.value)),
        11 => Some(Param::BWHighShelf4(msg.value)),
        12 => Some(Param::FreqHighPass5(msg.value)),
        13 => Some(Param::GainHighPass5(msg.value)),
        14 => Some(Param::BWHighPass5(msg.value)),
        15 => Some(Param::GlobalGain(msg.value)),
        16 => Some(Param::ReaperBypass(msg.value)),
        17 => Some(Param::ReaperWet(msg.value)),
        18 => Some(Param::ReaperDelta(msg.value)),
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
