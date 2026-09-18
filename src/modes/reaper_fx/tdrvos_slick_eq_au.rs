use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "AU: TDR VOS SlickEQ (Tokyo Dawn Labs)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum EQModel {
    American,
    British,
    German,
    Soviet,
}
impl EQModel {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::American => 0f32,
            Self::British => 1f32,
            Self::German => 2f32,
            Self::Soviet => 3f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::American),
            1 => Some(Self::British),
            2 => Some(Self::German),
            3 => Some(Self::Soviet),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum OUTStage {
    Linear,
    Silky,
    Mellow,
    Deep,
    Funky,
}
impl OUTStage {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Linear => 0f32,
            Self::Silky => 1f32,
            Self::Mellow => 2f32,
            Self::Deep => 3f32,
            Self::Funky => 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Linear),
            1 => Some(Self::Silky),
            2 => Some(Self::Mellow),
            3 => Some(Self::Deep),
            4 => Some(Self::Funky),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Mode {
    Mono,
    Stereo,
    Sum,
    Diff,
    Left,
    Right,
}
impl Mode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Mono => 0f32,
            Self::Stereo => 1f32,
            Self::Sum => 2f32,
            Self::Diff => 3f32,
            Self::Left => 4f32,
            Self::Right => 5f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Mono),
            1 => Some(Self::Stereo),
            2 => Some(Self::Sum),
            3 => Some(Self::Diff),
            4 => Some(Self::Left),
            5 => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Quality {
    Full,
    Eco,
    Live,
}
impl Quality {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Full => 0f32,
            Self::Eco => 1f32,
            Self::Live => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Full),
            1 => Some(Self::Eco),
            2 => Some(Self::Live),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum LOWShape {
    On,
    Off,
}
impl LOWShape {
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
pub enum HIGHShape {
    On,
    Off,
}
impl HIGHShape {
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
pub enum EQSat {
    On,
    Off,
}
impl EQSat {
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
pub enum LOWBypass {
    On,
    Off,
}
impl LOWBypass {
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
pub enum MIDBypass {
    On,
    Off,
}
impl MIDBypass {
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
pub enum HIGHBypass {
    On,
    Off,
}
impl HIGHBypass {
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
pub enum AutoGain {
    On,
    Off,
}
impl AutoGain {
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

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    LOWGain(BoundParam<f32>),
    LOWFreq(BoundParam<f32>),
    LOWShape(BoundParam<LOWShape>),
    MIDGain(BoundParam<f32>),
    MIDFreq(BoundParam<f32>),
    HIGHGain(BoundParam<f32>),
    HIGHFreq(BoundParam<f32>),
    HIGHShape(BoundParam<HIGHShape>),
    EQModel(BoundParam<EQModel>),
    EQSat(BoundParam<EQSat>),
    HPFreq(BoundParam<f32>),
    OUTStage(BoundParam<OUTStage>),
    OUTDrive(BoundParam<f32>),
    OUTGain(BoundParam<f32>),
    Bypass(BoundParam<Bypass>),
    Mode(BoundParam<Mode>),
    LOWBypass(BoundParam<LOWBypass>),
    MIDBypass(BoundParam<MIDBypass>),
    HIGHBypass(BoundParam<HIGHBypass>),
    AutoGain(BoundParam<AutoGain>),
    Quality(BoundParam<Quality>),
    Bypass2(BoundParam<f32>),
    Wet(BoundParam<f32>),
    Delta(BoundParam<f32>),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::LOWGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::LOWFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::LOWShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MIDFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HIGHGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HIGHFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HIGHShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQModel(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQSat(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::OUTStage(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::OUTDrive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::OUTGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LOWBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HIGHBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::LOWGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        1 => Some(Param::LOWFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        2 => Some(Param::LOWShape(BoundParam::<LOWShape> {
            raw: LOWShape::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        3 => Some(Param::MIDGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::MIDFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => Some(Param::HIGHGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        6 => Some(Param::HIGHFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        7 => Some(Param::HIGHShape(BoundParam::<HIGHShape> {
            raw: HIGHShape::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        8 => {
            if let Some(value) = EQModel::from_raw(msg.value) {
                Some(Param::EQModel(BoundParam::<EQModel> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        9 => Some(Param::EQSat(BoundParam::<EQSat> {
            raw: EQSat::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        10 => Some(Param::HPFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        11 => {
            if let Some(value) = OUTStage::from_raw(msg.value) {
                Some(Param::OUTStage(BoundParam::<OUTStage> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        12 => Some(Param::OUTDrive(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        13 => Some(Param::OUTGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        14 => Some(Param::Bypass(BoundParam::<Bypass> {
            raw: Bypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        15 => {
            if let Some(value) = Mode::from_raw(msg.value) {
                Some(Param::Mode(BoundParam::<Mode> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        16 => Some(Param::LOWBypass(BoundParam::<LOWBypass> {
            raw: LOWBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        17 => Some(Param::MIDBypass(BoundParam::<MIDBypass> {
            raw: MIDBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        18 => Some(Param::HIGHBypass(BoundParam::<HIGHBypass> {
            raw: HIGHBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        19 => Some(Param::AutoGain(BoundParam::<AutoGain> {
            raw: AutoGain::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        20 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(BoundParam::<Quality> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        21 => Some(Param::Bypass2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        22 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        23 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
