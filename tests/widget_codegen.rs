pub use arpad_rust::{midi, track, widget};

pub mod modes {
    pub use arpad_rust::modes::{bound_param, plugin_widget_bank};
}

pub mod fx {
    pub use arpad_rust::fx::channel_strip_adapters;
    pub mod params {
        pub mod mju_cjr {
            include!("fixtures/widget_codegen/fx.rs");
        }
    }
}

mod generated {
    include!("fixtures/widget_codegen/widgets.rs");
}

use arpad_rust::midi::v1m::{self, DownstreamMsg};
use arpad_rust::modes::timer_scheduler::SchedulerCmd;
use modes::plugin_widget_bank::ParamEdit;
use widget::EncoderTurn;
use uuid::Uuid;

fn feedback(index: i32, value: f32, text: &str) -> track::FXParamValue {
    track::FXParamValue {
        track_guid: Uuid::nil(),
        fx_index: 0,
        param_index: index,
        value,
        formatted_value: Some(text.into()),
    }
}

#[test]
fn generated_bank_handles_feedback_and_gestures() {
    assert_eq!(generated::PAGE_COUNT, 1);
    assert!(generated::create_page(1).is_none());
    let mut bank = generated::create_page(0).unwrap();
    assert_eq!(bank.len(), 6);
    assert_eq!(bank.at_index(0).unwrap().line1_text(), "My gain");
    assert!(bank.at_index(1).is_none());
    assert!(bank.at_index(4).is_none());

    let outcomes =
        bank.handle_message_from_upstream(&feedback(0, 0.6, "60%"), &|i| (i == 0).then_some(2));
    assert!(matches!(
        outcomes[0].downstream_msgs.as_slice(),
        [DownstreamMsg::EncoderRingLED(msg)]
            if msg.idx == 2 && msg.val == v1m::map_to_encoder_ring_from_center(0.2)
    ));
    assert_eq!(bank.at_index(0).unwrap().line1_text(), "60%");
    let outcome = bank
        .at_index(0)
        .unwrap()
        .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
        .unwrap();
    assert_eq!(outcome.upstream_msgs[0].param_index, 0);
    assert!((outcome.upstream_msgs[0].value - 0.605).abs() < 0.00001);
    bank.handle_message_from_upstream(&feedback(0, 0.0, "0%"), &|_| None);
    let outcome = bank
        .at_index(0)
        .unwrap()
        .handle_encoder_turn(EncoderTurn::Dec { accel: 1 })
        .unwrap();
    assert_eq!(
        outcome.upstream_msgs,
        [ParamEdit {
            param_index: 0,
            value: 0.0
        }]
    );

    let outcomes =
        bank.handle_message_from_upstream(&feedback(1, 1.0, "auto"), &|i| (i == 2).then_some(1));
    assert!(matches!(
        outcomes[1].downstream_msgs.as_slice(),
        [DownstreamMsg::EncoderRingLED(msg)]
            if msg.idx == 1 && msg.val == v1m::map_to_encoder_ring_from_left(1.0)
    ));
    let outcome = bank
        .at_index(2)
        .unwrap()
        .handle_encoder_turn(EncoderTurn::Inc { accel: 1 })
        .unwrap();
    assert_eq!(
        outcome.upstream_msgs,
        [ParamEdit {
            param_index: 1,
            value: 0.0
        }]
    );

    let outcomes =
        bank.handle_message_from_upstream(&feedback(5, 0.0, "off"), &|i| (i == 5).then_some(3));
    assert!(matches!(
        outcomes[3].downstream_msgs.as_slice(),
        [DownstreamMsg::EncoderRingLED(msg)] if msg.idx == 3 && msg.val == 0
    ));
    let scheduled = outcomes[3]
        .scheduled_msgs
        .iter()
        .find_map(|cmd| match cmd {
            SchedulerCmd::Schedule { msg, .. } => Some(*msg),
            _ => None,
        })
        .expect("click feedback schedules text restoration");
    assert_eq!(bank.handle_scheduled_msg(scheduled).len(), 1);
    let outcome = bank
        .at_index(5)
        .unwrap()
        .handle_encoder_click(Some(3))
        .unwrap();
    assert_eq!(
        outcome.upstream_msgs,
        [ParamEdit {
            param_index: 5,
            value: 1.0
        }]
    );
}
