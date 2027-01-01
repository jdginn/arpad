use std::collections::HashMap;

use uuid::Uuid;

use crate::midi::v1m;
use crate::modes::mode_manager::{
    DownstreamIo, ModeAction, ModeHandler, TransitionRequest, UpstreamIo,
};
use crate::modes::reaper_faders_buttons_core::VolumeFadersCore;
use crate::track;

/// Implements a mode where that "basic" reaper functionality is mapped to the channel strips on
/// the control surface, namely:
/// - Volume on faders
/// - Select/Mute/Solo/Arm on buttons
/// - Pan on rotary encoders
///
/// Button LED toggling is handled here (downstream does not need to worry about managing button
/// LEDS.)
///
pub struct ReaperVolumePanMode {
    core: VolumeFadersCore,
    pan_states: HashMap<Uuid, f32>,
    selected_track_guid: Option<Uuid>,
}

impl ReaperVolumePanMode {
    pub fn new(
        num_channels: usize,
        channel_offset: usize,
        selected_track_guid: Option<Uuid>,
    ) -> Self {
        ReaperVolumePanMode {
            core: VolumeFadersCore::new(num_channels, channel_offset),
            pan_states: HashMap::new(),
            selected_track_guid,
        }
    }

    pub fn init(mut self, io: &mut dyn UpstreamIo) -> Self {
        self.core = self.core.init(io);
        self
    }

    pub fn find_hw_channel(&self, track_guid: Uuid) -> Option<usize> {
        self.core.find_hw_channel(track_guid)
    }
}

