use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "It deals 3 damage to each tapped creature and each player" (CR 120.3, 120.2): every tapped creature on the battlefield and
/// every player, the damage dealt together as the ability resolves (CR 608.2b). Untapped creatures take none.
fn three_to_each_tapped_creature_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).tapped).collect();
    let mut hits: Vec<(ObjectId, Target, u32)> = tapped.into_iter().map(|id| (item.object, Target::Object(id), 3)).collect();
    hits.extend(g.state().apnap().map(|p| (item.object, Target::Player(p), 3)));
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(SACRIFICE_THIS),
        three_to_each_tapped_creature_and_each_player,
        "{1}{R}, Sacrifice this enchantment: It deals 3 damage to each tapped creature and each player.",
    )],
    ..oracle::BLOCKBUSTER
};
