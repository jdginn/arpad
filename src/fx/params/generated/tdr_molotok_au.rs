use uuid::Uuid;

use crate::fx::channel_strip_adapters::FxAdapterTyped;
use crate::modes::bound_param::{Kind, ParamKind};
use crate::track;
use crate::widget::EncoderTurn;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "AU: TDR Molotok (Tokyo Dawn Labs)";

pub type SCFilterFreq = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum SCFilterOn {
    On,
    Off,
}
impl SCFilterOn {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for SCFilterOn {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Attack = f32;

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
            Self::_00 => 0f32 / 10f32,
            Self::_01 => 1f32 / 10f32,
            Self::_02 => 2f32 / 10f32,
            Self::_03 => 3f32 / 10f32,
            Self::_04 => 4f32 / 10f32,
            Self::_05 => 5f32 / 10f32,
            Self::_06 => 6f32 / 10f32,
            Self::_07 => 7f32 / 10f32,
            Self::_08 => 8f32 / 10f32,
            Self::_09 => 9f32 / 10f32,
            Self::_10 => 10f32 / 10f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 10f32).round() as isize;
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

impl Kind for Mode {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Release = f32;

pub type Ratio = f32;

pub type Thresh = f32;

pub type Knee = f32;

pub type Makeup = f32;

pub type DryMix = f32;

pub type Output = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum StereoMode {
    On,
    Off,
}
impl StereoMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for StereoMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Live => 0f32 / 2f32,
            Self::Eco => 1f32 / 2f32,
            Self::Precise => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Live),
            1 => Some(Self::Eco),
            2 => Some(Self::Precise),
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
pub enum Bypass {
    On,
    Off,
}
impl Bypass {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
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
pub enum SidechainMode {
    On,
    Off,
}
impl SidechainMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for SidechainMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Delta {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::_2DB => 0f32 / 8f32,
            Self::_3DB => 1f32 / 8f32,
            Self::_4DB => 2f32 / 8f32,
            Self::_6DB => 3f32 / 8f32,
            Self::_9DB => 4f32 / 8f32,
            Self::_12DB => 5f32 / 8f32,
            Self::_18DB => 6f32 / 8f32,
            Self::_24DB => 7f32 / 8f32,
            Self::_32DB => 8f32 / 8f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 8f32).round() as isize;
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

impl Kind for MeterRange {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterMode {
    On,
    Off,
}
impl MeterMode {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for MeterMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterSource {
    On,
    Off,
}
impl MeterSource {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for MeterSource {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum MeterSpeed {
    On,
    Off,
}
impl MeterSpeed {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::On => 0.0,
            Self::Off => 1.0,
        }
    }
    pub fn from_raw(value: f32) -> Self {
        if value >= 0.5 {
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for MeterSpeed {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type ReaperBypass = f32;

pub type ReaperWet = f32;

pub type ReaperDelta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    SCFilterFreq(SCFilterFreq),
    SCFilterOn(SCFilterOn),
    Attack(Attack),
    Mode(Mode),
    Release(Release),
    Ratio(Ratio),
    Thresh(Thresh),
    Knee(Knee),
    Makeup(Makeup),
    DryMix(DryMix),
    Output(Output),
    StereoMode(StereoMode),
    Quality(Quality),
    Bypass(Bypass),
    SidechainMode(SidechainMode),
    Delta(Delta),
    MeterRange(MeterRange),
    MeterMode(MeterMode),
    MeterSource(MeterSource),
    MeterSpeed(MeterSpeed),
    ReaperBypass(ReaperBypass),
    ReaperWet(ReaperWet),
    ReaperDelta(ReaperDelta),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::SCFilterFreq(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::SCFilterOn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Mode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value.to_raw(),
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
        Param::Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Thresh(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Knee(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Makeup(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::DryMix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Output(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::StereoMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::SidechainMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MeterRange(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MeterMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MeterSource(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::MeterSpeed(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::ReaperBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperWet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::ReaperDelta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::SCFilterFreq(msg.value)),
        1 => Some(Param::SCFilterOn(SCFilterOn::from_raw(msg.value))),
        2 => Some(Param::Attack(msg.value)),
        3 => {
            if let Some(value) = Mode::from_raw(msg.value) {
                Some(Param::Mode(value))
            } else {
                None
            }
        }
        4 => Some(Param::Release(msg.value)),
        5 => Some(Param::Ratio(msg.value)),
        6 => Some(Param::Thresh(msg.value)),
        7 => Some(Param::Knee(msg.value)),
        8 => Some(Param::Makeup(msg.value)),
        9 => Some(Param::DryMix(msg.value)),
        10 => Some(Param::Output(msg.value)),
        11 => Some(Param::StereoMode(StereoMode::from_raw(msg.value))),
        12 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(value))
            } else {
                None
            }
        }
        13 => Some(Param::Bypass(Bypass::from_raw(msg.value))),
        14 => Some(Param::SidechainMode(SidechainMode::from_raw(msg.value))),
        15 => Some(Param::Delta(Delta::from_raw(msg.value))),
        16 => {
            if let Some(value) = MeterRange::from_raw(msg.value) {
                Some(Param::MeterRange(value))
            } else {
                None
            }
        }
        17 => Some(Param::MeterMode(MeterMode::from_raw(msg.value))),
        18 => Some(Param::MeterSource(MeterSource::from_raw(msg.value))),
        19 => Some(Param::MeterSpeed(MeterSpeed::from_raw(msg.value))),
        20 => Some(Param::ReaperBypass(msg.value)),
        21 => Some(Param::ReaperWet(msg.value)),
        22 => Some(Param::ReaperDelta(msg.value)),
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
