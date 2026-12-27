use cantrip_api::*;
use cantrip_mechanics::{discover, fight, history, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to another target creature. If excess damage was dealt this way,
/// discover X, where X is that excess damage." (CR 120.3, 120.10, 701.57a): the bite is judged as the spell resolves, and nothing is
/// dealt if either target is illegal (CR 608.2b). The excess is what was really dealt after prevention and replacement, all of it when
/// a part was dealt to something else instead; with none there is no discover.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(victim)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else {
        return Ok(());
    };
    let before = g.history().head() as usize;
    fight::bite(g, creature, victim);
    let excess = history::excess_dealt_by(g.history(), creature, before);
    if excess > 0 {
        discover::discover(g, item.controller, excess)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], effect),
    ..oracle::CONTEST_OF_CLAWS
};
