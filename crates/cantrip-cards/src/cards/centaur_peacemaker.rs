use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Each player gains 4 life" (CR 119.3): every player at the table, as one event.
fn each_player_gains_4_life(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let gains: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: 4 }).collect();
    g.together(&gains);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_gains_4_life,
        "When this creature enters, each player gains 4 life.",
    )],
    ..oracle::CENTAUR_PEACEMAKER
};
