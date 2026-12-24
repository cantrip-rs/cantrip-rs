use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: Return this creature to its owner's hand." (CR 602.2, 701.9, 400.3). The discard is the only cost; no
/// tap and no mana, so it can be used the turn the creature enters.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard_cards(1), effects::return_this_to_hand, "Discard a card: Return this creature to its owner's hand.")],
    ..oracle::EPHEMERON
};
