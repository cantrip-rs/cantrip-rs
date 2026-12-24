use cantrip_api::*;
use cantrip_mechanics::{demonstrate, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::you_mill_then_return_a_creature_card_to_the_battlefield::<5>),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it.)")],
    ..oracle::INCARNATION_TECHNIQUE
};
