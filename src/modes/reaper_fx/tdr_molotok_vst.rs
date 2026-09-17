use uuid::Uuid;

use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR Molotok (Tokyo Dawn Labs)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Mode {
    _00,
    _01,
    _02,
    _03,
    _04,
    _05,
    _06,
    _07,
    _08,
    _09,
    _10,
}
impl Mode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_00 => 0f32,
            Self::_01 => 1f32,
            Self::_02 => 2f32,
            Self::_03 => 3f32,
            Self::_04 => 4f32,
            Self::_05 => 5f32,
            Self::_06 => 6f32,
            Self::_07 => 7f32,
            Self::_08 => 8f32,
            Self::_09 => 9f32,
            Self::_10 => 10f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::_00),
            1 => Some(Self::_01),
            2 => Some(Self::_02),
            3 => Some(Self::_03),
            4 => Some(Self::_04),
            5 => Some(Self::_05),
            6 => Some(Self::_06),
            7 => Some(Self::_07),
            8 => Some(Self::_08),
            9 => Some(Self::_09),
            10 => Some(Self::_10),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Quality {
    Live,
    Eco,
    Precise,
}
impl Quality {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Live => 0f32,
            Self::Eco => 1f32,
            Self::Precise => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Live),
            1 => Some(Self::Eco),
            2 => Some(Self::Precise),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterRange {
    _2DB,
    _3DB,
    _4DB,
    _6DB,
    _9DB,
    _12DB,
    _18DB,
    _24DB,
    _32DB,
}
impl MeterRange {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_2DB => 0f32,
            Self::_3DB => 1f32,
            Self::_4DB => 2f32,
            Self::_6DB => 3f32,
            Self::_9DB => 4f32,
            Self::_12DB => 5f32,
            Self::_18DB => 6f32,
            Self::_24DB => 7f32,
            Self::_32DB => 8f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::_2DB),
            1 => Some(Self::_3DB),
            2 => Some(Self::_4DB),
            3 => Some(Self::_6DB),
            4 => Some(Self::_9DB),
            5 => Some(Self::_12DB),
            6 => Some(Self::_18DB),
            7 => Some(Self::_24DB),
            8 => Some(Self::_32DB),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Program {
    Default,
    PRST001,
    PRST002,
    PRST003,
    PRST004,
    PRST005,
    PRST006,
    PRST007,
    PRST008,
    PRST009,
    PRST010,
    PRST011,
    PRST012,
    PRST013,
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
    USER011,
    USER012,
    USER013,
    USER014,
    USER015,
    USER016,
    USER017,
    USER018,
    USER019,
    USER020,
    USER021,
    USER022,
    USER023,
    USER024,
}
impl Program {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Default => 0f32,
            Self::PRST001 => 1f32,
            Self::PRST002 => 2f32,
            Self::PRST003 => 3f32,
            Self::PRST004 => 4f32,
            Self::PRST005 => 5f32,
            Self::PRST006 => 6f32,
            Self::PRST007 => 7f32,
            Self::PRST008 => 8f32,
            Self::PRST009 => 9f32,
            Self::PRST010 => 10f32,
            Self::PRST011 => 11f32,
            Self::PRST012 => 12f32,
            Self::PRST013 => 13f32,
            Self::USER001 => 14f32,
            Self::USER002 => 15f32,
            Self::USER003 => 16f32,
            Self::USER004 => 17f32,
            Self::USER005 => 18f32,
            Self::USER006 => 19f32,
            Self::USER007 => 20f32,
            Self::USER008 => 21f32,
            Self::USER009 => 22f32,
            Self::USER010 => 23f32,
            Self::USER011 => 24f32,
            Self::USER012 => 25f32,
            Self::USER013 => 26f32,
            Self::USER014 => 27f32,
            Self::USER015 => 28f32,
            Self::USER016 => 29f32,
            Self::USER017 => 30f32,
            Self::USER018 => 31f32,
            Self::USER019 => 32f32,
            Self::USER020 => 33f32,
            Self::USER021 => 34f32,
            Self::USER022 => 35f32,
            Self::USER023 => 36f32,
            Self::USER024 => 37f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Default),
            1 => Some(Self::PRST001),
            2 => Some(Self::PRST002),
            3 => Some(Self::PRST003),
            4 => Some(Self::PRST004),
            5 => Some(Self::PRST005),
            6 => Some(Self::PRST006),
            7 => Some(Self::PRST007),
            8 => Some(Self::PRST008),
            9 => Some(Self::PRST009),
            10 => Some(Self::PRST010),
            11 => Some(Self::PRST011),
            12 => Some(Self::PRST012),
            13 => Some(Self::PRST013),
            14 => Some(Self::USER001),
            15 => Some(Self::USER002),
            16 => Some(Self::USER003),
            17 => Some(Self::USER004),
            18 => Some(Self::USER005),
            19 => Some(Self::USER006),
            20 => Some(Self::USER007),
            21 => Some(Self::USER008),
            22 => Some(Self::USER009),
            23 => Some(Self::USER010),
            24 => Some(Self::USER011),
            25 => Some(Self::USER012),
            26 => Some(Self::USER013),
            27 => Some(Self::USER014),
            28 => Some(Self::USER015),
            29 => Some(Self::USER016),
            30 => Some(Self::USER017),
            31 => Some(Self::USER018),
            32 => Some(Self::USER019),
            33 => Some(Self::USER020),
            34 => Some(Self::USER021),
            35 => Some(Self::USER022),
            36 => Some(Self::USER023),
            37 => Some(Self::USER024),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum SCFilterOn {
    On,
    Off,
}
impl SCFilterOn {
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
pub enum StereoMode {
    Stereo,
    Mono,
}
impl StereoMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Stereo => 0f32,
            Self::Mono => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Stereo
        } else {
            Self::Mono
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
pub enum SidechainMode {
    ExtSC,
    IntSC,
}
impl SidechainMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::ExtSC => 0f32,
            Self::IntSC => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::ExtSC
        } else {
            Self::IntSC
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Delta {
    On,
    Off,
}
impl Delta {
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
pub enum MeterMode {
    Absolute,
    Relative,
}
impl MeterMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Absolute => 0f32,
            Self::Relative => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Absolute
        } else {
            Self::Relative
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterSource {
    Effective,
    Internal,
}
impl MeterSource {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Effective => 0f32,
            Self::Internal => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Effective
        } else {
            Self::Internal
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterSpeed {
    Fast,
    Slow,
}
impl MeterSpeed {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Fast => 0f32,
            Self::Slow => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Fast
        } else {
            Self::Slow
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Param {
    SCFilterFreq(f32),
    SCFilterOn(SCFilterOn),
    Attack(f32),
    Mode(Mode),
    Release(f32),
    Ratio(f32),
    Thresh(f32),
    Knee(f32),
    Makeup(f32),
    DryMix(f32),
    Output(f32),
    StereoMode(StereoMode),
    Quality(Quality),
    Bypass(Bypass),
    SidechainMode(SidechainMode),
    Delta(Delta),
    MeterRange(MeterRange),
    MeterMode(MeterMode),
    MeterSource(MeterSource),
    MeterSpeed(MeterSpeed),
    Program(Program),
    Bypass2(f32),
    Wet(f32),
    Delta2(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ParamFormatted {
    SCFilterFreq(String),
    SCFilterOn(String),
    Attack(String),
    Mode(String),
    Release(String),
    Ratio(String),
    Thresh(String),
    Knee(String),
    Makeup(String),
    DryMix(String),
    Output(String),
    StereoMode(String),
    Quality(String),
    Bypass(String),
    SidechainMode(String),
    Delta(String),
    MeterRange(String),
    MeterMode(String),
    MeterSource(String),
    MeterSpeed(String),
    Program(String),
    Bypass2(String),
    Wet(String),
    Delta2(String),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::SCFilterFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value,
        }
        .into(),
        Param::SCFilterOn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.to_raw(),
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value,
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.to_raw(),
        }
        .into(),
        Param::Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value,
        }
        .into(),
        Param::Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value,
        }
        .into(),
        Param::Thresh(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value,
        }
        .into(),
        Param::Knee(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value,
        }
        .into(),
        Param::Makeup(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value,
        }
        .into(),
        Param::DryMix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value,
        }
        .into(),
        Param::Output(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value,
        }
        .into(),
        Param::StereoMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.to_raw(),
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.to_raw(),
        }
        .into(),
        Param::SidechainMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.to_raw(),
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
        }
        .into(),
        Param::MeterRange(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.to_raw(),
        }
        .into(),
        Param::MeterMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
        }
        .into(),
        Param::MeterSource(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.to_raw(),
        }
        .into(),
        Param::MeterSpeed(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.to_raw(),
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.to_raw(),
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value,
        }
        .into(),
        Param::Delta2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::SCFilterFreq(msg.value)),
        1 => Some(Param::SCFilterOn(SCFilterOn::from_raw(msg.value))),
        2 => Some(Param::Attack(msg.value)),
        3 => Mode::from_raw(msg.value).map(Param::Mode),
        4 => Some(Param::Release(msg.value)),
        5 => Some(Param::Ratio(msg.value)),
        6 => Some(Param::Thresh(msg.value)),
        7 => Some(Param::Knee(msg.value)),
        8 => Some(Param::Makeup(msg.value)),
        9 => Some(Param::DryMix(msg.value)),
        10 => Some(Param::Output(msg.value)),
        11 => Some(Param::StereoMode(StereoMode::from_raw(msg.value))),
        12 => Quality::from_raw(msg.value).map(Param::Quality),
        13 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        14 => Some(Param::SidechainMode(SidechainMode::from_raw(msg.value))),
        15 => Some(Param::Delta(Delta::from_raw(msg.value))),
        16 => MeterRange::from_raw(msg.value).map(Param::MeterRange),
        17 => Some(Param::MeterMode(MeterMode::from_raw(msg.value))),
        18 => Some(Param::MeterSource(MeterSource::from_raw(msg.value))),
        19 => Some(Param::MeterSpeed(MeterSpeed::from_raw(msg.value))),
        20 => Program::from_raw(msg.value).map(Param::Program),
        21 => Some(Param::Bypass2(msg.value)),
        22 => Some(Param::Wet(msg.value)),
        23 => Some(Param::Delta2(msg.value)),
        _ => None,
    }
}
pub fn decode_formatted_trackmsg(msg: track::FXParamValueFormatted) -> Option<ParamFormatted> {
    match msg.param_index {
        0 => Some(ParamFormatted::SCFilterFreq(msg.formatted_value)),
        1 => Some(ParamFormatted::SCFilterOn(msg.formatted_value)),
        2 => Some(ParamFormatted::Attack(msg.formatted_value)),
        3 => Some(ParamFormatted::Mode(msg.formatted_value)),
        4 => Some(ParamFormatted::Release(msg.formatted_value)),
        5 => Some(ParamFormatted::Ratio(msg.formatted_value)),
        6 => Some(ParamFormatted::Thresh(msg.formatted_value)),
        7 => Some(ParamFormatted::Knee(msg.formatted_value)),
        8 => Some(ParamFormatted::Makeup(msg.formatted_value)),
        9 => Some(ParamFormatted::DryMix(msg.formatted_value)),
        10 => Some(ParamFormatted::Output(msg.formatted_value)),
        11 => Some(ParamFormatted::StereoMode(msg.formatted_value)),
        12 => Some(ParamFormatted::Quality(msg.formatted_value)),
        13 => Some(ParamFormatted::Bypass(msg.formatted_value)),
        14 => Some(ParamFormatted::SidechainMode(msg.formatted_value)),
        15 => Some(ParamFormatted::Delta(msg.formatted_value)),
        16 => Some(ParamFormatted::MeterRange(msg.formatted_value)),
        17 => Some(ParamFormatted::MeterMode(msg.formatted_value)),
        18 => Some(ParamFormatted::MeterSource(msg.formatted_value)),
        19 => Some(ParamFormatted::MeterSpeed(msg.formatted_value)),
        20 => Some(ParamFormatted::Program(msg.formatted_value)),
        21 => Some(ParamFormatted::Bypass2(msg.formatted_value)),
        22 => Some(ParamFormatted::Wet(msg.formatted_value)),
        23 => Some(ParamFormatted::Delta2(msg.formatted_value)),
        _ => None,
    }
}
