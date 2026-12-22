use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        |g, item| effects::draw(g, item, 1),
        "{1}, Sacrifice this creature: Draw a card.",
    )],
    // "Dredge 1 (If you would draw a card, you may mill one card instead. If you do, return this card from your graveyard to your
    // hand.)" (CR 702.52a)
    replacements: &[dredge::<1>()],
    ..oracle::GRAVE_SHELL_SCARAB
};
