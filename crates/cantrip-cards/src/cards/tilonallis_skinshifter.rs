use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Another target nonlegendary attacking creature" (CR 115.1, 205.4a, 506.4): an attacking creature other than the source that
/// has no legendary supertype.
fn another_nonlegendary_attacking_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANOTHER_ATTACKING_CREATURE.filter)(q, asker, t) && (targets::NONLEGENDARY_CREATURE.filter)(q, asker, t)
}

/// "It becomes a copy of another target nonlegendary attacking creature until end of turn" (CR 707.2, 611.2c): the source takes
/// the copiable values of the target as it is as this resolves (CR 608.2b); nothing if the target is no longer legal.
fn becomes_copy_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(other) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(other);
    copy::become_copies(g, item.object, &[item.object], values, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, becomes_copy_of_target, "Whenever this creature attacks, it becomes a copy of another target nonlegendary attacking creature until end of turn.")
        .targets(&[target(another_nonlegendary_attacking_creature)])],
    ..oracle::TILONALLIS_SKINSHIFTER
};