impl ModeHandler for ReaperVolumePanMode {
    fn handle_msg_from_upstream(
        &mut self,
        msg: track::TrackMsg,
        io: &mut dyn UpstreamIo,
    ) -> ModeAction {
        match track::DataMsg::try_from(msg) {
            Ok(msg) => {
                match msg {
                    track::DataMsg::Selected(msg) => {
                        if msg.selected {
                            self.selected_track_guid = Some(msg.track_guid);
                        } else if self.selected_track_guid == Some(msg.track_guid) {
                            self.selected_track_guid = None;
                        }
                        ModeAction::None
                    }
                    track::DataMsg::Name(msg) => {
                        if let Some(hw_channel) = self.core.find_hw_channel(msg.track_guid) {
                            io.send_to_v1m(
                                v1m::TopScribbleStripLine1TextMsg {
                                    idx: hw_channel as i32,
                                    text: msg.name.clone(),
                                }
                                .into(),
                            );
                            io.send_to_v1m(
                                v1m::BottomScribbleStripLine2TextMsg {
                                    idx: hw_channel as i32,
                                    text: msg.name,
                                }
                                .into(),
                            );
                        }
                        ModeAction::None
                    }
                    track::DataMsg::RgbColor(msg) => {
                        if let Some(hw_channel) = self.core.find_hw_channel(msg.track_guid) {
                            io.send_to_v1m(
                                v1m::TopScribbleStripColorMsg {
                                    idx: hw_channel as i32,
                                    color: v1m::Color {
                                        r: msg.r,
                                        g: msg.g,
                                        b: msg.b,
                                    },
                                }
                                .into(),
                            );
                        }
                        ModeAction::None
                    }
                    track::DataMsg::Pan(msg) => {
                        let pan_val = msg.pan;
                        self.pan_states.insert(msg.track_guid, pan_val);
                        if let Some(hw_channel) = self.core.find_hw_channel(msg.track_guid) {
                            io.send_to_v1m(
                                v1m::EncoderRingMsg::new(
                                    hw_channel as i32,
                                    v1m::EncoderRingMode::Point,
                                    pan_val,
                                )
                                .into(),
                            );
                        }
                        ModeAction::None
                    }
                    _ => {
                        // Handle common functionality across modes that put volume on the faders
                        // and mute/solo/arm on the buttons
                        self.core.handle_msg_from_upstream(msg, io, |data| {
                            // This closure defines what happens when a track's index changes.
                            // Each mode that builds from VolumeFadersCore may need to define its own behavior here.
                            let pan_val = self.pan_states.entry(data.track_guid).or_insert(0.0); // Default center pan
                            Some(vec![
                                v1m::EncoderRingMsg::new(
                                    data.hw_channel as i32,
                                    v1m::EncoderRingMode::Point,
                                    *pan_val,
                                )
                                .into(),
                            ])
                        });
                        // In addition to the common functionality, handle a few edge casess:
                        // Ignore unhandled payloads (e.g., Selected, SendIndex, etc.)
                        ModeAction::None
                    }
                }
            }
            Err(_) => {
                panic!("Code bug: VolumePanMode should only receive TrackDataMsg messages.");
            }
        }
    }
    fn handle_msg_from_downstream(
        &mut self,
        msg: v1m::UpstreamMsg,
        io: &mut dyn DownstreamIo,
    ) -> ModeAction {
        match msg {
            // GlobalPress maps to this mode!
            v1m::UpstreamMsg::GlobalPress => ModeAction::None,
            // MIDITracksPress maps to ReaperSends mode
            v1m::UpstreamMsg::MIDITracksPress => {
                if let Some(guid) = self.selected_track_guid {
                    ModeAction::Transition(TransitionRequest::ToReaperSends {
                        offset: 0,
                        selected_track_guid: guid,
                    })
                } else {
                    ModeAction::None
                }
            }
            v1m::UpstreamMsg::InputsPress => {
                if let Some(guid) = self.selected_track_guid {
                    ModeAction::Transition(TransitionRequest::ToReaperChannelStrip {
                        offset: 0,
                        selected_track_guid: guid,
                    })
                } else {
                    ModeAction::None
                }
            }
            v1m::UpstreamMsg::AudioTracksPress => {
                if let Some(selected_track_guid) = self.selected_track_guid {
                    ModeAction::Transition(TransitionRequest::ToReaperPlugin {
                        selected_track_guid,
                    })
                } else {
                    ModeAction::None
                }
            }
            v1m::UpstreamMsg::SelectPress(select_msg) => {
                if let Some(guid) = self.core.get_guid_for_hw_channel(select_msg.idx as usize) {
                    io.send_to_reaper(
                        track::Selected {
                            track_guid: guid,
                            selected: true,
                        }
                        .into(),
                    );
                    io.send_to_v1m(
                        v1m::SelectLEDMsg {
                            idx: select_msg.idx,
                            state: v1m::LEDState::On,
                        }
                        .into(),
                    );
                } else {
                    return ModeAction::None;
                }
                // TODO: what do we do with this?
                let new_selected_track_guid =
                    self.core.get_guid_for_hw_channel(select_msg.idx as usize);
                if self.selected_track_guid != new_selected_track_guid {
                    if let Some(guid) = self.selected_track_guid {
                        io.send_to_reaper(
                            track::Selected {
                                track_guid: guid,
                                selected: false,
                            }
                            .into(),
                        );
                        if let Some(last_selected_hw_channel) = self.core.find_hw_channel(guid) {
                            io.send_to_v1m(
                                v1m::SelectLEDMsg {
                                    idx: last_selected_hw_channel as i32,
                                    state: v1m::LEDState::Off,
                                }
                                .into(),
                            );
                        };
                    }
                    self.selected_track_guid = new_selected_track_guid;
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnInc(encoder_msg) => {
                if let Some(guid) = self.core.get_guid_for_hw_channel(encoder_msg.idx as usize) {
                    // Get current pan value and increment it
                    let current_pan = self.pan_states.entry(guid).or_insert(0.0); // Default center pan
                    let new_pan = match encoder_msg.accel {
                        1 => (*current_pan + 0.05).min(1.0), // Increment by 0.05, clamp to max 1.0
                        2 => (*current_pan + 0.1).min(1.0),  // Increment by 0.07, clamp to max 1.0
                        3 => (*current_pan + 0.2).min(1.0),  // Increment by 0.1, clamp to max 1.0
                        4 => (*current_pan + 0.4).min(1.0),  // Increment by 0.2, clamp to max 1.0
                        _ => (*current_pan + 0.4).min(1.0),  // Increment by 0.2, clamp to max 1.0
                    };
                    self.pan_states.insert(guid, new_pan);

                    // Send pan update upstream to Reaper
                    io.send_to_reaper(
                        track::Pan {
                            track_guid: guid,
                            pan: new_pan,
                        }
                        .into(),
                    );

                    // Send encoder LED update downstream to hardware
                    io.send_to_v1m(
                        v1m::EncoderRingMsg::new(
                            encoder_msg.idx,
                            v1m::EncoderRingMode::FromCenter,
                            new_pan,
                        )
                        .into(),
                    );
                }
                ModeAction::None
            }
            v1m::UpstreamMsg::EncoderTurnDec(encoder_msg) => {
                if let Some(guid) = self.core.get_guid_for_hw_channel(encoder_msg.idx as usize) {
                    // Get current pan value and decrement it
                    let current_pan = self.pan_states.entry(guid).or_insert(0.0); // Default center pan
                    let new_pan = match encoder_msg.accel {
                        1 => (*current_pan - 0.05).max(-1.0), // Decrement by 0.05, clamp to min -1.0
                        2 => (*current_pan - 0.1).max(-1.0), // Decrement by 0.05, clamp to min -1.0
                        3 => (*current_pan - 0.2).max(-1.0), // Decrement by 0.05, clamp to min -1.0
                        4 => (*current_pan - 0.4).max(-1.0), // Decrement by 0.05, clamp to min -1.0
                        _ => (*current_pan - 0.4).max(-1.0), // Decrement by 0.05, clamp to min -1.0
                    };
                    self.pan_states.insert(guid, new_pan);

                    // Send pan update upstream to Reaper
                    io.send_to_reaper(
                        track::Pan {
                            track_guid: guid,
                            pan: new_pan,
                        }
                        .into(),
                    );

                    // Send encoder LED update downstream to hardware
                    io.send_to_v1m(
                        v1m::EncoderRingMsg::new(
                            encoder_msg.idx,
                            v1m::EncoderRingMode::FromCenter,
                            new_pan,
                        )
                        .into(),
                    );
                }
                ModeAction::None
            }
            _ => {
                self.core.handle_msg_from_downstream(msg, io);
                ModeAction::None
            }
        }
    }
}
