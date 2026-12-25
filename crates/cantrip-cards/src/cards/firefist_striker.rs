use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, target creature can't block this turn" (CR 509.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::first_target_cant_block_this_turn,
        "Whenever this creature and at least two other creatures attack, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FIREFIST_STRIKER
};
