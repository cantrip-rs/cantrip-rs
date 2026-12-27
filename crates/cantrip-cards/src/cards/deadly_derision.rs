use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::destroy_first_target_and_create_a_treasure),
    ..oracle::DEADLY_DERISION
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
