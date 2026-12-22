use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "Adamant — When this creature enters, if at least three mana of the same color was spent to cast it, draw a card." (CR 207.2c, 603.4): an
/// intervening "if", so with less nothing triggers. The mana is read from the creature itself, which the trigger outlives (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::draw(g, item, 1),
        "Adamant \u{2014} When this creature enters, if at least three mana of the same color was spent to cast it, draw a card.",
    )
    .condition(|q, asker| spent::three_of_one_color(q, asker.source))],
    ..oracle::CLOCKWORK_SERVANT
};
