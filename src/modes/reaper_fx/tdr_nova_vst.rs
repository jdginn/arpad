use uuid::Uuid;

use crate::modes::bound_param::{Kind, ParamKind};
use crate::modes::reaper_fx_adapters::FxAdapterTyped;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub const FX_NAME: &str = "VST3: TDR Nova (Tokyo Dawn Labs)";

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band1Selected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band1Active {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band1Gain = f32;

pub type Band1Q = f32;

pub type Band1Frequency = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band1Type {
    LowS,
    Bell,
    HighS,
}
impl Band1Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32 / 2f32,
            Self::Bell => 1f32 / 2f32,
            Self::HighS => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

impl Kind for Band1Type {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off => 0f32 / 2f32,
            Self::On => 1f32 / 2f32,
            Self::Sticky => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

impl Kind for Band1Dyn {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Band1Threshold = f32;

pub type Band1Ratio = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band1Split {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band1Attack = f32;

pub type Band1Release = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band2Selected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band2Active {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band2Gain = f32;

pub type Band2Q = f32;

pub type Band2Frequency = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band2Type {
    LowS,
    Bell,
    HighS,
}
impl Band2Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32 / 2f32,
            Self::Bell => 1f32 / 2f32,
            Self::HighS => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

impl Kind for Band2Type {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off => 0f32 / 2f32,
            Self::On => 1f32 / 2f32,
            Self::Sticky => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

impl Kind for Band2Dyn {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Band2Threshold = f32;

pub type Band2Ratio = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band2Split {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band2Attack = f32;

pub type Band2Release = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band3Selected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band3Active {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band3Gain = f32;

pub type Band3Q = f32;

pub type Band3Frequency = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band3Type {
    LowS,
    Bell,
    HighS,
}
impl Band3Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32 / 2f32,
            Self::Bell => 1f32 / 2f32,
            Self::HighS => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

impl Kind for Band3Type {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off => 0f32 / 2f32,
            Self::On => 1f32 / 2f32,
            Self::Sticky => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

impl Kind for Band3Dyn {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Band3Threshold = f32;

pub type Band3Ratio = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band3Split {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band3Attack = f32;

pub type Band3Release = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band4Selected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band4Active {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band4Gain = f32;

pub type Band4Q = f32;

pub type Band4Frequency = f32;

#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]
pub enum Band4Type {
    LowS,
    Bell,
    HighS,
}
impl Band4Type {
    pub fn to_raw(self) -> f32 {
        match self {
            Self::LowS => 0f32 / 2f32,
            Self::Bell => 1f32 / 2f32,
            Self::HighS => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::LowS),
            1 => Some(Self::Bell),
            2 => Some(Self::HighS),
            _ => None,
        }
    }
}

impl Kind for Band4Type {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off => 0f32 / 2f32,
            Self::On => 1f32 / 2f32,
            Self::Sticky => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Off),
            1 => Some(Self::On),
            2 => Some(Self::Sticky),
            _ => None,
        }
    }
}

impl Kind for Band4Dyn {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Band4Threshold = f32;

pub type Band4Ratio = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Band4Split {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type Band4Attack = f32;

pub type Band4Release = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for HPSelected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for HPActive {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type HPFrequency = f32;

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
            Self::_6dBOct => 0f32 / 3f32,
            Self::_12dBOct => 1f32 / 3f32,
            Self::_24dBOct => 2f32 / 3f32,
            Self::_72dBOct => 3f32 / 3f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 3f32).round() as isize;
        match rounded {
            0 => Some(Self::_6dBOct),
            1 => Some(Self::_12dBOct),
            2 => Some(Self::_24dBOct),
            3 => Some(Self::_72dBOct),
            _ => None,
        }
    }
}

impl Kind for HPType {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for LPSelected {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for LPActive {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type LPFrequency = f32;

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
            Self::_6dBOct => 0f32 / 3f32,
            Self::_12dBOct => 1f32 / 3f32,
            Self::_24dBOct => 2f32 / 3f32,
            Self::_72dBOct => 3f32 / 3f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 3f32).round() as isize;
        match rounded {
            0 => Some(Self::_6dBOct),
            1 => Some(Self::_12dBOct),
            2 => Some(Self::_24dBOct),
            3 => Some(Self::_72dBOct),
            _ => None,
        }
    }
}

impl Kind for LPType {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type WideBandGain = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for WideBandDyn {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type WideBandThreshold = f32;

pub type WideBandRatio = f32;

pub type WideBandAttack = f32;

pub type WideBandRelease = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for MasterBypass {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for DynamicDelta {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
    }
}

pub type DryMix = f32;

pub type OutputGain = f32;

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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for EQAutoGain {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Eco => 0f32 / 2f32,
            Self::Precise => 1f32 / 2f32,
            Self::Precise2 => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Eco),
            1 => Some(Self::Precise),
            2 => Some(Self::Precise2),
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

impl Kind for Channels {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::AnalyzerIn => 0f32 / 4f32,
            Self::AnalyzerOut => 1f32 / 4f32,
            Self::AnalyzerSC => 2f32 / 4f32,
            Self::AnalyzerOff => 3f32 / 4f32,
            Self::DisplayHidden => 4f32 / 4f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 4f32).round() as isize;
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

impl Kind for AnalyzerMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::_12DB
        } else {
            Self::_24DB
        }
    }
}

impl Kind for DisplayEQRange {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::_48DB
        } else {
            Self::_96DB
        }
    }
}

impl Kind for DisplayFFTFloor {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::IntSC => 0f32 / 2f32,
            Self::ExtSC => 1f32 / 2f32,
            Self::IntSC2 => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::IntSC),
            1 => Some(Self::ExtSC),
            2 => Some(Self::IntSC2),
            _ => None,
        }
    }
}

impl Kind for SidechainMode {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Fast => 0f32 / 2f32,
            Self::Normal => 1f32 / 2f32,
            Self::Original => 2f32 / 2f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 2f32).round() as isize;
        match rounded {
            0 => Some(Self::Fast),
            1 => Some(Self::Normal),
            2 => Some(Self::Original),
            _ => None,
        }
    }
}

impl Kind for AnalyzerSpeed {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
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
            Self::Off
        } else {
            Self::On
        }
    }
}

