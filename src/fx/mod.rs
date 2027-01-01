pub mod channel_strip_adapters;
pub mod params;
pub mod widgets;

#[cfg(test)]
mod tests {
    use super::params::tdr_nova_vst::{self, Band1Active, Band1Type, Param};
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
