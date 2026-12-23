use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this artifact enters, draw a card."),
        ability(cost("{2}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SPARE_SUPPLIES
};
