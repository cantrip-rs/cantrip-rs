use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_per_card_in_your_graveyard, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_unless_pays_per_card_in_your_graveyard),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::COUNTERVAILING_WINDS
};
