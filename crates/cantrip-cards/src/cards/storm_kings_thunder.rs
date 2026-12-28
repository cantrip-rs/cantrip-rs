use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, triggers};
use cantrip_oracle as oracle;

/// The delayed ability for the next instant or sorcery spell its controller casts this turn (CR 603.7b), carrying the X of this spell
/// (CR 107.3a) as its number of copies: none when X is zero.
fn copy_the_next_x_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::watch_for_the_next_carrying(g, item, 0, item.x);
    Ok(())
}

/// "When you next cast an instant or sorcery spell this turn, copy that spell X times. You may choose new targets for the copies" (CR
/// 603.7b, 707.10c): the delayed ability number 0 the spell sets up, which ends with the turn if no such spell is cast.
const COPY_THE_NEXT: AbilityDef = triggered(
    triggers::INSTANT_OR_SORCERY_YOU_CAST,
    copy::copy_the_cast_spell_times_carried,
    "When you next cast an instant or sorcery spell this turn, copy that spell X times. You may choose new targets for the copies.",
);

pub static CARD: CardDef = CardDef {
    spell: spell(&[], copy_the_next_x_times),
    delayed: &[COPY_THE_NEXT],
    ..oracle::STORM_KINGS_THUNDER
};
