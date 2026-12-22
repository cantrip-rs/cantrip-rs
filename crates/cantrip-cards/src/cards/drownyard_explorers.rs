use cantrip_api::*;
use cantrip_mechanics::tokens::{self, investigate};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effect, "When this creature enters, investigate.")],
    ..oracle::DROWNYARD_EXPLORERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
