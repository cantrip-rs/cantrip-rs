use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this creature. If you lose the flip, sacrifice
/// this creature." (CR 705.1, 701.8a, 701.21a). With the artifact no longer a legal target
/// nothing happens, the flip included (CR 608.2b).
fn flip_coin_then_destroy_and_untap_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        if let Some(artifact) = targets::object(g, item, 0) {
            g.destroy(artifact);
        }
        g.untap(item.object);
    } else {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(TAP),
        flip_coin_then_destroy_and_untap_or_sacrifice,
        "{R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this creature. If you lose the flip, sacrifice this creature.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::GOBLIN_ARCHAEOLOGIST
};
