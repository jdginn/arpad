use std::collections::HashMap;
use uuid::Uuid;

use crate::modes::reaper_fx::{FxId, tdrvos_slick_eqge_vst};
use crate::modes::reaper_fx_adapters::{
    FxAdapterDyn, rea_eq::ReaEqAdapter, tdr_molotok::TdrMolotokAdapter,
    tdrvos_slick_eq::TdrvosSlickEqAdapter,
};
use crate::modes::widget::EncoderTurn;
use crate::track;

use derive_enum_from::EnumFrom;

/// Autogenerates stubs for rotating through the enum in a circular fashion appropriate for using an encoder
macro_rules! rotary_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $Name:ident {
            $($Variant:ident => $label:expr),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $Name { $($Variant),+ }

        impl $Name {
            const ALL: &'static [Self] = &[$(Self::$Variant),+];

            pub fn next(self) -> Self {
                let i = Self::ALL.iter().position(|v| *v == self).unwrap();
                Self::ALL[(i + 1) % Self::ALL.len()]
            }

            pub fn prev(self) -> Self {
                let i = Self::ALL.iter().position(|v| *v == self).unwrap();
                Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
            }

            pub fn step(self, dir: EncoderTurn) -> Self {
                match dir {
                    EncoderTurn::Inc {..} => self.next(),
                    EncoderTurn::Dec {..} => self.prev(),
                }
            }

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$Variant => $label),+
                }
            }
        }
    }
}

pub(crate) use rotary_enum;

// | #  | Normal      | Pressed                          | Shift            | Shift+Pressed  | Click          | Shift+Click     |
// |----|-------------|----------------------------------|------------------|----------------|--------------- |-----------------|
// | 1  | HP filter   | slope                            | EQ type          |                |                |                 |
// | 2  | Low freq    | Low Q (bell) / slope (shelf)     | bell/shelf       |                |                |                 |
// | 3  | Low gain    |                                  |                  |                | zero Low gain  |                 |
// | 4  | LM freq     | LM Q                             |                  |                |                |                 |
// | 5  | LM gain     |                                  |                  |                | zero LM gain   |                 |
// | 6  | HM freq     | HM Q                             |                  |                |                |                 |
// | 7  | HM gain     |                                  |                  |                | zero HM gain   |                 |
// | 8  | High freq   | High Q (bell) / slope (slope)    | bell/shelf       |                |                |                 |
// | 9  | High gain   |                                  | sides gain       |                | zero High gain | zero sides gain |
// | 10 | EQ pos      |                                  | Comp order       |                | bypass EQ      |                 |
// | 11 | Comp thresh | Comp SC filter                   | Comp2  thresh    | Comp2 SC filt  |                |                 |
// | 12 | Comp ratio  | Comp attack                      | Comp2  ratio     | Comp2 attack   |                |                 |
// | 13 | Comp makeup | Comp release                     | Comp2  makeup    | Comp2 release  |                |                 |
// | 14 | Comp type   |                                  | Comp2  type      |                | bypass Comp    | bypass Comp2    |
// | 15 | Saturation  |                                  | Saturation type  |                | bypass Sat     |                 |
// | 16 | Gain        | Interface gain (only if armed)   | Trim             |                |                |                 |

// Bundle of user-facing enums that provide scribble strip labels
#[derive(Debug, Clone, Copy)]
enum FxUi {
    Eq(EqType),
    Comp(CompType),
    Saturation(SaturationType),
    Gain,
    Trim,
    InterfaceGain,
}

