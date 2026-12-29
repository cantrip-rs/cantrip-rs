use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Destroy each creature that blocked or was blocked this turn" (CR 509.1g, 509.1h, 701.8a): the creatures still on the battlefield
/// that this turn's history has as a blocker or as an attacker that became blocked, in any combat of the turn, whether or not the
/// creature on the other side of the block is still there. One put onto the battlefield blocking never "blocked" (CR 509.4).
fn destroy_each_creature_that_blocked_or_was_blocked(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let in_a_block: Vec<ObjectId> = g
        .history()
        .this_turn()
        .iter()
        .filter_map(|record| match record.event {
            Event::Blocks { blocker, .. } => Some(blocker),
            Event::BecameBlocked { attacker, .. } => Some(attacker),
            _ => None,
        })
        .collect();
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|id| in_a_block.contains(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::END_OF_COMBAT,
        destroy_each_creature_that_blocked_or_was_blocked,
        "At end of combat, destroy each creature that blocked or was blocked this turn.",
    )],
    ..oracle::HEAT_STROKE
};
