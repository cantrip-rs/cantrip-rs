use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Create a Clue token." (CR 611.2a, 111.10f): the Clue is made for the spell's
/// controller, and making it is not investigating (CR 701.16a). The creature is the only target: if it is no longer legal the spell does
/// not resolve and no Clue is made (CR 608.2b).
fn pump_and_clue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    tokens::create(g, item.controller, &tokens::CLUE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_clue),
    ..oracle::SOKKAS_SWORD_TRAINING
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
