use uuid::Uuid;

use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR VOS SlickEQ (Tokyo Dawn Labs)";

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
pub enum Program {
    Default,
    EChannel,
    N1081,
    MannyM,
    W295B3dBHigh,
    StereoWidthEnhancement,
    Mastering1,
    Freshmaker,
    Millenium48kHz,
    Cooltec5kHz,
    MEQ500HzBassTrick,
    AddingWeight,
    Mojo,
    GermanMastering,
    SovietCrisis,
    _2bussPresence,
    _2bussCleaner,
    Smile,
    HFTilt,
    LFTilt,
    USER001,
    USER002,
    USER003,
    USER004,
    USER005,
    USER006,
    USER007,
    USER008,
    USER009,
    USER010,
}
impl Program {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Default => 0f32,
            Self::EChannel => 1f32,
            Self::N1081 => 2f32,
            Self::MannyM => 3f32,
            Self::W295B3dBHigh => 4f32,
            Self::StereoWidthEnhancement => 5f32,
            Self::Mastering1 => 6f32,
            Self::Freshmaker => 7f32,
            Self::Millenium48kHz => 8f32,
            Self::Cooltec5kHz => 9f32,
            Self::MEQ500HzBassTrick => 10f32,
            Self::AddingWeight => 11f32,
            Self::Mojo => 12f32,
            Self::GermanMastering => 13f32,
            Self::SovietCrisis => 14f32,
            Self::_2bussPresence => 15f32,
            Self::_2bussCleaner => 16f32,
            Self::Smile => 17f32,
            Self::HFTilt => 18f32,
            Self::LFTilt => 19f32,
            Self::USER001 => 20f32,
            Self::USER002 => 21f32,
            Self::USER003 => 22f32,
            Self::USER004 => 23f32,
            Self::USER005 => 24f32,
            Self::USER006 => 25f32,
            Self::USER007 => 26f32,
            Self::USER008 => 27f32,
            Self::USER009 => 28f32,
            Self::USER010 => 29f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Default),
            1 => Some(Self::EChannel),
            2 => Some(Self::N1081),
            3 => Some(Self::MannyM),
            4 => Some(Self::W295B3dBHigh),
            5 => Some(Self::StereoWidthEnhancement),
            6 => Some(Self::Mastering1),
            7 => Some(Self::Freshmaker),
            8 => Some(Self::Millenium48kHz),
            9 => Some(Self::Cooltec5kHz),
            10 => Some(Self::MEQ500HzBassTrick),
            11 => Some(Self::AddingWeight),
            12 => Some(Self::Mojo),
            13 => Some(Self::GermanMastering),
            14 => Some(Self::SovietCrisis),
            15 => Some(Self::_2bussPresence),
            16 => Some(Self::_2bussCleaner),
            17 => Some(Self::Smile),
            18 => Some(Self::HFTilt),
            19 => Some(Self::LFTilt),
            20 => Some(Self::USER001),
            21 => Some(Self::USER002),
            22 => Some(Self::USER003),
            23 => Some(Self::USER004),
            24 => Some(Self::USER005),
            25 => Some(Self::USER006),
            26 => Some(Self::USER007),
            27 => Some(Self::USER008),
            28 => Some(Self::USER009),
            29 => Some(Self::USER010),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum LOWShape {
    Bell,
    Shelf,
}
impl LOWShape {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Bell => 0f32,
            Self::Shelf => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Bell
        } else {
            Self::Shelf
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum HIGHShape {
    Bell,
    Shelf,
}
impl HIGHShape {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Bell => 0f32,
            Self::Shelf => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Bell
        } else {
            Self::Shelf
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Param {
    LOWGain(f32),
    LOWFreq(f32),
    LOWShape(LOWShape),
    MIDGain(f32),
    MIDFreq(f32),
    HIGHGain(f32),
    HIGHFreq(f32),
    HIGHShape(HIGHShape),
    EQModel(EQModel),
    EQSat(EQSat),
    HPFreq(f32),
    OUTStage(OUTStage),
    OUTDrive(f32),
    OUTGain(f32),
    Bypass(Bypass),
    Mode(Mode),
    LOWBypass(LOWBypass),
    MIDBypass(MIDBypass),
    HIGHBypass(HIGHBypass),
    AutoGain(AutoGain),
    Quality(Quality),
    Program(Program),
    Bypass2(f32),
    Wet(f32),
    Delta(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ParamFormatted {
    LOWGain(String),
    LOWFreq(String),
    LOWShape(String),
    MIDGain(String),
    MIDFreq(String),
    HIGHGain(String),
    HIGHFreq(String),
    HIGHShape(String),
    EQModel(String),
    EQSat(String),
    HPFreq(String),
    OUTStage(String),
    OUTDrive(String),
    OUTGain(String),
    Bypass(String),
    Mode(String),
    LOWBypass(String),
    MIDBypass(String),
    HIGHBypass(String),
    AutoGain(String),
    Quality(String),
    Program(String),
    Bypass2(String),
    Wet(String),
    Delta(String),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::LOWGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value,
        }
        .into(),
        Param::LOWFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value,
        }
        .into(),
        Param::LOWShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.to_raw(),
        }
        .into(),
        Param::MIDGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value,
        }
        .into(),
        Param::MIDFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value,
        }
        .into(),
        Param::HIGHGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value,
        }
        .into(),
        Param::HIGHFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value,
        }
        .into(),
        Param::HIGHShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.to_raw(),
        }
        .into(),
        Param::EQModel(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.to_raw(),
        }
        .into(),
        Param::EQSat(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.to_raw(),
        }
        .into(),
        Param::HPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value,
        }
        .into(),
        Param::OUTStage(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.to_raw(),
        }
        .into(),
        Param::OUTDrive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value,
        }
        .into(),
        Param::OUTGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.to_raw(),
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
        }
        .into(),
        Param::LOWBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.to_raw(),
        }
        .into(),
        Param::MIDBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
        }
        .into(),
        Param::HIGHBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.to_raw(),
        }
        .into(),
        Param::AutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.to_raw(),
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.to_raw(),
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.to_raw(),
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 24,
            value,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::LOWGain(msg.value)),
        1 => Some(Param::LOWFreq(msg.value)),
        2 => Some(Param::LOWShape(LOWShape::from_raw(msg.value))),
        3 => Some(Param::MIDGain(msg.value)),
        4 => Some(Param::MIDFreq(msg.value)),
        5 => Some(Param::HIGHGain(msg.value)),
        6 => Some(Param::HIGHFreq(msg.value)),
        7 => Some(Param::HIGHShape(HIGHShape::from_raw(msg.value))),
        8 => EQModel::from_raw(msg.value).map(Param::EQModel),
        9 => Some(Param::EQSat(EQSat::from_raw(msg.value))),
        10 => Some(Param::HPFreq(msg.value)),
        11 => OUTStage::from_raw(msg.value).map(Param::OUTStage),
        12 => Some(Param::OUTDrive(msg.value)),
        13 => Some(Param::OUTGain(msg.value)),
        14 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        15 => Mode::from_raw(msg.value).map(Param::Mode),
        16 => Some(Param::LOWBypass(LOWBypass::from_raw(msg.value))),
        17 => Some(Param::MIDBypass(MIDBypass::from_raw(msg.value))),
        18 => Some(Param::HIGHBypass(HIGHBypass::from_raw(msg.value))),
        19 => Some(Param::AutoGain(AutoGain::from_raw(msg.value))),
        20 => Quality::from_raw(msg.value).map(Param::Quality),
        21 => Program::from_raw(msg.value).map(Param::Program),
        22 => Some(Param::Bypass2(msg.value)),
        23 => Some(Param::Wet(msg.value)),
        24 => Some(Param::Delta(msg.value)),
        _ => None,
    }
}
pub fn decode_formatted_trackmsg(msg: track::FXParamValueFormatted) -> Option<ParamFormatted> {
    match msg.param_index {
        0 => Some(ParamFormatted::LOWGain(msg.formatted_value)),
        1 => Some(ParamFormatted::LOWFreq(msg.formatted_value)),
        2 => Some(ParamFormatted::LOWShape(msg.formatted_value)),
        3 => Some(ParamFormatted::MIDGain(msg.formatted_value)),
        4 => Some(ParamFormatted::MIDFreq(msg.formatted_value)),
        5 => Some(ParamFormatted::HIGHGain(msg.formatted_value)),
        6 => Some(ParamFormatted::HIGHFreq(msg.formatted_value)),
        7 => Some(ParamFormatted::HIGHShape(msg.formatted_value)),
        8 => Some(ParamFormatted::EQModel(msg.formatted_value)),
        9 => Some(ParamFormatted::EQSat(msg.formatted_value)),
        10 => Some(ParamFormatted::HPFreq(msg.formatted_value)),
        11 => Some(ParamFormatted::OUTStage(msg.formatted_value)),
        12 => Some(ParamFormatted::OUTDrive(msg.formatted_value)),
        13 => Some(ParamFormatted::OUTGain(msg.formatted_value)),
        14 => Some(ParamFormatted::Bypass(msg.formatted_value)),
        15 => Some(ParamFormatted::Mode(msg.formatted_value)),
        16 => Some(ParamFormatted::LOWBypass(msg.formatted_value)),
        17 => Some(ParamFormatted::MIDBypass(msg.formatted_value)),
        18 => Some(ParamFormatted::HIGHBypass(msg.formatted_value)),
        19 => Some(ParamFormatted::AutoGain(msg.formatted_value)),
        20 => Some(ParamFormatted::Quality(msg.formatted_value)),
        21 => Some(ParamFormatted::Program(msg.formatted_value)),
        22 => Some(ParamFormatted::Bypass2(msg.formatted_value)),
        23 => Some(ParamFormatted::Wet(msg.formatted_value)),
        24 => Some(ParamFormatted::Delta(msg.formatted_value)),
        _ => None,
    }
}