impl Kind for Solo {
    fn kind(&self) -> ParamKind {
        ParamKind::Toggle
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
            Self::Default => 0f32 / 72f32,
            Self::Minimum => 1f32 / 72f32,
            Self::WidebandDyn => 2f32 / 72f32,
            Self::_1BandDyn => 3f32 / 72f32,
            Self::_2BandDyn => 4f32 / 72f32,
            Self::_3BandDyn => 5f32 / 72f32,
            Self::_4BandDyn => 6f32 / 72f32,
            Self::LFDensity => 7f32 / 72f32,
            Self::EdgeDensity => 8f32 / 72f32,
            Self::MidFocus => 9f32 / 72f32,
            Self::HFDensity => 10f32 / 72f32,
            Self::DeEss => 11f32 / 72f32,
            Self::DeEss2 => 12f32 / 72f32,
            Self::USER001 => 13f32 / 72f32,
            Self::USER002 => 14f32 / 72f32,
            Self::USER003 => 15f32 / 72f32,
            Self::USER004 => 16f32 / 72f32,
            Self::USER005 => 17f32 / 72f32,
            Self::USER006 => 18f32 / 72f32,
            Self::USER007 => 19f32 / 72f32,
            Self::USER008 => 20f32 / 72f32,
            Self::USER009 => 21f32 / 72f32,
            Self::USER010 => 22f32 / 72f32,
            Self::USER011 => 23f32 / 72f32,
            Self::USER012 => 24f32 / 72f32,
            Self::USER013 => 25f32 / 72f32,
            Self::USER014 => 26f32 / 72f32,
            Self::USER015 => 27f32 / 72f32,
            Self::USER016 => 28f32 / 72f32,
            Self::USER017 => 29f32 / 72f32,
            Self::USER018 => 30f32 / 72f32,
            Self::USER019 => 31f32 / 72f32,
            Self::USER020 => 32f32 / 72f32,
            Self::USER021 => 33f32 / 72f32,
            Self::USER022 => 34f32 / 72f32,
            Self::USER023 => 35f32 / 72f32,
            Self::USER024 => 36f32 / 72f32,
            Self::USER025 => 37f32 / 72f32,
            Self::USER026 => 38f32 / 72f32,
            Self::USER027 => 39f32 / 72f32,
            Self::USER028 => 40f32 / 72f32,
            Self::USER029 => 41f32 / 72f32,
            Self::USER030 => 42f32 / 72f32,
            Self::USER031 => 43f32 / 72f32,
            Self::USER032 => 44f32 / 72f32,
            Self::USER033 => 45f32 / 72f32,
            Self::USER034 => 46f32 / 72f32,
            Self::USER035 => 47f32 / 72f32,
            Self::USER036 => 48f32 / 72f32,
            Self::USER037 => 49f32 / 72f32,
            Self::USER038 => 50f32 / 72f32,
            Self::USER039 => 51f32 / 72f32,
            Self::USER040 => 52f32 / 72f32,
            Self::USER041 => 53f32 / 72f32,
            Self::USER042 => 54f32 / 72f32,
            Self::USER043 => 55f32 / 72f32,
            Self::USER044 => 56f32 / 72f32,
            Self::USER045 => 57f32 / 72f32,
            Self::USER046 => 58f32 / 72f32,
            Self::USER047 => 59f32 / 72f32,
            Self::USER048 => 60f32 / 72f32,
            Self::USER049 => 61f32 / 72f32,
            Self::USER050 => 62f32 / 72f32,
            Self::USER051 => 63f32 / 72f32,
            Self::USER052 => 64f32 / 72f32,
            Self::USER053 => 65f32 / 72f32,
            Self::USER054 => 66f32 / 72f32,
            Self::USER055 => 67f32 / 72f32,
            Self::USER056 => 68f32 / 72f32,
            Self::USER057 => 69f32 / 72f32,
            Self::USER058 => 70f32 / 72f32,
            Self::USER059 => 71f32 / 72f32,
            Self::USER060 => 72f32 / 72f32,
        }
    }
    pub fn from_raw(value: f32) -> Option<Self> {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }
        let rounded = (value * 72f32).round() as isize;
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

