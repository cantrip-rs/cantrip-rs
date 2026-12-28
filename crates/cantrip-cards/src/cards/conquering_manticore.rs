use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains
/// haste until end of turn." (CR 603.1, 613.1b, 611.2a, 702.10): the target is an opponent's creature only, chosen as the trigger
/// goes on the stack (CR 603.3d); nothing at all if no legal target is left (CR 608.2b). Flying is in the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature enters, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CONQUERING_MANTICORE
};
