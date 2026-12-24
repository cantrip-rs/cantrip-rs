use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker they control" (CR 608.2c,
/// 120.2): one damage event for each opponent of the controller and each creature or planeswalker an opponent controls, all
/// dealt together. Opponents still in the game are the ones the trigger reads as it resolves.
fn one_to_each_opponent_creature_and_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let permanents: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker)) && opponents.contains(&g.controller(id)))
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = opponents
        .iter()
        .map(|&p| Target::Player(p))
        .chain(permanents.into_iter().map(Target::Object))
        .map(|target| (item.object, target, 1))
        .collect();
    g.damage_together(&hits);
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