impl Kind for Program {
    fn kind(&self) -> ParamKind {
        ParamKind::Enum
    }
}

pub type Bypass = f32;

pub type Wet = f32;

pub type Delta = f32;

#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Band1Selected(Band1Selected),
    Band1Active(Band1Active),
    Band1Gain(Band1Gain),
    Band1Q(Band1Q),
    Band1Frequency(Band1Frequency),
    Band1Type(Band1Type),
    Band1Dyn(Band1Dyn),
    Band1Threshold(Band1Threshold),
    Band1Ratio(Band1Ratio),
    Band1Split(Band1Split),
    Band1Attack(Band1Attack),
    Band1Release(Band1Release),
    Band2Selected(Band2Selected),
    Band2Active(Band2Active),
    Band2Gain(Band2Gain),
    Band2Q(Band2Q),
    Band2Frequency(Band2Frequency),
    Band2Type(Band2Type),
    Band2Dyn(Band2Dyn),
    Band2Threshold(Band2Threshold),
    Band2Ratio(Band2Ratio),
    Band2Split(Band2Split),
    Band2Attack(Band2Attack),
    Band2Release(Band2Release),
    Band3Selected(Band3Selected),
    Band3Active(Band3Active),
    Band3Gain(Band3Gain),
    Band3Q(Band3Q),
    Band3Frequency(Band3Frequency),
    Band3Type(Band3Type),
    Band3Dyn(Band3Dyn),
    Band3Threshold(Band3Threshold),
    Band3Ratio(Band3Ratio),
    Band3Split(Band3Split),
    Band3Attack(Band3Attack),
    Band3Release(Band3Release),
    Band4Selected(Band4Selected),
    Band4Active(Band4Active),
    Band4Gain(Band4Gain),
    Band4Q(Band4Q),
    Band4Frequency(Band4Frequency),
    Band4Type(Band4Type),
    Band4Dyn(Band4Dyn),
    Band4Threshold(Band4Threshold),
    Band4Ratio(Band4Ratio),
    Band4Split(Band4Split),
    Band4Attack(Band4Attack),
    Band4Release(Band4Release),
    HPSelected(HPSelected),
    HPActive(HPActive),
    HPFrequency(HPFrequency),
    HPType(HPType),
    LPSelected(LPSelected),
    LPActive(LPActive),
    LPFrequency(LPFrequency),
    LPType(LPType),
    WideBandGain(WideBandGain),
    WideBandDyn(WideBandDyn),
    WideBandThreshold(WideBandThreshold),
    WideBandRatio(WideBandRatio),
    WideBandAttack(WideBandAttack),
    WideBandRelease(WideBandRelease),
    MasterBypass(MasterBypass),
    DynamicDelta(DynamicDelta),
    DryMix(DryMix),
    OutputGain(OutputGain),
    EQAutoGain(EQAutoGain),
    Quality(Quality),
    Channels(Channels),
    AnalyzerMode(AnalyzerMode),
    DisplayEQRange(DisplayEQRange),
    DisplayFFTFloor(DisplayFFTFloor),
    SidechainMode(SidechainMode),
    AnalyzerSpeed(AnalyzerSpeed),
    Solo(Solo),
    Program(Program),
    Bypass(Bypass),
    Wet(Wet),
    Delta(Delta),
}
pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {
    match param {
        Param::Band1Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 0,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 1,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 2,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 3,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 4,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 5,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 6,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 7,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 8,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 9,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band1Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 10,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band1Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 11,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 12,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 13,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 14,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 15,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 16,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 17,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 18,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 19,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 20,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 21,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band2Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 22,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band2Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 23,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 24,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 25,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 26,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 27,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 28,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 29,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 30,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 31,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 32,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 33,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band3Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 34,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band3Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 35,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Selected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 36,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Active(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 37,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Gain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 38,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Q(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 39,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Frequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 40,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Type(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 41,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Dyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 42,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Threshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 43,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Ratio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 44,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Split(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 45,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Band4Attack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 46,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Band4Release(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 47,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::HPSelected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 48,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPActive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 49,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::HPFrequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 50,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::HPType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 51,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPSelected(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 52,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPActive(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 53,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::LPFrequency(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 54,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::LPType(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 55,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::WideBandGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 56,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::WideBandDyn(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 57,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::WideBandThreshold(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 58,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::WideBandRatio(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 59,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::WideBandAttack(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 60,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::WideBandRelease(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 61,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::MasterBypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 62,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DynamicDelta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 63,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DryMix(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 64,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::OutputGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 65,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::EQAutoGain(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 66,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Quality(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 67,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Channels(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 68,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AnalyzerMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 69,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayEQRange(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 70,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::DisplayFFTFloor(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 71,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::SidechainMode(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 72,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::AnalyzerSpeed(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 73,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Solo(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 74,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Program(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 75,
            value: value.to_raw(),
            formatted_value: None,
        }
        .into(),
        Param::Bypass(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 76,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Wet(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 77,
            value: value,
            formatted_value: None,
        }
        .into(),
        Param::Delta(value) => track::FXParamValue {
            track_guid,
            fx_index,
            param_index: 78,
            value: value,
            formatted_value: None,
        }
        .into(),
    }
}
pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {
    match msg.param_index {
        0 => Some(Param::Band1Selected(Band1Selected::from_raw(msg.value))),
        1 => Some(Param::Band1Active(Band1Active::from_raw(msg.value))),
        2 => Some(Param::Band1Gain(msg.value)),
        3 => Some(Param::Band1Q(msg.value)),
        4 => Some(Param::Band1Frequency(msg.value)),
        5 => {
            if let Some(value) = Band1Type::from_raw(msg.value) {
                Some(Param::Band1Type(value))
            } else {
                None
            }
        }
        6 => {
            if let Some(value) = Band1Dyn::from_raw(msg.value) {
                Some(Param::Band1Dyn(value))
            } else {
                None
            }
        }
        7 => Some(Param::Band1Threshold(msg.value)),
        8 => Some(Param::Band1Ratio(msg.value)),
        9 => Some(Param::Band1Split(Band1Split::from_raw(msg.value))),
        10 => Some(Param::Band1Attack(msg.value)),
        11 => Some(Param::Band1Release(msg.value)),
        12 => Some(Param::Band2Selected(Band2Selected::from_raw(msg.value))),
        13 => Some(Param::Band2Active(Band2Active::from_raw(msg.value))),
        14 => Some(Param::Band2Gain(msg.value)),
        15 => Some(Param::Band2Q(msg.value)),
        16 => Some(Param::Band2Frequency(msg.value)),
        17 => {
            if let Some(value) = Band2Type::from_raw(msg.value) {
                Some(Param::Band2Type(value))
            } else {
                None
            }
        }
        18 => {
            if let Some(value) = Band2Dyn::from_raw(msg.value) {
                Some(Param::Band2Dyn(value))
            } else {
                None
            }
        }
        19 => Some(Param::Band2Threshold(msg.value)),
        20 => Some(Param::Band2Ratio(msg.value)),
        21 => Some(Param::Band2Split(Band2Split::from_raw(msg.value))),
        22 => Some(Param::Band2Attack(msg.value)),
        23 => Some(Param::Band2Release(msg.value)),
        24 => Some(Param::Band3Selected(Band3Selected::from_raw(msg.value))),
        25 => Some(Param::Band3Active(Band3Active::from_raw(msg.value))),
        26 => Some(Param::Band3Gain(msg.value)),
        27 => Some(Param::Band3Q(msg.value)),
        28 => Some(Param::Band3Frequency(msg.value)),
        29 => {
            if let Some(value) = Band3Type::from_raw(msg.value) {
                Some(Param::Band3Type(value))
            } else {
                None
            }
        }
        30 => {
            if let Some(value) = Band3Dyn::from_raw(msg.value) {
                Some(Param::Band3Dyn(value))
            } else {
                None
            }
        }
        31 => Some(Param::Band3Threshold(msg.value)),
        32 => Some(Param::Band3Ratio(msg.value)),
        33 => Some(Param::Band3Split(Band3Split::from_raw(msg.value))),
        34 => Some(Param::Band3Attack(msg.value)),
        35 => Some(Param::Band3Release(msg.value)),
        36 => Some(Param::Band4Selected(Band4Selected::from_raw(msg.value))),
        37 => Some(Param::Band4Active(Band4Active::from_raw(msg.value))),
        38 => Some(Param::Band4Gain(msg.value)),
        39 => Some(Param::Band4Q(msg.value)),
        40 => Some(Param::Band4Frequency(msg.value)),
        41 => {
            if let Some(value) = Band4Type::from_raw(msg.value) {
                Some(Param::Band4Type(value))
            } else {
                None
            }
        }
        42 => {
            if let Some(value) = Band4Dyn::from_raw(msg.value) {
                Some(Param::Band4Dyn(value))
            } else {
                None
            }
        }
        43 => Some(Param::Band4Threshold(msg.value)),
        44 => Some(Param::Band4Ratio(msg.value)),
        45 => Some(Param::Band4Split(Band4Split::from_raw(msg.value))),
        46 => Some(Param::Band4Attack(msg.value)),
        47 => Some(Param::Band4Release(msg.value)),
        48 => Some(Param::HPSelected(HPSelected::from_raw(msg.value))),
        49 => Some(Param::HPActive(HPActive::from_raw(msg.value))),
        50 => Some(Param::HPFrequency(msg.value)),
        51 => {
            if let Some(value) = HPType::from_raw(msg.value) {
                Some(Param::HPType(value))
            } else {
                None
            }
        }
        52 => Some(Param::LPSelected(LPSelected::from_raw(msg.value))),
        53 => Some(Param::LPActive(LPActive::from_raw(msg.value))),
        54 => Some(Param::LPFrequency(msg.value)),
        55 => {
            if let Some(value) = LPType::from_raw(msg.value) {
                Some(Param::LPType(value))
            } else {
                None
            }
        }
        56 => Some(Param::WideBandGain(msg.value)),
        57 => Some(Param::WideBandDyn(WideBandDyn::from_raw(msg.value))),
        58 => Some(Param::WideBandThreshold(msg.value)),
        59 => Some(Param::WideBandRatio(msg.value)),
        60 => Some(Param::WideBandAttack(msg.value)),
        61 => Some(Param::WideBandRelease(msg.value)),
        62 => Some(Param::MasterBypass(MasterBypass::from_raw(msg.value))),
        63 => Some(Param::DynamicDelta(DynamicDelta::from_raw(msg.value))),
        64 => Some(Param::DryMix(msg.value)),
        65 => Some(Param::OutputGain(msg.value)),
        66 => Some(Param::EQAutoGain(EQAutoGain::from_raw(msg.value))),
        67 => {
            if let Some(value) = Quality::from_raw(msg.value) {
                Some(Param::Quality(value))
            } else {
                None
            }
        }
        68 => {
            if let Some(value) = Channels::from_raw(msg.value) {
                Some(Param::Channels(value))
            } else {
                None
            }
        }
        69 => {
            if let Some(value) = AnalyzerMode::from_raw(msg.value) {
                Some(Param::AnalyzerMode(value))
            } else {
                None
            }
        }
        70 => Some(Param::DisplayEQRange(DisplayEQRange::from_raw(msg.value))),
        71 => Some(Param::DisplayFFTFloor(DisplayFFTFloor::from_raw(msg.value))),
        72 => {
            if let Some(value) = SidechainMode::from_raw(msg.value) {
                Some(Param::SidechainMode(value))
            } else {
                None
            }
        }
        73 => {
            if let Some(value) = AnalyzerSpeed::from_raw(msg.value) {
                Some(Param::AnalyzerSpeed(value))
            } else {
                None
            }
        }
        74 => Some(Param::Solo(Solo::from_raw(msg.value))),
        75 => {
            if let Some(value) = Program::from_raw(msg.value) {
                Some(Param::Program(value))
            } else {
                None
            }
        }
        76 => Some(Param::Bypass(msg.value)),
        77 => Some(Param::Wet(msg.value)),
        78 => Some(Param::Delta(msg.value)),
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
