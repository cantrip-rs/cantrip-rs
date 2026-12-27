use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gets +2/+0 and gains haste." (CR 613.1b,
/// 611.2a, 613.4c, 702.10): the pump and the haste are one instruction. Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_pump_and_haste_until_end_of_turn::<2>),
    ..oracle::TRAITOROUS_INSTINCT
};
