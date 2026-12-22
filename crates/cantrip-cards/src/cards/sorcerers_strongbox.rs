use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}, {T}: Flip a coin. If you win the flip, sacrifice this artifact and draw three cards." (CR 705.1, 701.21a). The
/// cards are drawn even if the artifact could not be sacrificed, having left the battlefield or changed controller (the
/// ruling of 2010-08-15).
fn flip_coin_if_win_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        g.end_sentence();
        g.sacrifice(item.controller, &[item.object]);
        effects::draw(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        flip_coin_if_win_flip,
        "{2}, {T}: Flip a coin. If you win the flip, sacrifice this artifact and draw three cards.",
    )],
    ..oracle::SORCERERS_STRONGBOX
};
