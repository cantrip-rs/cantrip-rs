use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Destroy target creature an opponent controls. That player loses 3 life" (CR 701.8a, 119.3). The player who loses the life is the
/// creature's controller as it was destroyed (CR 608.2h), read first. An illegal target does nothing (CR 608.2b).
fn destroy_and_lose_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.destroy(creature);
    g.end_sentence();
    g.lose_life(controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_and_lose_three,
        "Exterminate! \u{2014} When this creature enters, destroy target creature an opponent controls. That player loses 3 life.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::DALEK_DRONE
};
