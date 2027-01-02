use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, if you control two or more Gates, gain control of target creature an opponent controls until end of
/// turn. Untap that creature. It gains haste until end of turn." (CR 603.4, 611.2a, 702.10): the intervening-if is checked on the
/// trigger and again as it resolves; the duration is until the end of this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature enters, if you control two or more Gates, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])
    .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Gate) }>)],
    ..oracle::SMELT_WARD_GATEKEEPERS
};
