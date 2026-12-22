use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{R}: Flip a coin. If you win the flip, return this creature to its owner's hand. If you lose the flip, sacrifice this
/// creature." (CR 705.1, 400.3, 701.21a).
fn flip_coin_then_bounce_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        return effects::return_this_to_hand(g, item);
    }
    g.sacrifice(item.controller, &[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        flip_coin_then_bounce_or_sacrifice,
        "{R}: Flip a coin. If you win the flip, return this creature to its owner's hand. If you lose the flip, sacrifice this creature.",
    )],
    ..oracle::VIASHINO_SANDSWIMMER
};
