use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, sacrifice X creatures": X is announced though the mana cost has no {X}
    // (CR 601.2b), and the targets are counted by it.
    additional_cost: Some(measured(&pay::chosen::SACRIFICE, targets::filters::creature)),
    spell: spell(&[targets::CREATURE.counted()], effects::destroy_each_target),
    ..oracle::ELIMINATE_THE_COMPETITION
};
