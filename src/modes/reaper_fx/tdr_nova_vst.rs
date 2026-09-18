use uuid::Uuid;

use crate::modes::bound_param::BoundParam;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR Nova (Tokyo Dawn Labs)";

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band1Type {
    LowS,
    Bell,
    HighS,
}
impl Band1Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32,
            Self::Bell => 1f32,
            Self::HighS => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band1Dyn {
    Off,
    On,
    Sticky,
}
impl Band1Dyn {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Off => 0f32,
            Self::On => 1f32,
            Self::Sticky => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band2Type {
    LowS,
    Bell,
    HighS,
}
impl Band2Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32,
            Self::Bell => 1f32,
            Self::HighS => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band2Dyn {
    Off,
    On,
    Sticky,
}
impl Band2Dyn {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Off => 0f32,
            Self::On => 1f32,
            Self::Sticky => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band3Type {
    LowS,
    Bell,
    HighS,
}
impl Band3Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32,
            Self::Bell => 1f32,
            Self::HighS => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band3Dyn {
    Off,
    On,
    Sticky,
}
impl Band3Dyn {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Off => 0f32,
            Self::On => 1f32,
            Self::Sticky => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band4Type {
    LowS,
    Bell,
    HighS,
}
impl Band4Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32,
            Self::Bell => 1f32,
            Self::HighS => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band4Dyn {
    Off,
    On,
    Sticky,
}
impl Band4Dyn {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Off => 0f32,
            Self::On => 1f32,
            Self::Sticky => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum HPType {
    _6dBOct,
    _12dBOct,
    _24dBOct,
    _72dBOct,
}
impl HPType {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_6dBOct => 0f32,
            Self::_12dBOct => 1f32,
            Self::_24dBOct => 2f32,
            Self::_72dBOct => 3f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::_6dBOct),
            1 => Some(Self::_12dBOct),
            2 => Some(Self::_24dBOct),
            3 => Some(Self::_72dBOct),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum LPType {
    _6dBOct,
    _12dBOct,
    _24dBOct,
    _72dBOct,
}
impl LPType {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_6dBOct => 0f32,
            Self::_12dBOct => 1f32,
            Self::_24dBOct => 2f32,
            Self::_72dBOct => 3f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::_6dBOct),
            1 => Some(Self::_12dBOct),
            2 => Some(Self::_24dBOct),
            3 => Some(Self::_72dBOct),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Quality {
    Eco,
    Precise,
    Precise2,
}
impl Quality {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Eco => 0f32,
            Self::Precise => 1f32,
            Self::Precise2 => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Eco),
            1 => Some(Self::Precise),
            2 => Some(Self::Precise2),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Channels {
    Mono,
    Stereo,
    Sum,
    Diff,
    Left,
    Right,
    DualMono,
}
impl Channels {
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
pub enum AnalyzerMode {
    AnalyzerIn,
    AnalyzerOut,
    AnalyzerSC,
    AnalyzerOff,
    DisplayHidden,
}
impl AnalyzerMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::AnalyzerIn => 0f32,
            Self::AnalyzerOut => 1f32,
            Self::AnalyzerSC => 2f32,
            Self::AnalyzerOff => 3f32,
            Self::DisplayHidden => 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::AnalyzerIn),
            1 => Some(Self::AnalyzerOut),
            2 => Some(Self::AnalyzerSC),
            3 => Some(Self::AnalyzerOff),
            4 => Some(Self::DisplayHidden),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum SidechainMode {
    IntSC,
    ExtSC,
    IntSC2,
}
impl SidechainMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::IntSC => 0f32,
            Self::ExtSC => 1f32,
            Self::IntSC2 => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::IntSC),
            1 => Some(Self::ExtSC),
            2 => Some(Self::IntSC2),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum AnalyzerSpeed {
    Fast,
    Normal,
    Original,
}
impl AnalyzerSpeed {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Fast => 0f32,
            Self::Normal => 1f32,
            Self::Original => 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Fast),
            1 => Some(Self::Normal),
            2 => Some(Self::Original),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Program {
    Default,
    Minimum,
    WidebandDyn,
    _1BandDyn,
    _2BandDyn,
    _3BandDyn,
    _4BandDyn,
    LFDensity,
    EdgeDensity,
    MidFocus,
    HFDensity,
    DeEss,
    DeEss2,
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
    USER025,
    USER026,
    USER027,
    USER028,
    USER029,
    USER030,
    USER031,
    USER032,
    USER033,
    USER034,
    USER035,
    USER036,
    USER037,
    USER038,
    USER039,
    USER040,
    USER041,
    USER042,
    USER043,
    USER044,
    USER045,
    USER046,
    USER047,
    USER048,
    USER049,
    USER050,
    USER051,
    USER052,
    USER053,
    USER054,
    USER055,
    USER056,
    USER057,
    USER058,
    USER059,
    USER060,
}
impl Program {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::Default => 0f32,
            Self::Minimum => 1f32,
            Self::WidebandDyn => 2f32,
            Self::_1BandDyn => 3f32,
            Self::_2BandDyn => 4f32,
            Self::_3BandDyn => 5f32,
            Self::_4BandDyn => 6f32,
            Self::LFDensity => 7f32,
            Self::EdgeDensity => 8f32,
            Self::MidFocus => 9f32,
            Self::HFDensity => 10f32,
            Self::DeEss => 11f32,
            Self::DeEss2 => 12f32,
            Self::USER001 => 13f32,
            Self::USER002 => 14f32,
            Self::USER003 => 15f32,
            Self::USER004 => 16f32,
            Self::USER005 => 17f32,
            Self::USER006 => 18f32,
            Self::USER007 => 19f32,
            Self::USER008 => 20f32,
            Self::USER009 => 21f32,
            Self::USER010 => 22f32,
            Self::USER011 => 23f32,
            Self::USER012 => 24f32,
            Self::USER013 => 25f32,
            Self::USER014 => 26f32,
            Self::USER015 => 27f32,
            Self::USER016 => 28f32,
            Self::USER017 => 29f32,
            Self::USER018 => 30f32,
            Self::USER019 => 31f32,
            Self::USER020 => 32f32,
            Self::USER021 => 33f32,
            Self::USER022 => 34f32,
            Self::USER023 => 35f32,
            Self::USER024 => 36f32,
            Self::USER025 => 37f32,
            Self::USER026 => 38f32,
            Self::USER027 => 39f32,
            Self::USER028 => 40f32,
            Self::USER029 => 41f32,
            Self::USER030 => 42f32,
            Self::USER031 => 43f32,
            Self::USER032 => 44f32,
            Self::USER033 => 45f32,
            Self::USER034 => 46f32,
            Self::USER035 => 47f32,
            Self::USER036 => 48f32,
            Self::USER037 => 49f32,
            Self::USER038 => 50f32,
            Self::USER039 => 51f32,
            Self::USER040 => 52f32,
            Self::USER041 => 53f32,
            Self::USER042 => 54f32,
            Self::USER043 => 55f32,
            Self::USER044 => 56f32,
            Self::USER045 => 57f32,
            Self::USER046 => 58f32,
            Self::USER047 => 59f32,
            Self::USER048 => 60f32,
            Self::USER049 => 61f32,
            Self::USER050 => 62f32,
            Self::USER051 => 63f32,
            Self::USER052 => 64f32,
            Self::USER053 => 65f32,
            Self::USER054 => 66f32,
            Self::USER055 => 67f32,
            Self::USER056 => 68f32,
            Self::USER057 => 69f32,
            Self::USER058 => 70f32,
            Self::USER059 => 71f32,
            Self::USER060 => 72f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        let rounded = value.round() as isize;
        match rounded {
            0 => Some(Self::Default),
            1 => Some(Self::Minimum),
            2 => Some(Self::WidebandDyn),
            3 => Some(Self::_1BandDyn),
            4 => Some(Self::_2BandDyn),
            5 => Some(Self::_3BandDyn),
            6 => Some(Self::_4BandDyn),
            7 => Some(Self::LFDensity),
            8 => Some(Self::EdgeDensity),
            9 => Some(Self::MidFocus),
            10 => Some(Self::HFDensity),
            11 => Some(Self::DeEss),
            12 => Some(Self::DeEss2),
            13 => Some(Self::USER001),
            14 => Some(Self::USER002),
            15 => Some(Self::USER003),
            16 => Some(Self::USER004),
            17 => Some(Self::USER005),
            18 => Some(Self::USER006),
            19 => Some(Self::USER007),
            20 => Some(Self::USER008),
            21 => Some(Self::USER009),
            22 => Some(Self::USER010),
            23 => Some(Self::USER011),
            24 => Some(Self::USER012),
            25 => Some(Self::USER013),
            26 => Some(Self::USER014),
            27 => Some(Self::USER015),
            28 => Some(Self::USER016),
            29 => Some(Self::USER017),
            30 => Some(Self::USER018),
            31 => Some(Self::USER019),
            32 => Some(Self::USER020),
            33 => Some(Self::USER021),
            34 => Some(Self::USER022),
            35 => Some(Self::USER023),
            36 => Some(Self::USER024),
            37 => Some(Self::USER025),
            38 => Some(Self::USER026),
            39 => Some(Self::USER027),
            40 => Some(Self::USER028),
            41 => Some(Self::USER029),
            42 => Some(Self::USER030),
            43 => Some(Self::USER031),
            44 => Some(Self::USER032),
            45 => Some(Self::USER033),
            46 => Some(Self::USER034),
            47 => Some(Self::USER035),
            48 => Some(Self::USER036),
            49 => Some(Self::USER037),
            50 => Some(Self::USER038),
            51 => Some(Self::USER039),
            52 => Some(Self::USER040),
            53 => Some(Self::USER041),
            54 => Some(Self::USER042),
            55 => Some(Self::USER043),
            56 => Some(Self::USER044),
            57 => Some(Self::USER045),
            58 => Some(Self::USER046),
            59 => Some(Self::USER047),
            60 => Some(Self::USER048),
            61 => Some(Self::USER049),
            62 => Some(Self::USER050),
            63 => Some(Self::USER051),
            64 => Some(Self::USER052),
            65 => Some(Self::USER053),
            66 => Some(Self::USER054),
            67 => Some(Self::USER055),
            68 => Some(Self::USER056),
            69 => Some(Self::USER057),
            70 => Some(Self::USER058),
            71 => Some(Self::USER059),
            72 => Some(Self::USER060),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band1Selected {
    On,
    Off,
}
impl Band1Selected {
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
pub enum Band1Active {
    On,
    Off,
}
impl Band1Active {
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
pub enum Band1Split {
    On,
    Off,
}
impl Band1Split {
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
pub enum Band2Selected {
    On,
    Off,
}
impl Band2Selected {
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
pub enum Band2Active {
    On,
    Off,
}
impl Band2Active {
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
pub enum Band2Split {
    On,
    Off,
}
impl Band2Split {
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
pub enum Band3Selected {
    On,
    Off,
}
impl Band3Selected {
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
pub enum Band3Active {
    On,
    Off,
}
impl Band3Active {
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
pub enum Band3Split {
    On,
    Off,
}
impl Band3Split {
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
pub enum Band4Selected {
    On,
    Off,
}
impl Band4Selected {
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
pub enum Band4Active {
    On,
    Off,
}
impl Band4Active {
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
pub enum Band4Split {
    On,
    Off,
}
impl Band4Split {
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
pub enum HPSelected {
    On,
    Off,
}
impl HPSelected {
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
pub enum HPActive {
    On,
    Off,
}
impl HPActive {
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
pub enum LPSelected {
    On,
    Off,
}
impl LPSelected {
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
pub enum LPActive {
    On,
    Off,
}
impl LPActive {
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
pub enum WideBandDyn {
    On,
    Off,
}
impl WideBandDyn {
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
pub enum MasterBypass {
    On,
    Off,
}
impl MasterBypass {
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
pub enum DynamicDelta {
    On,
    Off,
}
impl DynamicDelta {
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
pub enum EQAutoGain {
    On,
    Off,
}
impl EQAutoGain {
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
pub enum DisplayEQRange {
    _24DB,
    _12DB,
}
impl DisplayEQRange {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_24DB => 0f32,
            Self::_12DB => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::_24DB
        } else {
            Self::_12DB
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum DisplayFFTFloor {
    _96DB,
    _48DB,
}
impl DisplayFFTFloor {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::_96DB => 0f32,
            Self::_48DB => 1f32,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5f32 {
            Self::_96DB
        } else {
            Self::_48DB
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Solo {
    On,
    Off,
}
impl Solo {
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
    Band1Selected(BoundParam<Band1Selected>),
    Band1Active(BoundParam<Band1Active>),
    Band1Gain(BoundParam<f32>),
    Band1Q(BoundParam<f32>),
    Band1Frequency(BoundParam<f32>),
    Band1Type(BoundParam<Band1Type>),
    Band1Dyn(BoundParam<Band1Dyn>),
    Band1Threshold(BoundParam<f32>),
    Band1Ratio(BoundParam<f32>),
    Band1Split(BoundParam<Band1Split>),
    Band1Attack(BoundParam<f32>),
    Band1Release(BoundParam<f32>),
    Band2Selected(BoundParam<Band2Selected>),
    Band2Active(BoundParam<Band2Active>),
    Band2Gain(BoundParam<f32>),
    Band2Q(BoundParam<f32>),
    Band2Frequency(BoundParam<f32>),
    Band2Type(BoundParam<Band2Type>),
    Band2Dyn(BoundParam<Band2Dyn>),
    Band2Threshold(BoundParam<f32>),
    Band2Ratio(BoundParam<f32>),
    Band2Split(BoundParam<Band2Split>),
    Band2Attack(BoundParam<f32>),
    Band2Release(BoundParam<f32>),
    Band3Selected(BoundParam<Band3Selected>),
    Band3Active(BoundParam<Band3Active>),
    Band3Gain(BoundParam<f32>),
    Band3Q(BoundParam<f32>),
    Band3Frequency(BoundParam<f32>),
    Band3Type(BoundParam<Band3Type>),
    Band3Dyn(BoundParam<Band3Dyn>),
    Band3Threshold(BoundParam<f32>),
    Band3Ratio(BoundParam<f32>),
    Band3Split(BoundParam<Band3Split>),
    Band3Attack(BoundParam<f32>),
    Band3Release(BoundParam<f32>),
    Band4Selected(BoundParam<Band4Selected>),
    Band4Active(BoundParam<Band4Active>),
    Band4Gain(BoundParam<f32>),
    Band4Q(BoundParam<f32>),
    Band4Frequency(BoundParam<f32>),
    Band4Type(BoundParam<Band4Type>),
    Band4Dyn(BoundParam<Band4Dyn>),
    Band4Threshold(BoundParam<f32>),
    Band4Ratio(BoundParam<f32>),
    Band4Split(BoundParam<Band4Split>),
    Band4Attack(BoundParam<f32>),
    Band4Release(BoundParam<f32>),
    HPSelected(BoundParam<HPSelected>),
    HPActive(BoundParam<HPActive>),
    HPFrequency(BoundParam<f32>),
    HPType(BoundParam<HPType>),
    LPSelected(BoundParam<LPSelected>),
    LPActive(BoundParam<LPActive>),
    LPFrequency(BoundParam<f32>),
    LPType(BoundParam<LPType>),
    WideBandGain(BoundParam<f32>),
    WideBandDyn(BoundParam<WideBandDyn>),
    WideBandThreshold(BoundParam<f32>),
    WideBandRatio(BoundParam<f32>),
    WideBandAttack(BoundParam<f32>),
    WideBandRelease(BoundParam<f32>),
    MasterBypass(BoundParam<MasterBypass>),
    DynamicDelta(BoundParam<DynamicDelta>),
    DryMix(BoundParam<f32>),
    OutputGain(BoundParam<f32>),
    EQAutoGain(BoundParam<EQAutoGain>),
    Quality(BoundParam<Quality>),
    Channels(BoundParam<Channels>),
    AnalyzerMode(BoundParam<AnalyzerMode>),
    DisplayEQRange(BoundParam<DisplayEQRange>),
    DisplayFFTFloor(BoundParam<DisplayFFTFloor>),
    SidechainMode(BoundParam<SidechainMode>),
    AnalyzerSpeed(BoundParam<AnalyzerSpeed>),
    Solo(BoundParam<Solo>),
    Program(BoundParam<Program>),
    Bypass(BoundParam<f32>),
    Wet(BoundParam<f32>),
    Delta(BoundParam<f32>),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Band1Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band1Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band2Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 24,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 25,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 26,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 27,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 28,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 29,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 30,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 31,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 32,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 33,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 34,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band3Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 35,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 36,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 37,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 38,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 39,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 40,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 41,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 42,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 43,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 44,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 45,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 46,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Band4Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 47,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HPSelected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 48,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPActive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 49,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPFrequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 50,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::HPType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 51,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPSelected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 52,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPActive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 53,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPFrequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 54,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::LPType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 55,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::WideBandGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 56,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::WideBandDyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 57,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::WideBandThreshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 58,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::WideBandRatio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 59,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::WideBandAttack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 60,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::WideBandRelease(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 61,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::MasterBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 62,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DynamicDelta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 63,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DryMix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 64,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::OutputGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 65,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::EQAutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 66,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 67,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Channels(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 68,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AnalyzerMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 69,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayEQRange(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 70,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayFFTFloor(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 71,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::SidechainMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 72,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AnalyzerSpeed(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 73,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Solo(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 74,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 75,
            value: value.raw.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 76,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 77,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 78,
            value: value.raw,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Band1Selected(BoundParam::<Band1Selected> {
            raw: Band1Selected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        1 => Some(Param::Band1Active(BoundParam::<Band1Active> {
            raw: Band1Active::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        2 => Some(Param::Band1Gain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        3 => Some(Param::Band1Q(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        4 => Some(Param::Band1Frequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        5 => {
            if let Some(value) = Band1Type::from_raw(msg.value) {
                Some(Param::Band1Type(BoundParam::<Band1Type> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        6 => {
            if let Some(value) = Band1Dyn::from_raw(msg.value) {
                Some(Param::Band1Dyn(BoundParam::<Band1Dyn> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        7 => Some(Param::Band1Threshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        8 => Some(Param::Band1Ratio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        9 => Some(Param::Band1Split(BoundParam::<Band1Split> {
            raw: Band1Split::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        10 => Some(Param::Band1Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        11 => Some(Param::Band1Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        12 => Some(Param::Band2Selected(BoundParam::<Band2Selected> {
            raw: Band2Selected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        13 => Some(Param::Band2Active(BoundParam::<Band2Active> {
            raw: Band2Active::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        14 => Some(Param::Band2Gain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        15 => Some(Param::Band2Q(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        16 => Some(Param::Band2Frequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        17 => {
            if let Some(value) = Band2Type::from_raw(msg.value) {
                Some(Param::Band2Type(BoundParam::<Band2Type> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        18 => {
            if let Some(value) = Band2Dyn::from_raw(msg.value) {
                Some(Param::Band2Dyn(BoundParam::<Band2Dyn> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        19 => Some(Param::Band2Threshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        20 => Some(Param::Band2Ratio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        21 => Some(Param::Band2Split(BoundParam::<Band2Split> {
            raw: Band2Split::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        22 => Some(Param::Band2Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        23 => Some(Param::Band2Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        24 => Some(Param::Band3Selected(BoundParam::<Band3Selected> {
            raw: Band3Selected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        25 => Some(Param::Band3Active(BoundParam::<Band3Active> {
            raw: Band3Active::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        26 => Some(Param::Band3Gain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        27 => Some(Param::Band3Q(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        28 => Some(Param::Band3Frequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        29 => {
            if let Some(value) = Band3Type::from_raw(msg.value) {
                Some(Param::Band3Type(BoundParam::<Band3Type> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        30 => {
            if let Some(value) = Band3Dyn::from_raw(msg.value) {
                Some(Param::Band3Dyn(BoundParam::<Band3Dyn> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        31 => Some(Param::Band3Threshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        32 => Some(Param::Band3Ratio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        33 => Some(Param::Band3Split(BoundParam::<Band3Split> {
            raw: Band3Split::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        34 => Some(Param::Band3Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        35 => Some(Param::Band3Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        36 => Some(Param::Band4Selected(BoundParam::<Band4Selected> {
            raw: Band4Selected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        37 => Some(Param::Band4Active(BoundParam::<Band4Active> {
            raw: Band4Active::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        38 => Some(Param::Band4Gain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        39 => Some(Param::Band4Q(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        40 => Some(Param::Band4Frequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        41 => {
            if let Some(value) = Band4Type::from_raw(msg.value) {
                Some(Param::Band4Type(BoundParam::<Band4Type> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        42 => {
            if let Some(value) = Band4Dyn::from_raw(msg.value) {
                Some(Param::Band4Dyn(BoundParam::<Band4Dyn> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        43 => Some(Param::Band4Threshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        44 => Some(Param::Band4Ratio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        45 => Some(Param::Band4Split(BoundParam::<Band4Split> {
            raw: Band4Split::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        46 => Some(Param::Band4Attack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        47 => Some(Param::Band4Release(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        48 => Some(Param::HPSelected(BoundParam::<HPSelected> {
            raw: HPSelected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        49 => Some(Param::HPActive(BoundParam::<HPActive> {
            raw: HPActive::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        50 => Some(Param::HPFrequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        51 => {
            if let Some(value) = HPType::from_raw(msg.value) {
                Some(Param::HPType(BoundParam::<HPType> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        52 => Some(Param::LPSelected(BoundParam::<LPSelected> {
            raw: LPSelected::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        53 => Some(Param::LPActive(BoundParam::<LPActive> {
            raw: LPActive::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        54 => Some(Param::LPFrequency(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        55 => {
            if let Some(value) = LPType::from_raw(msg.value) {
                Some(Param::LPType(BoundParam::<LPType> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        56 => Some(Param::WideBandGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        57 => Some(Param::WideBandDyn(BoundParam::<WideBandDyn> {
            raw: WideBandDyn::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        58 => Some(Param::WideBandThreshold(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        59 => Some(Param::WideBandRatio(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        60 => Some(Param::WideBandAttack(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        61 => Some(Param::WideBandRelease(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        62 => Some(Param::MasterBypass(BoundParam::<MasterBypass> {
            raw: MasterBypass::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        63 => Some(Param::DynamicDelta(BoundParam::<DynamicDelta> {
            raw: DynamicDelta::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        64 => Some(Param::DryMix(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        65 => Some(Param::OutputGain(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        66 => Some(Param::EQAutoGain(BoundParam::<EQAutoGain> {
            raw: EQAutoGain::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        67 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(BoundParam::<Quality> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        68 => {
            if let Some(value) = Channels::from_raw(msg.value) {
                Some(Param::Channels(BoundParam::<Channels> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        69 => {
            if let Some(value) = AnalyzerMode::from_raw(msg.value) {
                Some(Param::AnalyzerMode(BoundParam::<AnalyzerMode> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        70 => Some(Param::DisplayEQRange(BoundParam::<DisplayEQRange> {
            raw: DisplayEQRange::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        71 => Some(Param::DisplayFFTFloor(BoundParam::<DisplayFFTFloor> {
            raw: DisplayFFTFloor::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        72 => {
            if let Some(value) = SidechainMode::from_raw(msg.value) {
                Some(Param::SidechainMode(BoundParam::<SidechainMode> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        73 => {
            if let Some(value) = AnalyzerSpeed::from_raw(msg.value) {
                Some(Param::AnalyzerSpeed(BoundParam::<AnalyzerSpeed> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        74 => Some(Param::Solo(BoundParam::<Solo> {
            raw: Solo::from_raw(msg.value),
            formatted: msg.formatted_value,
        })),
        75 => {
            if let Some(value) = Program::from_raw(msg.value) {
                Some(Param::Program(BoundParam::<Program> {
                    raw: value,
                    formatted: msg.formatted_value,
                }))
            } else {
                None
            }
        }
        76 => Some(Param::Bypass(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        77 => Some(Param::Wet(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        78 => Some(Param::Delta(BoundParam::<f32> {
            raw: msg.value,
            formatted: msg.formatted_value,
        })),
        _ => None,
    }
}
