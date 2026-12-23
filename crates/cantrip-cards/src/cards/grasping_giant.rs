use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Exile that creature until this creature leaves the battlefield" (CR 610.3): the blocker the trigger is about, if it is still
/// the object that blocked (CR 400.7). Nothing is exiled once this creature has left (CR 610.3b).
fn exile_that_creature_until_this_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(blocker) = item.subject {
        g.exile_with(&[blocker], g.linked(item), true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        exile_that_creature_until_this_leaves,
        "Whenever this creature becomes blocked by a creature, exile that creature until this creature leaves the battlefield.",
    )],
    ..oracle::GRASPING_GIANT
};
