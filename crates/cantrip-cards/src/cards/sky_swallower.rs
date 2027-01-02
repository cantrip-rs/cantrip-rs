use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent gains control of all other permanents you control." (CR 611.2a, 613.1b): the
/// permanents are chosen as the ability resolves, the ones its controller controls then, leaving this creature out ("other").
/// They go to the chosen opponent indefinitely. If that opponent has left the game, or the target is no longer legal, nothing
/// changes hands (CR 608.2b).
fn opponent_gains_control_of_all_other_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let others: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object).collect();
    g.gain_control_of_all(item.object, &others, opponent, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        opponent_gains_control_of_all_other_permanents,
        "When this creature enters, target opponent gains control of all other permanents you control.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::SKY_SWALLOWER
};
