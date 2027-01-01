use uuid::Uuid;

use crate::modes::bound_param::{Kind, ParamKind};
use crate::modes::reaper_fx_adapters::FxAdapterTyped;
use crate::modes::widget::EncoderTurn;
use crate::track;
use derive_enum_from::EnumFrom;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR VOS SlickEQ GE (Tokyo Dawn Labs)";

pub type LOWGain = f32;

pub type LOWFreq = f32;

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
            Self::Shelf
        } else {
            Self::Bell
        }
    }
}

impl Kind for LOWShape {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for LOWLag {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type MIDGain = f32;

pub type MIDFreq = f32;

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
            Self::Bell
        } else {
            Self::NarrowBell
        }
    }
}

impl Kind for MIDShape {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type HIGHGain = f32;

pub type HIGHFreq = f32;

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
            Self::Shelf
        } else {
            Self::Bell
        }
    }
}

impl Kind for HIGHShape {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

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
            Self::American => 0f32 / 4f32,
            Self::British => 1f32 / 4f32,
            Self::German => 2f32 / 4f32,
            Self::Soviet => 3f32 / 4f32,
            Self::Japanese => 4f32 / 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 4f32).round() as isize;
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

impl Kind for EQModel {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for EQSat {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for LPBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type LPFreq = f32;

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
            Self::Smooth
        } else {
            Self::Steep
        }
    }
}

impl Kind for LPMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for HPBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type HPFreq = f32;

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
            Self::Normal
        } else {
            Self::Bump
        }
    }
}

impl Kind for HPMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type TiltFreq = f32;

pub type TiltGain = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for TiltBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Normal
        } else {
            Self::VShape
        }
    }
}

impl Kind for TiltType {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Linear => 0f32 / 7f32,
            Self::Silky => 1f32 / 7f32,
            Self::Mellow => 2f32 / 7f32,
            Self::Deep => 3f32 / 7f32,
            Self::Excited => 4f32 / 7f32,
            Self::Toasted => 5f32 / 7f32,
            Self::Funky => 6f32 / 7f32,
            Self::Seven => 7f32 / 7f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 7f32).round() as isize;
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

impl Kind for OUTStage {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type OUTDrive = f32;

pub type OUTGain = f32;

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
            Self::Mono => 0f32 / 6f32,
            Self::Stereo => 1f32 / 6f32,
            Self::Sum => 2f32 / 6f32,
            Self::Diff => 3f32 / 6f32,
            Self::Left => 4f32 / 6f32,
            Self::Right => 5f32 / 6f32,
            Self::DualMono => 6f32 / 6f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 6f32).round() as isize;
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

impl Kind for Mode {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for LOWBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for MIDBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for HIGHBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for AutoGain {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Full => 0f32 / 2f32,
            Self::Eco => 1f32 / 2f32,
            Self::Live => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Full),
            1 => Some(Self::Eco),
            2 => Some(Self::Live),
            _ => None,
        }
    }
}

impl Kind for Quality {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::ScaleAuto => 0f32 / 6f32,
            Self::Scale6DB => 1f32 / 6f32,
            Self::Scale12DB => 2f32 / 6f32,
            Self::Scale18DB => 3f32 / 6f32,
            Self::Scale24DB => 4f32 / 6f32,
            Self::Scale30DB => 5f32 / 6f32,
            Self::Scale36DB => 6f32 / 6f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 6f32).round() as isize;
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

impl Kind for DisplayScale {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for ShowFreqMagnitude {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for HideBottomBar {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off => 0f32 / 2f32,
            Self::In => 1f32 / 2f32,
            Self::Out => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::In),
            2 => Some(Self::Out),
            _ => None,
        }
    }
}

