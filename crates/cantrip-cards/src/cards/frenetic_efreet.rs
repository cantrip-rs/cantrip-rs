use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{0}: Flip a coin. If you win the flip, this creature phases out. If you lose the flip, sacrifice this creature." (CR 702.26,
/// 705.1). A phased-out creature is treated as though it doesn't exist until it phases in (CR 702.26b).
fn flip_coin_then_phase_out_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        g.phase_out(&[item.object]);
    } else {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{0}"),
        flip_coin_then_phase_out_or_sacrifice,
        "{0}: Flip a coin. If you win the flip, this creature phases out. If you lose the flip, sacrifice this creature.",
    )],
    ..oracle::FRENETIC_EFREET
};
