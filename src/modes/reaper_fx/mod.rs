use uuid::Uuid;

use crate::modes::bound_param::{Kind, ParamKind};
use crate::modes::reaper_fx_adapters::FxAdapterTyped;
use crate::modes::widget::EncoderTurn;
use crate::track;
use rotary_enum_derive::RotaryEnum;

pub mod _1175compressor;
pub mod mju_cjr_au;
pub mod mju_cjr_vst;
pub mod rea_comp;
pub mod rea_eq;
pub mod tdr_molotok_au;
pub mod tdr_molotok_vst;
pub mod tdr_nova_au;
pub mod tdr_nova_vst;
pub mod tdrvos_slick_eq_au;
pub mod tdrvos_slick_eq_vst;
pub mod tdrvos_slick_eqge_au;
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
