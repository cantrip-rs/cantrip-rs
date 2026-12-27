use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Target player gains 8 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| effects::target_player_gains_life(g, item, 8)),
    abilities: &[typecycling::basic_landcycling(mana("{1}{G}"), "Basic landcycling {1}{G}")],
    ..oracle::SYLVAN_BOUNTY
};
