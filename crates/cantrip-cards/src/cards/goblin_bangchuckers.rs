use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "{T}: Flip a coin. If you win the flip, this creature deals 2 damage to any target. If you lose the flip, this creature
/// deals 2 damage to itself." (CR 705.1, 120.3). A target gone as it resolves takes no damage (CR 608.2b).
fn flip_coin_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        damage_target(g, item, 0, 2);
    } else {
        g.damage(item.object, Target::Object(item.object), 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        flip_coin_then_damage,
        "{T}: Flip a coin. If you win the flip, this creature deals 2 damage to any target. If you lose the flip, this creature deals 2 damage to itself.",
    )
    .targets(&[targets::ANY])],
    ..oracle::GOBLIN_BANGCHUCKERS
};