// The following are UI representation of the channel strip concepts, which are mapped to actual FX parameters by the router.
// By design, these do not need to have a 1:1 mapping to the internal logic.
rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BandMode {
        Bell => "bell",
        Shelf => "shelf",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EqType {
        Digital => "Digital",
        SSL => "SSL",
        Neve => "Neve",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EqPosition {
        First => "E>C>C>S",
        Middle => "C>C>E>S",
        Last => "C>C>S>E",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompOrder {
        C1toC2 => "Cmp1->2",
        C2toC1 => "Cmp2->1",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompType {
        Digital => "Digital",
        Eleven76 => "1176",
        LA2A => "LA2A",
        Distressor => "Distrsr",
        LA3A => "LA3A",
        VariMu => "VariMu",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EqBypass {
        IN => "EqIN",
        OUT => "EqOUT",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompBypass {
        IN => "CompIN",
        OUT => "CompOUT",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Cmp2Bypass {
        Engaged => "Cmp2IN",
        Bypassed => "Cmp2OUT",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SaturationBypass {
        IN => "SatIN",
        OUT => "SatOUT",
    }
}

rotary_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SaturationType {
        Console => "Console",
        Tape => "Tape",
        Decapitator => "Decap",
        BitCrush => "BitCrsh",
    }
}

/// Represents messages sent between the router and channel strip widgets (which define the UI)
#[derive(Debug, Clone, EnumFrom)]
pub enum ChannelStripMsg {
    // Routeable messages
    #[enum_from]
    Comp(CompMsg),
    #[enum_from]
    Saturation(SaturationMsg),
    #[enum_from]
    Gain(GainMsg),
    #[enum_from]
    Trim(TrimMsg),

    #[enum_from]
    SlickEq(tdrvos_slick_eqge_vst::Param),
    #[enum_from]
    SlickEqFormatted(tdrvos_slick_eqge_vst::ParamFormatted),

    #[enum_from]
    CompFormatted(CompMsgFormatted),
    #[enum_from]
    SaturationFormatted(SaturationMsgFormatted),
    #[enum_from]
    GainFormatted(GainMsgFormatted),
    #[enum_from]
    TrimFormatted(TrimMsgFormatted),

    // Non-routeable messags
    EnableEq,
    DisableEq,
    EnableComp1(CompType),
    DisableComp1,
    EnableComp2(CompType),
    DisableComp2,
    EnableSaturation(SaturationType),
    DisableSaturation,
    EnableGain,
    DisableGain,
    EnableTrim,
    DisableTrim,
    EnableInterfaceGain,
    DisableInterfaceGain,
    // InstantiateEq(EqFx)
    // InstantiateComp1(CompFx)
    // InstantiateComp2(CompFx)
    // InstantiateSaturation(SaturationFx)
    // InstantiateGain(GainFx)
    // InstantiateTrim(TrimRx)
    // InstantiateInterface(Interface)
    EqPos(EqPosition),
    CompOrder(CompOrder),
    EqBypass(EqBypass),
    CompType(CompType),
    Comp2Type(CompType),
    CompBypass(CompBypass),
    Comp2Bypass(Cmp2Bypass),
    SaturationType(SaturationType),
    SaturationBypass(SaturationBypass),
    InterfaceGain(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoutableMsg {
    SlickEq(tdrvos_slick_eqge_vst::Param),
    Comp(CompMsg),
    Saturation(SaturationMsg),
    Gain(GainMsg),
    Trim(TrimMsg),
}

#[derive(Debug)]
pub enum RouteConvertError {
    NotRoutable(ChannelStripMsg),
}

impl TryFrom<ChannelStripMsg> for RoutableMsg {
    type Error = RouteConvertError;

    fn try_from(msg: ChannelStripMsg) -> Result<Self, Self::Error> {
        match msg {
            ChannelStripMsg::SlickEq(v) => Ok(RoutableMsg::SlickEq(v)),
            ChannelStripMsg::Comp(v) => Ok(RoutableMsg::Comp(v)),
            ChannelStripMsg::Saturation(v) => Ok(RoutableMsg::Saturation(v)),
            ChannelStripMsg::Gain(v) => Ok(RoutableMsg::Gain(v)),
            ChannelStripMsg::Trim(v) => Ok(RoutableMsg::Trim(v)),
            other => Err(RouteConvertError::NotRoutable(other)),
        }
    }
}
impl From<RoutableMsg> for ChannelStripMsg {
    fn from(value: RoutableMsg) -> Self {
        match value {
            RoutableMsg::SlickEq(m) => ChannelStripMsg::SlickEq(m),
            RoutableMsg::Comp(m) => ChannelStripMsg::Comp(m),
            RoutableMsg::Saturation(m) => ChannelStripMsg::Saturation(m),
            RoutableMsg::Gain(m) => ChannelStripMsg::Gain(m),
            RoutableMsg::Trim(m) => ChannelStripMsg::Trim(m),
        }
    }
}

#[derive(Debug, Clone)]
pub enum FormattedMsg {
    Eq(tdrvos_slick_eqge_vst::ParamFormatted),
    Comp(CompMsgFormatted),
}

impl TryFrom<ChannelStripMsg> for FormattedMsg {
    type Error = RouteConvertError;

    fn try_from(msg: ChannelStripMsg) -> Result<Self, Self::Error> {
        match msg {
            ChannelStripMsg::SlickEqFormatted(v) => Ok(FormattedMsg::Eq(
                tdrvos_slick_eqge_vst::ParamFormatted::from(v),
            )),
            ChannelStripMsg::CompFormatted(v) => Ok(FormattedMsg::Comp(CompMsgFormatted::from(v))),
            other => Err(RouteConvertError::NotRoutable(other)),
        }
    }
}
impl From<FormattedMsg> for ChannelStripMsg {
    fn from(value: FormattedMsg) -> Self {
        match value {
            FormattedMsg::Eq(m) => ChannelStripMsg::SlickEqFormatted(m),
            FormattedMsg::Comp(m) => ChannelStripMsg::CompFormatted(m),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EqMsg {
    HpfFreq(f32),
    HpfSlope(f32),
    EqType(EqType),
    LowFreq(f32),
    LowQ(f32),
    LowSlope(f32),
    LowBandMode(BandMode),
    LowGain(f32),
    LmFreq(f32),
    LmQ(f32),
    LmGain(f32),
    HmFreq(f32),
    HmQ(f32),
    HmGain(f32),
    HighFreq(f32),
    HighQ(f32),
    HighSlope(f32),
    HighBandMode(BandMode),
    HighGain(f32),
    HighSidesGain(f32),
}

#[derive(Debug, Clone)]
pub enum EqMsgFormatted {
    HpfFreq(String),
    HpfSlope(String),
    EqType(String),
    LowFreq(String),
    LowQ(String),
    LowSlope(String),
    LowBandMode(String),
    LowGain(String),
    LmFreq(String),
    LmQ(String),
    LmGain(String),
    HmFreq(String),
    HmQ(String),
    HmGain(String),
    HighFreq(String),
    HighQ(String),
    HighSlope(String),
    HighBandMode(String),
    HighGain(String),
    HighSidesGain(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompMsg {
    CompOrder(CompOrder),
    CompBypass(CompBypass),
    CompThresh(f32),
    CompScFilter(f32),
    CompRatio(f32),
    CompAttack(f32),
    CompMakeup(f32),
    CompRelease(f32),
    CompType(CompType),

    Comp2Bypass(Cmp2Bypass),
    Comp2Thresh(f32),
    Comp2ScFilter(f32),
    Comp2Ratio(f32),
    Comp2Attack(f32),
    Comp2Makeup(f32),
    Comp2Release(f32),
    Comp2Type(CompType),
}

#[derive(Debug, Clone)]
pub enum CompMsgFormatted {
    CompThresh(String),
    CompScFilter(String),
    CompRatio(String),
    CompAttack(String),
    CompMakeup(String),
    CompRelease(String),

    Comp2Thresh(String),
    Comp2ScFilter(String),
    Comp2Ratio(String),
    Comp2Attack(String),
    Comp2Makeup(String),
    Comp2Release(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SaturationMsg {
    Saturation(f32),
}

#[derive(Debug, Clone)]
pub enum SaturationMsgFormatted {
    Saturation(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GainMsg {
    Gain(f32),
}

#[derive(Debug, Clone)]
pub enum GainMsgFormatted {
    Gain(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrimMsg {
    Trim(f32),
}

#[derive(Debug, Clone)]
pub enum TrimMsgFormatted {
    Trim(String),
}

// Architecture:
//
// ChannelStripRouter translates between (1) ChannelStripMsgs from ChannelStripMode and the widgets that make it up and (2) TrackMsgs, which set things in Reaper.
//
// Translation is mediated through adapters, which wrap autogenerated code exposing the parameters of all the Reaper VST/AU plugins we support.
// In some cases, the adapter is a simple 1:1 translation, while in other cases there is more complex logic.
//
// FxCategory bounds the set of ChannelStripMsg a given FX adapter is expected to handle.
//
// Slots map to a specific widget in ChannelStripMode. Each Slot has a certain FxCategory it
// accepts. Some slots (e.g. Comp1 and Comp2) accept the same FxCategory.
//
// SlotRole is an enum giving an identity to the given slot
//
// The mapping of FxCategories to Slots is known at compile time.
//
// The actual FX plugin mapped to a given slot changes at runtime depending on the FX chain on the
// track in Reaper. The Router needs to keep track of which plugins are active and which of the
// active plugins are mapped to which slots.
//
// Handling multiple possible plugins in the Slots is still TBD. Most likely, we will track up to N plugins of a given FxCategory, and toggle between the active
// instance with EqType, Comp1Type, Comp2Type, etc. messages. Beyond the N we support, we'll probably start
// removing plugins from the chain with a LRU policy.

// Specifies which kind of adapter is fit to serve a given ChannelStripMsg
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FxCategory {
    Eq,
    Comp,
    Saturation,
    Gain,
    Trim,
    // InterfaceGain,
}

#[derive(Debug, Clone, Copy)]
pub enum TranslationErr {
    Dummy,
}

// ----
// These structs define actual routing logic
// ----

/// Enumerates the different slots in the channel strip. Each slot has a specific role and accepts certain FxCategories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlotRole {
    Eq,
    Comp1,
    Comp2,
    Saturation,
    Gain,
    Trim,
}

/// Specifies which slot a given FxCategory can be routed to. This is used to determine which slots are compatible with which FX adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SlotSpec {
    role: SlotRole,
    accepts: &'static [FxCategory],
}

#[derive(Clone, Copy)]
struct FxSpec {
    id: FxId,
    ui_type: FxUi,
    categories: &'static [FxCategory],
    adapter: &'static dyn FxAdapterDyn,
}

/// Known at compile-time, doesn't change at runtime.
struct RoutingRegistry {
    pub by_fx_id: HashMap<FxId, &'static FxSpec>,
    pub fx_to_slots: HashMap<FxId, Vec<SlotRole>>, // derived
    pub name_to_fx_id: HashMap<String, FxId>,      // derived
}

impl RoutingRegistry {
    pub fn new() -> Self {
        let slots: &'static [SlotSpec] = &[
            SlotSpec {
                role: SlotRole::Eq,
                accepts: &[FxCategory::Eq],
            },
            SlotSpec {
                role: SlotRole::Comp1,
                accepts: &[FxCategory::Comp],
            },
            SlotSpec {
                role: SlotRole::Comp2,
                accepts: &[FxCategory::Comp],
            },
            SlotSpec {
                role: SlotRole::Saturation,
                accepts: &[FxCategory::Saturation],
            },
            SlotSpec {
                role: SlotRole::Gain,
                accepts: &[FxCategory::Gain],
            },
        ];

        let fx_specs: &'static [FxSpec] = &[
            FxSpec {
                id: FxId::ReaEQ,
                ui_type: FxUi::Eq(EqType::Digital),
                categories: &[FxCategory::Eq],
                adapter: &ReaEqAdapter {},
            },
            FxSpec {
                id: FxId::TDRVOSSlickEQ_AU,
                ui_type: FxUi::Eq(EqType::SSL),
                categories: &[FxCategory::Eq],
                adapter: &TdrvosSlickEqAdapter {},
            },
            FxSpec {
                id: FxId::TDRVOSSlickEQ_AU,
                ui_type: FxUi::Eq(EqType::Neve),
                categories: &[FxCategory::Eq],
                adapter: &TdrvosSlickEqAdapter {},
            },
            FxSpec {
                id: FxId::TDRMolotok_AU,
                ui_type: FxUi::Comp(CompType::Eleven76),
                categories: &[FxCategory::Comp],
                adapter: &TdrMolotokAdapter {},
            },
        ];

        let by_fx_id = fx_specs
            .iter()
            .map(|spec| (spec.id, spec))
            .collect::<HashMap<_, _>>();

        let mut fx_to_slots = HashMap::new();
        for spec in fx_specs.iter() {
            for slot in slots.iter() {
                if spec.categories.iter().any(|cat| slot.accepts.contains(cat)) {
                    fx_to_slots
                        .entry(spec.id)
                        .or_insert_with(Vec::new)
                        .push(slot.role);
                }
            }
        }

        let mut name_to_fx_id = HashMap::new();
        for spec in fx_specs.iter() {
            for name in spec.adapter.fx_names() {
                name_to_fx_id.insert(name.to_string(), spec.id);
            }
        }

        RoutingRegistry {
            by_fx_id,
            fx_to_slots,
            name_to_fx_id,
        }
    }

    fn get_spec_by_name(&self, name: &str) -> Option<&FxSpec> {
        self.name_to_fx_id
            .get(name)
            .and_then(|fx_id| self.by_fx_id.get(fx_id).copied())
    }
}

// TODO: might need to keep one cache by guid and another by position to resolve in the case we
// haven't gotten the GUID yet - only do this if we realize it's actually necessary for robustness
//
// NOTE: as of 8/22, we no longer believe this is necessary but we could be wrong

#[derive(Copy, Clone)]
struct FxInstanceRef {
    fx_id: FxId,
    guid: Uuid,
}

struct SlotBinding {
    role: SlotRole,
    active_instance: Option<FxInstanceRef>,
    owned_instances: Vec<FxInstanceRef>,
}

impl Default for SlotBinding {
    fn default() -> Self {
        SlotBinding {
            role: SlotRole::Eq,
            active_instance: None,
            owned_instances: Vec::new(),
        }
    }
}

/// The set of slots we implement, mapping to the widgets in ChannelStripMode
struct Slots {
    eq: SlotBinding,
    comp1: SlotBinding,
    comp2: SlotBinding,
    saturation: SlotBinding,
    gain: SlotBinding,
    trim: SlotBinding,
}

impl Slots {
    fn new() -> Self {
        Slots {
            eq: SlotBinding {
                role: SlotRole::Eq,
                ..Default::default()
            },
            comp1: SlotBinding {
                role: SlotRole::Comp1,
                ..Default::default()
            },
            comp2: SlotBinding {
                role: SlotRole::Comp2,
                ..Default::default()
            },
            saturation: SlotBinding {
                role: SlotRole::Saturation,
                ..Default::default()
            },
            gain: SlotBinding {
                role: SlotRole::Gain,
                ..Default::default()
            },
            trim: SlotBinding {
                role: SlotRole::Trim,
                ..Default::default()
            },
        }
    }

    fn get(&self, role: SlotRole) -> &SlotBinding {
        match role {
            SlotRole::Eq => &self.eq,
            SlotRole::Comp1 => &self.comp1,
            SlotRole::Comp2 => &self.comp2,
            SlotRole::Saturation => &self.saturation,
            SlotRole::Gain => &self.gain,
            SlotRole::Trim => &self.trim,
        }
    }

    fn get_mut(&mut self, role: SlotRole) -> &mut SlotBinding {
        match role {
            SlotRole::Eq => &mut self.eq,
            SlotRole::Comp1 => &mut self.comp1,
            SlotRole::Comp2 => &mut self.comp2,
            SlotRole::Saturation => &mut self.saturation,
            SlotRole::Gain => &mut self.gain,
            SlotRole::Trim => &mut self.trim,
        }
    }

    fn iter(&self) -> impl Iterator<Item = &SlotBinding> {
        [
            &self.eq,
            &self.comp1,
            &self.comp2,
            &self.saturation,
            &self.gain,
            &self.trim,
        ]
        .into_iter()
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut SlotBinding> {
        [
            &mut self.eq,
            &mut self.comp1,
            &mut self.comp2,
            &mut self.saturation,
            &mut self.gain,
            &mut self.trim,
        ]
        .into_iter()
    }

    fn toggle_fx_id(&mut self, role: SlotRole, fx_id: FxId) -> Option<FxInstanceRef> {
        let slot = self.get_mut(role);
        for instance in &slot.owned_instances {
            if instance.fx_id == fx_id {
                slot.active_instance = Some(*instance);
                return Some(*instance);
            }
        }
        None
    }
}

/// Container for the data we track about ALL FX on the track.
struct PluginInfo {
    name: String,
    fx_idx: usize,
    enabled: bool,
}

struct PluginCatalog {
    by_guid: HashMap<Uuid, PluginInfo>,
    guid_by_index: HashMap<i32, Uuid>,
}

impl PluginCatalog {
    fn new() -> Self {
        PluginCatalog {
            by_guid: HashMap::new(),
            guid_by_index: HashMap::new(),
        }
    }

    fn update_plugin_state(&mut self, plugin_guid: Uuid, plugin_name: &str, fx_index: i32) {
        let new_idx = fx_index as usize;

        // If this plugin already existed at a different index, clear old reverse mapping first.
        let old_idx = self.by_guid.get(&plugin_guid).map(|i| i.fx_idx);

        if let Some(old_idx) = old_idx {
            if old_idx != new_idx {
                self.guid_by_index.remove(&(old_idx as i32));
            }
        } else {
            // New plugin discovered. If target slot already occupied, shift all >= new_idx up by 1.
            if self.guid_by_index.contains_key(&fx_index) {
                let mut to_shift: Vec<(i32, Uuid)> = self
                    .guid_by_index
                    .iter()
                    .filter_map(|(idx, guid)| (*idx >= fx_index).then_some((*idx, *guid)))
                    .collect();

                to_shift.sort_by_key(|(idx, _)| -*idx); // descending to avoid clobber

                for (idx, guid) in to_shift {
                    self.guid_by_index.remove(&idx);
                    self.guid_by_index.insert(idx + 1, guid);

                    if let Some(info) = self.by_guid.get_mut(&guid) {
                        info.fx_idx = (idx + 1) as usize;
                    }
                }
            }
        }

        self.by_guid
            .entry(plugin_guid)
            .and_modify(|info| {
                info.name = plugin_name.to_string();
                info.fx_idx = new_idx;
                // keep existing enabled state unless you intend otherwise
            })
            .or_insert(PluginInfo {
                name: plugin_name.to_string(),
                fx_idx: new_idx,
                enabled: true,
            });

        self.guid_by_index.insert(fx_index, plugin_guid);
    }

    fn delete_by_guid(&mut self, plugin_guid: Uuid) {
        if let Some(info) = self.by_guid.remove(&plugin_guid) {
            let removed_idx = info.fx_idx as i32;
            self.guid_by_index.remove(&removed_idx);

            // Shift all indices above removed down by 1.
            let mut to_shift: Vec<(i32, Uuid)> = self
                .guid_by_index
                .iter()
                .filter_map(|(idx, guid)| (*idx > removed_idx).then_some((*idx, *guid)))
                .collect();

            to_shift.sort_by_key(|(idx, _)| *idx); // ascending for downward shift

            for (idx, guid) in to_shift {
                self.guid_by_index.remove(&idx);
                self.guid_by_index.insert(idx - 1, guid);

                if let Some(p) = self.by_guid.get_mut(&guid) {
                    p.fx_idx = (idx - 1) as usize;
                }
            }
        }
    }

    fn get_fx_guid_from_index(&self, fx_index: i32) -> Option<Uuid> {
        self.guid_by_index.get(&fx_index).copied()
    }

    fn get_index_from_fx_guid(&self, plugin_guid: Uuid) -> Option<i32> {
        self.by_guid
            .get(&plugin_guid)
            .map(|info| info.fx_idx as i32)
    }
}

/// Maps named, high-level channel strip concepts to their respective parameters
///
/// NOTE: we have one of these *PER TRACK*
pub struct ChannelStripRouter {
    // This applies to a single track
    track_guid: Uuid,

    routing_registry: RoutingRegistry,

    // Keeps track of which FX plugin is mapped to each slot
    slots: Slots,
    // All plugins on the track, regardless of whether they are currently mapped to a slot or not.
    plugins: PluginCatalog,
}

impl ChannelStripRouter {
    pub fn new(track_guid: Uuid) -> Self {
        ChannelStripRouter {
            track_guid,
            routing_registry: RoutingRegistry::new(),
            slots: Slots::new(),
            plugins: PluginCatalog::new(),
        }
    }

    pub fn translate_message_from_upstream(
        &mut self,
        msg: track::DataMsg,
    ) -> Result<Vec<ChannelStripMsg>, TranslationErr> {
        match msg {
            // This is our key message that alerts us of a new plugin
            track::DataMsg::FXName(msg) => {
                if msg.track_guid != self.track_guid {
                    return Ok(vec![]); // not for us
                }
                let mut msgs = Vec::new();
                self.plugins
                    .update_plugin_state(msg.fx_guid, &msg.name, msg.fx_index);

                if let Some(fx_id) = self.routing_registry.name_to_fx_id.get(&msg.name)
                    && let Some(applicable_roles) = self.routing_registry.fx_to_slots.get(fx_id)
                {
                    for role in applicable_roles {
                        let instance = FxInstanceRef {
                            fx_id: *fx_id,
                            guid: msg.fx_guid,
                        };

                        let slot = self.slots.get_mut(*role);
                        // TODO: this just blindly assumes that the next valid FX we get is the
                        // one we activate. There is also no policy for purging any old owned FX.
                        // These assumptions are probably faulty and need to be revisited.
                        slot.owned_instances.push(instance);
                        slot.active_instance = Some(instance);
                        match role {
                            SlotRole::Eq => {
                                msgs.push(ChannelStripMsg::EnableEq);
                            }
                            SlotRole::Comp1 => {
                                msgs.push(ChannelStripMsg::EnableComp1(CompType::Digital));
                            }
                            SlotRole::Comp2 => {
                                msgs.push(ChannelStripMsg::EnableComp2(CompType::Digital));
                            }
                            SlotRole::Saturation => {
                                msgs.push(ChannelStripMsg::EnableSaturation(
                                    SaturationType::Console,
                                ));
                            }
                            SlotRole::Gain => msgs.push(ChannelStripMsg::EnableGain),
                            SlotRole::Trim => msgs.push(ChannelStripMsg::EnableTrim),
                        }
                    }
                }
                Ok(msgs)
            }
            track::DataMsg::FXParamValue(msg) => {
                if msg.track_guid != self.track_guid {
                    return Ok(vec![]); // not for us
                }
                let mut msgs: Vec<ChannelStripMsg> = Vec::new();
                if let Some(fx_guid) = self.plugins.get_fx_guid_from_index(msg.fx_index) {
                    for slot in self.slots.iter() {
                        if let Some(active_instance) = &slot.active_instance
                            && active_instance.guid == fx_guid
                            && let Some(spec) =
                                self.routing_registry.by_fx_id.get(&active_instance.fx_id)
                        {
                            msgs.extend(
                                spec.adapter
                                    .from_track_dyn(msg)
                                    .into_iter()
                                    .map(ChannelStripMsg::from),
                            );
                        }
                    }
                }
                Ok(msgs)
            }
            track::DataMsg::FXParamValueFormatted(msg) => {
                if msg.track_guid != self.track_guid {
                    return Ok(vec![]); // not for us
                }
                let mut msgs: Vec<ChannelStripMsg> = Vec::new();
                if let Some(fx_guid) = self.plugins.get_fx_guid_from_index(msg.fx_index) {
                    for slot in self.slots.iter() {
                        if let Some(active_instance) = &slot.active_instance
                            && active_instance.guid == fx_guid
                            && let Some(spec) =
                                self.routing_registry.by_fx_id.get(&active_instance.fx_id)
                        {
                            msgs.extend(
                                spec.adapter
                                    .from_track_formatted_dyn(msg.clone())
                                    .into_iter()
                                    .map(ChannelStripMsg::from),
                            );
                        }
                    }
                }
                Ok(msgs)
            }
            track::DataMsg::FXEnabled(msg) => {
                if msg.track_guid != self.track_guid {
                    return Ok(vec![]); // not for us
                }
                let mut msgs = Vec::new();
                if msg.enabled {
                    for slot in self.slots.iter_mut() {
                        for instance in &slot.owned_instances {
                            if instance.guid == msg.fx_guid {
                                slot.active_instance = Some(*instance);
                                if let Some(spec) =
                                    self.routing_registry.by_fx_id.get(&instance.fx_id)
                                {
                                    match spec.ui_type {
                                        FxUi::Eq(eq_type) => {
                                            msgs.push(ChannelStripMsg::EnableEq);
                                        }
                                        FxUi::Comp(comp_type) => {
                                            if slot.role == SlotRole::Comp1 {
                                                msgs.push(ChannelStripMsg::EnableComp1(comp_type));
                                            } else if slot.role == SlotRole::Comp2 {
                                                msgs.push(ChannelStripMsg::EnableComp2(comp_type));
                                            }
                                        }
                                        FxUi::Saturation(sat_type) => {
                                            msgs.push(ChannelStripMsg::EnableSaturation(sat_type));
                                        }
                                        FxUi::Gain => {
                                            msgs.push(ChannelStripMsg::EnableGain);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                } else {
                    for slot in self.slots.iter_mut() {
                        if let Some(active_instance) = slot.active_instance
                            && active_instance.guid == msg.fx_guid
                        {
                            slot.active_instance = None;
                            match slot.role {
                                SlotRole::Eq => msgs.push(ChannelStripMsg::DisableEq),
                                SlotRole::Comp1 => {
                                    msgs.push(ChannelStripMsg::DisableComp1);
                                }
                                SlotRole::Comp2 => {
                                    msgs.push(ChannelStripMsg::DisableComp2);
                                }
                                SlotRole::Saturation => {
                                    msgs.push(ChannelStripMsg::DisableSaturation);
                                }
                                SlotRole::Gain => {
                                    msgs.push(ChannelStripMsg::DisableGain);
                                }
                                SlotRole::Trim => {
                                    msgs.push(ChannelStripMsg::DisableTrim);
                                }
                            }
                        }
                    }
                }
                Ok(msgs)
            }
            track::DataMsg::FXDeleted(msg) => {
                self.plugins.delete_by_guid(msg.fx_guid);
                self.slots.iter_mut().for_each(|slot| {
                    slot.owned_instances.retain(|inst| inst.guid != msg.fx_guid);
                    if let Some(active_instance) = slot.active_instance
                        && active_instance.guid == msg.fx_guid
                    {
                        slot.active_instance = None;
                    }
                });
                Ok(vec![])
            }
            _ => Ok(vec![]),
        }
    }

    fn translate_slot(&self, msg: RoutableMsg, slot_role: SlotRole) -> Vec<track::TrackMsg> {
        if let Some(active_instance) = &self.slots.get(slot_role).active_instance
            && let Some(index) = self.plugins.get_index_from_fx_guid(active_instance.guid)
            && let Some(spec) = self.routing_registry.by_fx_id.get(&active_instance.fx_id)
        {
            return spec.adapter.to_track_dyn(self.track_guid, index, msg);
        }
        vec![]
    }

    pub fn translate_message_from_downstream(
        &mut self,
        msg: ChannelStripMsg,
    ) -> Result<Vec<track::TrackMsg>, TranslationErr> {
        let mut msgs = Vec::new();
        match msg {
            ChannelStripMsg::EnableEq => {
                let fx_id = FxId::TDRVOSSlickEQGE_VST;
                // If we already have an owned instance of the requested eq_type, switch to that.
                let old_fx_guid = self.slots.eq.active_instance.map(|inst| inst.guid);
                match self.slots.toggle_fx_id(SlotRole::Eq, fx_id) {
                    Some(new_instance) => {
                        // Disable the previously active plugin if there was one
                        if let Some(old_fx_guid) = old_fx_guid {
                            msgs.push(
                                track::FXEnabled {
                                    track_guid: self.track_guid,
                                    fx_index: self
                                        .plugins
                                        .get_index_from_fx_guid(old_fx_guid)
                                        .unwrap(),
                                    enabled: false,
                                    fx_guid: self.slots.eq.active_instance.unwrap().guid,
                                }
                                .into(),
                            );
                        }
                        // Enable the owned instance we are switching to
                        msgs.push(
                            track::FXEnabled {
                                track_guid: self.track_guid,
                                fx_index: self
                                    .plugins
                                    .get_index_from_fx_guid(new_instance.guid)
                                    .unwrap(),
                                enabled: true,
                                fx_guid: self.slots.eq.active_instance.unwrap().guid,
                            }
                            .into(),
                        );
                    }
                    // If we don't have an owned instance of the requested eq_type, instantiate a new one.
                    None => {
                        if let Some(spec) = self.routing_registry.by_fx_id.get(&fx_id) {
                            msgs.push(
                                track::InstantiateFX {
                                    track_guid: self.track_guid,
                                    fx_index: 0, // TODO: determine the correct index
                                    fx_name: spec.adapter.fx_names()[0].to_string(),
                                }
                                .into(),
                            );
                        };
                    }
                }
            }
            ChannelStripMsg::DisableEq => {
                if let Some(instance) = self.slots.eq.active_instance {
                    msgs.push(
                        // track::FXDeleted {
                        //     fx_guid: instance.guid,
                        // }
                        // .into(),
                        track::FXEnabled {
                            track_guid: self.track_guid,
                            fx_index: self.plugins.get_index_from_fx_guid(instance.guid).unwrap(),
                            enabled: false,
                            fx_guid: instance.guid,
                        }
                        .into(),
                    );
                }
                // self.slots.eq.active_instance = None;
            }
            ChannelStripMsg::EnableComp1(comp_type) => {
                let fx_id = match comp_type {
                    CompType::Digital => FxId::TDRMolotok_AU,
                    CompType::Eleven76 => FxId::TDRMolotok_AU,
                    CompType::LA2A => FxId::TDRMolotok_AU,
                    CompType::Distressor => FxId::TDRMolotok_AU,
                    CompType::LA3A => FxId::TDRMolotok_AU,
                    CompType::VariMu => FxId::TDRMolotok_AU,
                };
                match self.routing_registry.by_fx_id.get(&fx_id) {
                    Some(spec) => {
                        msgs.extend(vec![
                            track::InstantiateFX {
                                track_guid: self.track_guid,
                                fx_index: 0, // TODO: determine the correct index
                                fx_name: spec.adapter.fx_names()[0].to_string(),
                            }
                            .into(),
                        ]);
                    }
                    None => {
                        println!("No spec found for TDRMolotok_AU");
                    }
                }
            }
            ChannelStripMsg::DisableComp1 => {
                if let Some(instance) = self.slots.comp1.active_instance {
                    msgs.push(
                        // track::FXDeleted {
                        //     fx_guid: instance.guid,
                        // }
                        // .into(),
                        track::FXEnabled {
                            track_guid: self.track_guid,
                            fx_index: self.plugins.get_index_from_fx_guid(instance.guid).unwrap(),
                            enabled: false,
                            fx_guid: instance.guid,
                        }
                        .into(),
                    );
                }
                // self.slots.comp1.active_instance = None;
            }
            ChannelStripMsg::EnableComp2(comp_type) => {
                let fx_id = match comp_type {
                    CompType::Digital => FxId::TDRMolotok_AU,
                    CompType::Eleven76 => FxId::TDRMolotok_AU,
                    CompType::LA2A => FxId::TDRMolotok_AU,
                    CompType::Distressor => FxId::TDRMolotok_AU,
                    CompType::LA3A => FxId::TDRMolotok_AU,
                    CompType::VariMu => FxId::TDRMolotok_AU,
                };
                if let Some(spec) = self.routing_registry.by_fx_id.get(&fx_id) {
                    msgs.extend(vec![
                        track::InstantiateFX {
                            track_guid: self.track_guid,
                            fx_index: 2, // TODO: determine the correct index
                            fx_name: spec.adapter.fx_names()[0].to_string(),
                        }
                        .into(),
                    ]);
                };
            }
            _ => {}
        };
        if let Ok(rmsg) = RoutableMsg::try_from(msg) {
            match rmsg {
                RoutableMsg::SlickEq(_) => {
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Eq));
                }
                RoutableMsg::Comp(_) => {
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Comp1));
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Comp2));
                }
                RoutableMsg::Saturation(_) => {
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Saturation));
                }
                RoutableMsg::Gain(_) => {
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Gain));
                }
                RoutableMsg::Trim(_) => {
                    msgs.extend(self.translate_slot(rmsg, SlotRole::Trim));
                }
            }
        }
        Ok(msgs)
    }
}