impl Kind for ShowFFTAnalyzer {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Default => 0f32 / 41f32,
            Self::SodiumGlutamate => 1f32 / 41f32,
            Self::Tape101 => 2f32 / 41f32,
            Self::USTrafo => 3f32 / 41f32,
            Self::UKTrafo => 4f32 / 41f32,
            Self::GERTrafo => 5f32 / 41f32,
            Self::SurgicalTreat => 6f32 / 41f32,
            Self::Freshmaker => 7f32 / 41f32,
            Self::Millenium48kHz => 8f32 / 41f32,
            Self::Cooltec5kHz => 9f32 / 41f32,
            Self::MEQ500HzBassTrick => 10f32 / 41f32,
            Self::AddingWeight => 11f32 / 41f32,
            Self::Mojo => 12f32 / 41f32,
            Self::GermanMastering => 13f32 / 41f32,
            Self::_2bussPresence => 14f32 / 41f32,
            Self::_2bussCleaner => 15f32 / 41f32,
            Self::CleanSmile => 16f32 / 41f32,
            Self::VintageSmile => 17f32 / 41f32,
            Self::TangerineReal => 18f32 / 41f32,
            Self::TrueGrit => 19f32 / 41f32,
            Self::MrBass => 20f32 / 41f32,
            Self::Pre73 => 21f32 / 41f32,
            Self::USER001 => 22f32 / 41f32,
            Self::USER002 => 23f32 / 41f32,
            Self::USER003 => 24f32 / 41f32,
            Self::USER004 => 25f32 / 41f32,
            Self::USER005 => 26f32 / 41f32,
            Self::USER006 => 27f32 / 41f32,
            Self::USER007 => 28f32 / 41f32,
            Self::USER008 => 29f32 / 41f32,
            Self::USER009 => 30f32 / 41f32,
            Self::USER010 => 31f32 / 41f32,
            Self::USER011 => 32f32 / 41f32,
            Self::USER012 => 33f32 / 41f32,
            Self::USER013 => 34f32 / 41f32,
            Self::USER014 => 35f32 / 41f32,
            Self::USER015 => 36f32 / 41f32,
            Self::USER016 => 37f32 / 41f32,
            Self::USER017 => 38f32 / 41f32,
            Self::USER018 => 39f32 / 41f32,
            Self::USER019 => 40f32 / 41f32,
            Self::USER020 => 41f32 / 41f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 41f32).round() as isize;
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

