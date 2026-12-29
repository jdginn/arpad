use crate::modes::reaper_channel_strip_router::{EqMsg, EqMsgFormatted};
use crate::modes::reaper_fx::rea_eq;
use crate::modes::reaper_fx_adapters::FxAdapterTyped;

pub struct ReaEqAdapter;

impl FxAdapterTyped for ReaEqAdapter {
    type Msg = EqMsg;
    type FormattedMsg = EqMsgFormatted;

    fn id(&self) -> &'static str {
        rea_eq::FX_NAME
    }
    fn fx_names(&self) -> &'static [&'static str] {
        &[rea_eq::FX_NAME]
    }

    fn to_track_typed(
        &self,
        track: uuid::Uuid,
        fx_index: i32,
        msg: EqMsg,
    ) -> Vec<crate::track::TrackMsg> {
        match msg {
            EqMsg::LowFreq(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::FreqLowShelf(val),
            )],
            EqMsg::LowGain(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::GainLowShelf(val),
            )],
            EqMsg::LowQ(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::BWLowShelf(val),
            )],
            EqMsg::LmFreq(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::FreqBand2(val),
            )],
            EqMsg::LmGain(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::GainBand2(val),
            )],
            EqMsg::LmQ(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::BWBand2(val),
            )],
            EqMsg::HmFreq(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::FreqBand3(val),
            )],
            EqMsg::HmGain(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::GainBand3(val),
            )],
            EqMsg::HmQ(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::BWBand3(val),
            )],
            EqMsg::HighFreq(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::FreqHighShelf4(val),
            )],
            EqMsg::HighGain(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::GainHighShelf4(val),
            )],
            EqMsg::HighQ(val) => vec![rea_eq::encode_trackmsg(
                track,
                fx_index,
                rea_eq::Param::BWHighShelf4(val),
            )],
            _ => vec![],
        }
    }

    fn from_track_typed(&self, msg: crate::track::FXParamValue) -> Vec<EqMsg> {
        match rea_eq::decode_trackmsg(msg) {
            Some(rea_eq::Param::FreqLowShelf(val)) => vec![EqMsg::LowFreq(val)],
            Some(rea_eq::Param::GainLowShelf(val)) => vec![EqMsg::LowGain(val)],
            Some(rea_eq::Param::BWLowShelf(val)) => vec![EqMsg::LowQ(val)],
            Some(rea_eq::Param::FreqBand2(val)) => vec![EqMsg::LmFreq(val)],
            Some(rea_eq::Param::GainBand2(val)) => vec![EqMsg::LmGain(val)],
            Some(rea_eq::Param::BWBand2(val)) => vec![EqMsg::LmQ(val)],
            Some(rea_eq::Param::FreqBand3(val)) => vec![EqMsg::HmFreq(val)],
            Some(rea_eq::Param::GainBand3(val)) => vec![EqMsg::HmGain(val)],
            Some(rea_eq::Param::BWBand3(val)) => vec![EqMsg::HmQ(val)],
            Some(rea_eq::Param::FreqHighShelf4(val)) => vec![EqMsg::HighFreq(val)],
            Some(rea_eq::Param::GainHighShelf4(val)) => vec![EqMsg::HighGain(val)],
            Some(rea_eq::Param::BWHighShelf4(val)) => vec![EqMsg::HighQ(val)],
            _ => vec![],
        }
    }

    fn from_track_formatted_typed(
        &self,
        msg: crate::track::FXParamValueFormatted,
    ) -> Vec<EqMsgFormatted> {
        println!("CALLING from_track_formatted_typed with msg: {:?}", msg);
        pub fn format_gain(input: String) -> String {
            println!("input string: {}", input);
            if input.is_empty() {
                return input;
            }

            let (negative, digits) = if let Some(rest) = input.strip_prefix('-') {
                (true, rest)
            } else {
                (false, input.as_str())
            };

            println!("Is negatie: {}, digits: {}", negative, digits);

            // Must be optional '-' + digits only
            if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                return input;
            }

            if digits.len() == 1 {
                if negative {
                    format!("-0.{}", digits)
                } else {
                    format!("0.{}", digits)
                }
            } else {
                let split = digits.len() - 1;
                if negative {
                    format!("-{}.{}", &digits[..split], &digits[split..])
                } else {
                    format!("{}.{}", &digits[..split], &digits[split..])
                }
            }
        }
        pub fn abbrv_k(input: String) -> String {
            // Accept optional leading '-' and then digits only.
            let (negative, digits) = if let Some(rest) = input.strip_prefix('-') {
                (true, rest)
            } else {
                (false, input.as_str())
            };

            if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                return input; // unchanged if not a whole-number string
            }

            let n: i64 = match input.parse() {
                Ok(v) => v,
                Err(_) => return input, // overflow or parse failure -> unchanged
            };

            let abs_n = n.abs();
            if abs_n < 1000 {
                return input; // leave < 1000 unchanged
            }

            // Show one decimal in "k", rounded to nearest 0.1k (i.e., nearest 100).
            // Example: 2152 -> 2.2k, 15910 -> 15.9k
            let k10 = ((abs_n as f64) / 100.0).round() as i64; // tenths of k
            let whole = k10 / 10;
            let frac = k10 % 10;

            let sign = if negative { "-" } else { "" };
            println!("Abbreviating {} to {}{}.{}k", input, sign, whole, frac);
            format!("{sign}{whole}.{frac}k")
        }
        match rea_eq::decode_formatted_trackmsg(msg) {
            Some(rea_eq::ParamFormatted::FreqLowShelf(val)) => {
                vec![EqMsgFormatted::LowFreq(val)]
            }
            Some(rea_eq::ParamFormatted::GainLowShelf(val)) => {
                vec![EqMsgFormatted::LowGain(format_gain(val))]
            }
            Some(rea_eq::ParamFormatted::BWLowShelf(val)) => vec![EqMsgFormatted::LowQ(val)],
            Some(rea_eq::ParamFormatted::FreqBand2(val)) => {
                vec![EqMsgFormatted::LmFreq(format!("{}Hz", abbrv_k(val)))]
            }
            Some(rea_eq::ParamFormatted::GainBand2(val)) => {
                vec![EqMsgFormatted::LmGain(format_gain(val))]
            }
            Some(rea_eq::ParamFormatted::BWBand2(val)) => {
                vec![EqMsgFormatted::LmQ(format!("{}Q", val))]
            }
            Some(rea_eq::ParamFormatted::FreqBand3(val)) => {
                vec![EqMsgFormatted::HmFreq(format!("{}Hz", abbrv_k(val)))]
            }
            Some(rea_eq::ParamFormatted::GainBand3(val)) => {
                vec![EqMsgFormatted::HmGain(format_gain(val))]
            }
            Some(rea_eq::ParamFormatted::BWBand3(val)) => {
                vec![EqMsgFormatted::HmQ(format!("{}Q", val))]
            }
            Some(rea_eq::ParamFormatted::FreqHighShelf4(val)) => {
                vec![EqMsgFormatted::HighFreq(format!("{}Hz", abbrv_k(val)))]
            }
            Some(rea_eq::ParamFormatted::GainHighShelf4(val)) => {
                vec![EqMsgFormatted::HighGain(format_gain(val))]
            }
            Some(rea_eq::ParamFormatted::BWHighShelf4(val)) => {
                vec![EqMsgFormatted::HighQ(format!("{}Q", val))]
            }
            _ => vec![],
        }
    }
}
