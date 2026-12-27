use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_and_keep_tapped),
    abilities: &[triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)")],
    ..oracle::FROSTVEIL_AMBUSH
};
