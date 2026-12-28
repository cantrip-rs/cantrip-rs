use cantrip_api::*;
use cantrip_mechanics::{flashback, history, targets};
use cantrip_oracle as oracle;

/// "Copy target instant or sorcery spell you control. If this spell was cast from a graveyard, copy that spell twice instead. You may
/// choose new targets for the copies." (CR 707.10, 707.10c): one copy of the spell targeted, or two if this spell was cast from a
/// graveyard, each copy with its own choice of new targets. Neither copy is cast. With the target gone it does nothing
/// (CR 608.2b). Flashback {3}{R}{R} (CR 702.34a) is its cast from a graveyard.
fn copy_the_target_once_or_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let times = if history::cast_from_graveyard(g.history(), item.object).is_some() { 2 } else { 1 };
    g.copy_spell_times(spell, item.controller, true, times)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL], copy_the_target_once_or_twice),
    ways: &[flashback::way(cost("{3}{R}{R}"), "Flashback {3}{R}{R}")],
    ..oracle::INCREASING_VENGEANCE
};
