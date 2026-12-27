use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature you control fights target creature you don't control. Create a Treasure token." (CR 701.14a, 111.10a): the
/// spell resolves while either target is legal (CR 608.2b); the Treasure is made whenever it does.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_fights_second(g, item)?;
    tokens::create_a_treasure(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], effect),
    ..oracle::PRIZEFIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
