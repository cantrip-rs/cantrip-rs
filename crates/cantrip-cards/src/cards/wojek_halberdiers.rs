use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, this creature gains first strike until end of turn" (CR 702.7b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::this_gains_first_strike,
        "Whenever this creature and at least two other creatures attack, this creature gains first strike until end of turn.",
    )],
    ..oracle::WOJEK_HALBERDIERS
};
