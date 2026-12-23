use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Each player's life total becomes the highest life total among all players" (CR 119.5): the highest as the ability resolves; every
/// other player gains the difference, all of them in one event.
fn each_life_total_becomes_the_highest(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let totals: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, g.state().player(player).life)).collect();
    let Some(highest) = totals.iter().map(|&(_, life)| life).max() else { return Ok(()) };
    let gains: Vec<Together> = totals.into_iter().map(|(player, life)| Together::Life { player, amount: highest - life }).collect();
    g.together(&gains);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_life_total_becomes_the_highest,
        "When this creature enters, each player's life total becomes the highest life total among all players.",
    )],
    ..oracle::ARBITER_OF_KNOLLRIDGE
};
