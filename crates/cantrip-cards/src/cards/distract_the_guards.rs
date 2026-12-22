use cantrip_api::*;
use cantrip_mechanics::{freerunning, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white Human Rogue creature token (CR 111.1, 111.4).
pub static HUMAN_ROGUE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Human Rogue)
};

/// "Create three 1/1 white Human Rogue creature tokens." (CR 111.1)
fn three_human_rogues(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_ROGUE, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], three_human_rogues),
    ways: &[freerunning::way(mana("{1}{W}"), "Freerunning {1}{W}")],
    ..oracle::DISTRACT_THE_GUARDS
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_ROGUE];
