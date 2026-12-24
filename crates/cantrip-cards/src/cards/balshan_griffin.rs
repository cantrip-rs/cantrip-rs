use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{U}, Discard a card: Return this creature to its owner's hand." (CR 602.2, 701.9).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}").and(discard_cards(1)), effects::return_this_to_hand, "{1}{U}, Discard a card: Return this creature to its owner's hand.")],
    ..oracle::BALSHAN_GRIFFIN
};
