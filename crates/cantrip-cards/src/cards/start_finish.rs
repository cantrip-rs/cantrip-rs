use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Warrior creature tokens with vigilance." (CR 111.1).
fn start(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WARRIOR_1_1_WHITE, 2)?;
    Ok(())
}

pub static START: CardDef = CardDef {
    spell: spell(&[], start),
    ..oracle::START
};

/// "As an additional cost to cast this spell, sacrifice a creature. Destroy target creature." (CR 118.8, 701.8a). Aftermath
/// (CR 702.127): cast only from a graveyard, then exiled.
pub static FINISH: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    additional_cost: Some(sacrifice(1, targets::filters::creature)),
    ..oracle::FINISH
};

pub static CARD: CardDef = CardDef {
    split: Some((&START, &FINISH)),
    ..oracle::START_FINISH
};

pub static EXTRA: &[&CardDef] = &[&START, &FINISH];
