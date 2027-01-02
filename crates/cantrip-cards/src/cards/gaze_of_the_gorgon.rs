use cantrip_api::*;
use cantrip_mechanics::{delayed, history, regenerate, targets, triggers};
use cantrip_oracle as oracle;

/// "Regenerate target creature. At this turn's next end of combat, destroy all creatures that blocked or were blocked by it this turn."
/// (CR 701.19a, 603.7, 509.1h): the shield is made first, then the delayed ability is set up about the same target.
fn regenerate_and_set_up_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target_effect(g, item)?;
    g.end_sentence();
    delayed::about_target_at_this_turns_next_end_of_combat(g, item)
}

/// Both are asked of this turn's blocks (CR 509.1h): those it blocked, and those that blocked it, each still a creature on the
/// battlefield, whether or not it still is.
fn destroy_its_blockers_and_blocked_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&creature) = g.event_objects(item).first() else { return Ok(()) };
    let mut doomed = history::creatures_blocked_by_this_turn(g, creature);
    let blockers = history::creatures_that_blocked_this_turn(g, creature);
    let extra: Vec<ObjectId> = blockers.into_iter().filter(|b| !doomed.contains(b)).collect();
    doomed.extend(extra);
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], regenerate_and_set_up_end_of_combat),
    delayed: &[triggered(
        triggers::END_OF_COMBAT,
        destroy_its_blockers_and_blocked_creatures,
        "Regenerate target creature. At this turn's next end of combat, destroy all creatures that blocked or were blocked by it this turn.",
    )],
    ..oracle::GAZE_OF_THE_GORGON
};
