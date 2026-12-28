use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains indestructible until end of turn. Investigate." (CR 611.2a, 701.16a): the creature is the
/// spell's only target; if it is no longer legal as the spell resolves, the spell does not resolve and no Clue is made (CR 608.2b).
fn protect_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_indestructible::<1, 0>(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], protect_and_investigate),
    ..oracle::SURVIVE_THE_NIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
