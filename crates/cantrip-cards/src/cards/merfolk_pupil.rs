use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::loot, "When this creature enters, draw a card, then discard a card."),
        ability(cost("{1}{U}").and(EXILE_THIS), effects::loot, "{1}{U}, Exile this card from your graveyard: Draw a card, then discard a card.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::MERFOLK_PUPIL
};
