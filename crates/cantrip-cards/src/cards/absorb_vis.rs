use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Target player loses 4 life and you gain 4 life." (CR 119.3, CR 119.4)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| effects::target_player_loses_life_you_gain_life(g, item, 4)),
    // "Basic landcycling {1}{B} ({1}{B}, Discard this card: Search your library for a basic land card, reveal it, put it into
    // your hand, then shuffle.)" (CR 702.29e)
    abilities: &[typecycling::basic_landcycling(mana("{1}{B}"), "Basic landcycling {1}{B}")],
    ..oracle::ABSORB_VIS
};
