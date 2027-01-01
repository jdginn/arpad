use uuid::Uuid;

use crate::modes::bound_param::{Kind, ParamKind};
use crate::fx::channel_strip_adapters::FxAdapterTyped;
use crate::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

#[path = "generated/_1175compressor.rs"]
pub mod _1175compressor;
#[path = "generated/mju_cjr_au.rs"]
pub mod mju_cjr_au;
#[path = "generated/mju_cjr_vst.rs"]
pub mod mju_cjr_vst;
#[path = "generated/rea_comp.rs"]
pub mod rea_comp;
#[path = "generated/rea_eq.rs"]
pub mod rea_eq;
#[path = "generated/tdr_molotok_au.rs"]
pub mod tdr_molotok_au;
#[path = "generated/tdr_molotok_vst.rs"]
pub mod tdr_molotok_vst;
#[path = "generated/tdr_nova_au.rs"]
pub mod tdr_nova_au;
#[path = "generated/tdr_nova_vst.rs"]
pub mod tdr_nova_vst;
#[path = "generated/tdrvos_slick_eq_au.rs"]
pub mod tdrvos_slick_eq_au;
#[path = "generated/tdrvos_slick_eq_vst.rs"]
pub mod tdrvos_slick_eq_vst;
#[path = "generated/tdrvos_slick_eqge_au.rs"]
pub mod tdrvos_slick_eqge_au;
#[path = "generated/tdrvos_slick_eqge_vst.rs"]
pub mod tdrvos_slick_eqge_vst;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxId {
    MJUCjr_AU,
    MJUCjr_VST,
    ReaComp,
    ReaEQ,
    TDRMolotok_AU,
    TDRMolotok_VST,
    TDRNova_AU,
    TDRNova_VST,
    TDRVOSSlickEQGE_AU,
    TDRVOSSlickEQGE_VST,
    TDRVOSSlickEQ_AU,
    TDRVOSSlickEQ_VST,
    _1175Compressor,
}
