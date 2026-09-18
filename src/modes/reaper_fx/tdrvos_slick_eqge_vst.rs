use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR VOS SlickEQ GE (Tokyo Dawn Labs)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum EQModel {
    American,
    British,
    German,
    Soviet,
    Japanese,
}
impl EQModel {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::American => 0f32,
            Self::British => 1f32,
            Self::German => 2f32,
            Self::Soviet => 3f32,
            Self::Japanese => 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::American),
            1 => Some(Self::British),
            2 => Some(Self::German),
            3 => Some(Self::Soviet),
            4 => Some(Self::Japanese),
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
    Excited,
    Toasted,
    Funky,
    Seven,
}
impl OUTStage {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Linear => 0f32,
            Self::Silky => 1f32,
            Self::Mellow => 2f32,
            Self::Deep => 3f32,
            Self::Excited => 4f32,
            Self::Toasted => 5f32,
            Self::Funky => 6f32,
            Self::Seven => 7f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Linear),
            1 => Some(Self::Silky),
            2 => Some(Self::Mellow),
            3 => Some(Self::Deep),
            4 => Some(Self::Excited),
            5 => Some(Self::Toasted),
            6 => Some(Self::Funky),
            7 => Some(Self::Seven),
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
    DualMono,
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
            Self::DualMono => 6f32,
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
            6 => Some(Self::DualMono),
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
pub enum DisplayScale {
    ScaleAuto,
    Scale6DB,
    Scale12DB,
    Scale18DB,
    Scale24DB,
    Scale30DB,
    Scale36DB,
}
impl DisplayScale {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::ScaleAuto => 0f32,
            Self::Scale6DB => 1f32,
            Self::Scale12DB => 2f32,
            Self::Scale18DB => 3f32,
            Self::Scale24DB => 4f32,
            Self::Scale30DB => 5f32,
            Self::Scale36DB => 6f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::ScaleAuto),
            1 => Some(Self::Scale6DB),
            2 => Some(Self::Scale12DB),
            3 => Some(Self::Scale18DB),
            4 => Some(Self::Scale24DB),
            5 => Some(Self::Scale30DB),
            6 => Some(Self::Scale36DB),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum ShowFFTAnalyzer {
    Off,
    In,
    Out,
}
impl ShowFFTAnalyzer {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Off => 0f32,
            Self::In => 1f32,
            Self::Out => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::In),
            2 => Some(Self::Out),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Program {
    Default,
    SodiumGlutamate,
    Tape101,
    USTrafo,
    UKTrafo,
    GERTrafo,
    SurgicalTreat,
    Freshmaker,
    Millenium48kHz,
    Cooltec5kHz,
    MEQ500HzBassTrick,
    AddingWeight,
    Mojo,
    GermanMastering,
    _2bussPresence,
    _2bussCleaner,
    CleanSmile,
    VintageSmile,
    TangerineReal,
    TrueGrit,
    MrBass,
    Pre73,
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
}
impl Program {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Default => 0f32,
            Self::SodiumGlutamate => 1f32,
            Self::Tape101 => 2f32,
            Self::USTrafo => 3f32,
            Self::UKTrafo => 4f32,
            Self::GERTrafo => 5f32,
            Self::SurgicalTreat => 6f32,
            Self::Freshmaker => 7f32,
            Self::Millenium48kHz => 8f32,
            Self::Cooltec5kHz => 9f32,
            Self::MEQ500HzBassTrick => 10f32,
            Self::AddingWeight => 11f32,
            Self::Mojo => 12f32,
            Self::GermanMastering => 13f32,
            Self::_2bussPresence => 14f32,
            Self::_2bussCleaner => 15f32,
            Self::CleanSmile => 16f32,
            Self::VintageSmile => 17f32,
            Self::TangerineReal => 18f32,
            Self::TrueGrit => 19f32,
            Self::MrBass => 20f32,
            Self::Pre73 => 21f32,
            Self::USER001 => 22f32,
            Self::USER002 => 23f32,
            Self::USER003 => 24f32,
            Self::USER004 => 25f32,
            Self::USER005 => 26f32,
            Self::USER006 => 27f32,
            Self::USER007 => 28f32,
            Self::USER008 => 29f32,
            Self::USER009 => 30f32,
            Self::USER010 => 31f32,
            Self::USER011 => 32f32,
            Self::USER012 => 33f32,
            Self::USER013 => 34f32,
            Self::USER014 => 35f32,
            Self::USER015 => 36f32,
            Self::USER016 => 37f32,
            Self::USER017 => 38f32,
            Self::USER018 => 39f32,
            Self::USER019 => 40f32,
            Self::USER020 => 41f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Default),
            1 => Some(Self::SodiumGlutamate),
            2 => Some(Self::Tape101),
            3 => Some(Self::USTrafo),
            4 => Some(Self::UKTrafo),
            5 => Some(Self::GERTrafo),
            6 => Some(Self::SurgicalTreat),
            7 => Some(Self::Freshmaker),
            8 => Some(Self::Millenium48kHz),
            9 => Some(Self::Cooltec5kHz),
            10 => Some(Self::MEQ500HzBassTrick),
            11 => Some(Self::AddingWeight),
            12 => Some(Self::Mojo),
            13 => Some(Self::GermanMastering),
            14 => Some(Self::_2bussPresence),
            15 => Some(Self::_2bussCleaner),
            16 => Some(Self::CleanSmile),
            17 => Some(Self::VintageSmile),
            18 => Some(Self::TangerineReal),
            19 => Some(Self::TrueGrit),
            20 => Some(Self::MrBass),
            21 => Some(Self::Pre73),
            22 => Some(Self::USER001),
            23 => Some(Self::USER002),
            24 => Some(Self::USER003),
            25 => Some(Self::USER004),
            26 => Some(Self::USER005),
            27 => Some(Self::USER006),
            28 => Some(Self::USER007),
            29 => Some(Self::USER008),
            30 => Some(Self::USER009),
            31 => Some(Self::USER010),
            32 => Some(Self::USER011),
            33 => Some(Self::USER012),
            34 => Some(Self::USER013),
            35 => Some(Self::USER014),
            36 => Some(Self::USER015),
            37 => Some(Self::USER016),
            38 => Some(Self::USER017),
            39 => Some(Self::USER018),
            40 => Some(Self::USER019),
            41 => Some(Self::USER020),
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
pub enum LOWLag {
    On,
    Off,
}
impl LOWLag {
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
pub enum MIDShape {
    NarrowBell,
    Bell,
}
impl MIDShape {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::NarrowBell => 0f32,
            Self::Bell => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::NarrowBell
        } else {
            Self::Bell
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
pub enum LPBypass {
    On,
    Off,
}
impl LPBypass {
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
pub enum LPMode {
    Steep,
    Smooth,
}
impl LPMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Steep => 0f32,
            Self::Smooth => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Steep
        } else {
            Self::Smooth
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum HPBypass {
    On,
    Off,
}
impl HPBypass {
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
pub enum HPMode {
    Bump,
    Normal,
}
impl HPMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Bump => 0f32,
            Self::Normal => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::Bump
        } else {
            Self::Normal
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum TiltBypass {
    On,
    Off,
}
impl TiltBypass {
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
pub enum TiltType {
    VShape,
    Normal,
}
impl TiltType {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::VShape => 0f32,
            Self::Normal => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::VShape
        } else {
            Self::Normal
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

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum ShowFreqMagnitude {
    On,
    Off,
}
impl ShowFreqMagnitude {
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
pub enum HideBottomBar {
    On,
    Off,
}
impl HideBottomBar {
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
    LOWLag(BoundParam<LOWLag>),
    MIDGain(BoundParam<f32>),
    MIDFreq(BoundParam<f32>),
    MIDShape(BoundParam<MIDShape>),
    HIGHGain(BoundParam<f32>),
    HIGHFreq(BoundParam<f32>),
    HIGHShape(BoundParam<HIGHShape>),
    EQModel(BoundParam<EQModel>),
    EQSat(BoundParam<EQSat>),
    LPBypass(BoundParam<LPBypass>),
    LPFreq(BoundParam<f32>),
    LPMode(BoundParam<LPMode>),
    HPBypass(BoundParam<HPBypass>),
    HPFreq(BoundParam<f32>),
    HPMode(BoundParam<HPMode>),
    TiltFreq(BoundParam<f32>),
    TiltGain(BoundParam<f32>),
    TiltBypass(BoundParam<TiltBypass>),
    TiltType(BoundParam<TiltType>),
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
    DisplayScale(BoundParam<DisplayScale>),
    ShowFreqMagnitude(BoundParam<ShowFreqMagnitude>),
    HideBottomBar(BoundParam<HideBottomBar>),
    ShowFFTAnalyzer(BoundParam<ShowFFTAnalyzer>),
    Program(BoundParam<Program>),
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
        Param::LOWLag(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MIDFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MIDShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HIGHGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HIGHFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HIGHShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQModel(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQSat(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::LPMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HPMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::TiltFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::TiltGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::TiltBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::TiltType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::OUTStage(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::OUTDrive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::OUTGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 24,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 25,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 26,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LOWBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 27,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 28,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HIGHBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 29,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 30,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 31,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayScale(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 32,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::ShowFreqMagnitude(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 33,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HideBottomBar(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 34,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::ShowFFTAnalyzer(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 35,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 36,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 37,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 38,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 39,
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
        3 => Some(Param::LOWLag(BoundParam::<LOWLag> {
            raw: LOWLag::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::MIDGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => Some(Param::MIDFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        6 => Some(Param::MIDShape(BoundParam::<MIDShape> {
            raw: MIDShape::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        7 => Some(Param::HIGHGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        8 => Some(Param::HIGHFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        9 => Some(Param::HIGHShape(BoundParam::<HIGHShape> {
            raw: HIGHShape::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        10 => {
            if let Some(value) = EQModel::from_raw(msg.value) {
                Some(Param::EQModel(BoundParam::<EQModel> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        11 => Some(Param::EQSat(BoundParam::<EQSat> {
            raw: EQSat::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        12 => Some(Param::LPBypass(BoundParam::<LPBypass> {
            raw: LPBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        13 => Some(Param::LPFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        14 => Some(Param::LPMode(BoundParam::<LPMode> {
            raw: LPMode::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        15 => Some(Param::HPBypass(BoundParam::<HPBypass> {
            raw: HPBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        16 => Some(Param::HPFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        17 => Some(Param::HPMode(BoundParam::<HPMode> {
            raw: HPMode::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        18 => Some(Param::TiltFreq(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        19 => Some(Param::TiltGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        20 => Some(Param::TiltBypass(BoundParam::<TiltBypass> {
            raw: TiltBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        21 => Some(Param::TiltType(BoundParam::<TiltType> {
            raw: TiltType::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        22 => {
            if let Some(value) = OUTStage::from_raw(msg.value) {
                Some(Param::OUTStage(BoundParam::<OUTStage> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        23 => Some(Param::OUTDrive(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        24 => Some(Param::OUTGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        25 => Some(Param::Bypass(BoundParam::<Bypass> {
            raw: Bypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        26 => {
            if let Some(value) = Mode::from_raw(msg.value) {
                Some(Param::Mode(BoundParam::<Mode> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        27 => Some(Param::LOWBypass(BoundParam::<LOWBypass> {
            raw: LOWBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        28 => Some(Param::MIDBypass(BoundParam::<MIDBypass> {
            raw: MIDBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        29 => Some(Param::HIGHBypass(BoundParam::<HIGHBypass> {
            raw: HIGHBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        30 => Some(Param::AutoGain(BoundParam::<AutoGain> {
            raw: AutoGain::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        31 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(BoundParam::<Quality> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        32 => {
            if let Some(value) = DisplayScale::from_raw(msg.value) {
                Some(Param::DisplayScale(BoundParam::<DisplayScale> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        33 => Some(Param::ShowFreqMagnitude(BoundParam::<ShowFreqMagnitude> {
            raw: ShowFreqMagnitude::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        34 => Some(Param::HideBottomBar(BoundParam::<HideBottomBar> {
            raw: HideBottomBar::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        35 => {
            if let Some(value) = ShowFFTAnalyzer::from_raw(msg.value) {
                Some(Param::ShowFFTAnalyzer(BoundParam::<ShowFFTAnalyzer> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        36 => {
            if let Some(value) = Program::from_raw(msg.value) {
                Some(Param::Program(BoundParam::<Program> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        37 => Some(Param::Bypass2(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        38 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        39 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
