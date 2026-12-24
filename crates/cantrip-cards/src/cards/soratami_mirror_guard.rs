use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(Cost::return_to_hand(1, targets::filters::land)),
        effects::target_creature_cant_be_blocked_this_turn,
        "{2}, Return a land you control to its owner's hand: Target creature with power 2 or less can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_2_OR_LESS])],
    ..oracle::SORATAMI_MIRROR_GUARD
};
