use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets -4/-0 until end of turn. Investigate." (CR 611.2a, 701.16a): the creature is the spell's only target; if it
/// is no longer legal as the spell resolves, the spell does not resolve and no Clue is made (CR 608.2b).
fn shrink_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-4, 0>(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shrink_and_investigate),
    ..oracle::JACES_SCRUTINY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
