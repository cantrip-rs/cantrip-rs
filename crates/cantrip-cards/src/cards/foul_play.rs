use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

fn destroy_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], destroy_then_investigate),
    ..oracle::FOUL_PLAY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
