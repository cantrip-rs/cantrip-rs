use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Draw two cards and create two Treasure tokens." (CR 121.1, 111.10a, 608.2c)
    spell: spell(&[], effects::draw_cards_and_create_treasures::<2, 2>),
    // "As an additional cost to cast this spell, discard a card" (CR 601.2b, 118.8): exactly one, paid with the other costs.
    additional_cost: Some(discard_cards(1)),
    ..oracle::UNEXPECTED_WINDFALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
