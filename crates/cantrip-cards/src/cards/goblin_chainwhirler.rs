use cantrip_api::*;
use cantrip_mechanics::effects::damage_each_opponent_and_each_creature_and_planeswalker_they_control;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker they control" (CR 608.2c,
/// 120.2): all dealt together. Opponents still in the game are the ones the trigger reads as it resolves.
fn one_to_each_opponent_creature_and_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_opponent_and_each_creature_and_planeswalker_they_control(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        one_to_each_opponent_creature_and_planeswalker,
        "When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker they control.",
    )],
    ..oracle::GOBLIN_CHAINWHIRLER
};
