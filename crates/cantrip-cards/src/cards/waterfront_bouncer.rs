use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}, {T}, Discard a card: Return target creature to its owner's hand." (CR 602.2, 701.9, 400.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}, {T}").and(discard_cards(1)), effects::return_first_target_to_hand, "{U}, {T}, Discard a card: Return target creature to its owner's hand.")
        .targets(&[targets::CREATURE])],
    ..oracle::WATERFRONT_BOUNCER
};