impl Kind for Program {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Bypass2 = f32;

pub type Wet = f32;

pub type Delta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    LOWGain(LOWGain),
    LOWFreq(LOWFreq),
    LOWShape(LOWShape),
    LOWLag(LOWLag),
    MIDGain(MIDGain),
    MIDFreq(MIDFreq),
    MIDShape(MIDShape),
    HIGHGain(HIGHGain),
    HIGHFreq(HIGHFreq),
    HIGHShape(HIGHShape),
    EQModel(EQModel),
    EQSat(EQSat),
    LPBypass(LPBypass),
    LPFreq(LPFreq),
    LPMode(LPMode),
    HPBypass(HPBypass),
    HPFreq(HPFreq),
    HPMode(HPMode),
    TiltFreq(TiltFreq),
    TiltGain(TiltGain),
    TiltBypass(TiltBypass),
    TiltType(TiltType),
    OUTStage(OUTStage),
    OUTDrive(OUTDrive),
    OUTGain(OUTGain),
    Bypass(Bypass),
    Mode(Mode),
    LOWBypass(LOWBypass),
    MIDBypass(MIDBypass),
    HIGHBypass(HIGHBypass),
    AutoGain(AutoGain),
    Quality(Quality),
    DisplayScale(DisplayScale),
    ShowFreqMagnitude(ShowFreqMagnitude),
    HideBottomBar(HideBottomBar),
    ShowFFTAnalyzer(ShowFFTAnalyzer),
    Program(Program),
    Bypass2(Bypass2),
    Wet(Wet),
    Delta(Delta),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::LOWGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::LOWFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::LOWShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LOWLag(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::MIDFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::MIDShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HIGHGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::HIGHFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::HIGHShape(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQModel(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::EQSat(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::LPMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::HPMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::TiltFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::TiltGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::TiltBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::TiltType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::OUTStage(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::OUTDrive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::OUTGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 24,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 25,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 26,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LOWBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 27,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MIDBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 28,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HIGHBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 29,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 30,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 31,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayScale(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 32,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::ShowFreqMagnitude(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 33,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HideBottomBar(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 34,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::ShowFFTAnalyzer(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 35,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 36,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass2(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 37,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 38,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 39,
            value: value,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::LOWGain(msg.value)),
        1 => Some(Param::LOWFreq(msg.value)),
        2 => Some(Param::LOWShape(LOWShape::from_raw(msg.value))),
        3 => Some(Param::LOWLag(LOWLag::from_raw(msg.value))),
        4 => Some(Param::MIDGain(msg.value)),
        5 => Some(Param::MIDFreq(msg.value)),
        6 => Some(Param::MIDShape(MIDShape::from_raw(msg.value))),
        7 => Some(Param::HIGHGain(msg.value)),
        8 => Some(Param::HIGHFreq(msg.value)),
        9 => Some(Param::HIGHShape(HIGHShape::from_raw(msg.value))),
        10 => {
            if let Some(value) = EQModel::from_raw(msg.value) {
                Some(Param::EQModel(value))
            } else {
                None
            }
        }
        11 => Some(Param::EQSat(EQSat::from_raw(msg.value))),
        12 => Some(Param::LPBypass(LPBypass::from_raw(msg.value))),
        13 => Some(Param::LPFreq(msg.value)),
        14 => Some(Param::LPMode(LPMode::from_raw(msg.value))),
        15 => Some(Param::HPBypass(HPBypass::from_raw(msg.value))),
        16 => Some(Param::HPFreq(msg.value)),
        17 => Some(Param::HPMode(HPMode::from_raw(msg.value))),
        18 => Some(Param::TiltFreq(msg.value)),
        19 => Some(Param::TiltGain(msg.value)),
        20 => Some(Param::TiltBypass(TiltBypass::from_raw(msg.value))),
        21 => Some(Param::TiltType(TiltType::from_raw(msg.value))),
        22 => {
            if let Some(value) = OUTStage::from_raw(msg.value) {
                Some(Param::OUTStage(value))
            } else {
                None
            }
        }
        23 => Some(Param::OUTDrive(msg.value)),
        24 => Some(Param::OUTGain(msg.value)),
        25 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        26 => {
            if let Some(value) = Mode::from_raw(msg.value) {
                Some(Param::Mode(value))
            } else {
                None
            }
        }
        27 => Some(Param::LOWBypass(LOWBypass::from_raw(msg.value))),
        28 => Some(Param::MIDBypass(MIDBypass::from_raw(msg.value))),
        29 => Some(Param::HIGHBypass(HIGHBypass::from_raw(msg.value))),
        30 => Some(Param::AutoGain(AutoGain::from_raw(msg.value))),
        31 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(value))
            } else {
                None
            }
        }
        32 => {
            if let Some(value) = DisplayScale::from_raw(msg.value) {
                Some(Param::DisplayScale(value))
            } else {
                None
            }
        }
        33 => Some(Param::ShowFreqMagnitude(ShowFreqMagnitude::from_raw(
            msg.value,
        ))),
        34 => Some(Param::HideBottomBar(HideBottomBar::from_raw(msg.value))),
        35 => {
            if let Some(value) = ShowFFTAnalyzer::from_raw(msg.value) {
                Some(Param::ShowFFTAnalyzer(value))
            } else {
                None
            }
        }
        36 => {
            if let Some(value) = Program::from_raw(msg.value) {
                Some(Param::Program(value))
            } else {
                None
            }
        }
        37 => Some(Param::Bypass2(msg.value)),
        38 => Some(Param::Wet(msg.value)),
        39 => Some(Param::Delta(msg.value)),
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
