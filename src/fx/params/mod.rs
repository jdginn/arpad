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

#[cfg(test)]
mod tests {
    use super::tdr_nova_vst::{self, Band1Active, Band1Type, Param};
    use crate::track::{FXParamValue, TrackMsg};
    use uuid::Uuid;

    #[test]
    fn discrete_params_round_trip_normalized_osc_values() {
        for (variant, value) in [
            (Band1Type::LowS, 0.0),
            (Band1Type::Bell, 0.5),
            (Band1Type::HighS, 1.0),
        ] {
            assert_eq!(variant.to_raw(), value);
            assert_eq!(Band1Type::from_raw(value), Some(variant));
            let TrackMsg::FXParamValue(encoded) =
                tdr_nova_vst::encode_trackmsg(Uuid::nil(), 2, Param::Band1Type(variant))
            else {
                panic!("expected FX parameter value");
            };
            assert_eq!(encoded.value, value);
            assert_eq!(
                tdr_nova_vst::decode_trackmsg(FXParamValue { value, ..encoded }),
                Some(Param::Band1Type(variant))
            );
        }
        assert_eq!(Band1Type::from_raw(-0.1), None);
        assert_eq!(Band1Type::from_raw(1.1), None);
        assert_eq!(Band1Type::from_raw(f32::NAN), None);
        for variant in [Band1Active::On, Band1Active::Off] {
            assert_eq!(Band1Active::from_raw(variant.to_raw()), variant);
        }
    }
}
