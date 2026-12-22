use cantrip_api::*;
use cantrip_mechanics::{spectacle, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, this creature deals 1 damage to each player. Then if you have 10 or less life, put a
/// +1/+1 counter on this creature." One damage event per player still in the game (CR 120.2), dealt together in APNAP order
/// (CR 101.4); the life check is made after that damage, as the second sentence is read after the first.
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = g.state().apnap().map(|p| (item.object, Target::Player(p), 1)).collect();
    g.damage_together(&hits);
    if g.state().player(item.controller).life <= 10 {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, upkeep,
        "At the beginning of your upkeep, this creature deals 1 damage to each player. Then if you have 10 or less life, put a +1/+1 counter on this creature.")],
    ways: &[spectacle::way(mana("{1}{B}{B}"), "Spectacle {1}{B}{B}")],
    ..oracle::SPAWN_OF_MAYHEM
};
