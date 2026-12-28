use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, gain control of target creature an opponent controls with power 2 or less until end of turn. Untap
/// that creature. It gains haste until end of turn." (CR 603.1, 613.1b, 611.2a, 208.1): the power is read again as the ability
/// resolves; nothing at all if the target is no longer legal (CR 608.2b). A creature you already control is not a target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature enters, gain control of target creature an opponent controls with power 2 or less until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[target(targets::creature_an_opponent_controls_with_power_at_most::<2>)])],
    ..oracle::ENTHRALLING_VICTOR
};
