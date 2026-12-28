use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step. Investigate." (CR 701.26a, 502.3, 611.2a,
/// 701.16a): the creature is tapped and held through the next untap step of whoever controls it then. The Clue is made by the
/// spell's controller; an illegal target does nothing at all (CR 608.2b), so no Clue is made.
fn tap_and_hold_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_keep_tapped(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_and_hold_and_investigate),
    ..oracle::PRESS_FOR_ANSWERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
