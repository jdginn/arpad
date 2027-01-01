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
