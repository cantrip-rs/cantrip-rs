use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The Adventure (CR 716.3, 701.9, 121.1): "You may discard a card. If you do, draw a card." Nothing is drawn unless a card was
/// actually discarded, and an empty hand is asked nothing (`may_discard_to_draw`).
pub static HAGGLE: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::may_discard_to_draw(g, item, 1)),
    ..oracle::HAGGLE
};

pub static CARD: CardDef = CardDef {
    // "{2}{R}, Discard a card: Draw a card" (CR 602.2): the discard is part of the cost, so the card is chosen as the ability
    // is activated, and the draw is the ability's effect.
    abilities: &[ability(cost("{2}{R}").and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{2}{R}, Discard a card: Draw a card.")],
    adventure: Some(&HAGGLE),
    ..oracle::MERCHANT_OF_THE_VALE
};

pub static EXTRA: &[&CardDef] = &[&HAGGLE];
