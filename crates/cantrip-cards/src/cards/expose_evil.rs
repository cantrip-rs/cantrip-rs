use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Investigate." (CR 701.26a, 701.16a): each target still legal as the spell resolves is tapped
/// together (CR 608.2b); the Clue is made if any target is still legal, and when no target was chosen, since "up to two" allows
/// none. If every target chosen is illegal the spell does not resolve.
fn tap_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], tap_and_investigate),
    ..oracle::EXPOSE_EVIL
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
