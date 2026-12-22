use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+0 until end of turn, where X is its power." (CR 611.2a, 608.2h): X is the creature's power as the
/// spell resolves, and 0 if that is negative (CR 107.1b); nothing happens if the target is no longer legal (CR 608.2b).
fn onward(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.chars(creature).power.unwrap_or(0).max(0);
    cantrip_mechanics::pump(g, item.object, creature, x, 0);
    Ok(())
}

pub static ONWARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], onward),
    ..oracle::ONWARD
};

/// "Target creature gains double strike until end of turn." (CR 702.4, 611.2a). Aftermath (CR 702.127): cast only from a graveyard.
pub static VICTORY: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_gains_double_strike),
    ..oracle::VICTORY
};

pub static CARD: CardDef = CardDef {
    split: Some((&ONWARD, &VICTORY)),
    ..oracle::ONWARD_VICTORY
};

pub static EXTRA: &[&CardDef] = &[&ONWARD, &VICTORY];
