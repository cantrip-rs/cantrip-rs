use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, each player gets a poison counter" (CR 122.1f): every player still in the game (CR 800.4a), all at
/// the same time (CR 101.4).
fn each_player_gets_a_poison_counter(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let gifts: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, 1)).collect();
    g.give_poison_together(&gifts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, each_player_gets_a_poison_counter, "When this creature enters, each player gets a poison counter.")],
    ..oracle::ICHOR_RATS
};
