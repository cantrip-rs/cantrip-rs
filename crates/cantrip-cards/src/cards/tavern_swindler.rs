use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life." (CR 118.1, 705.1). The life is paid as the cost.
fn flip_coin_if_win_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        g.end_sentence();
        g.gain_life(item.controller, 6);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(life(3)),
        flip_coin_if_win_flip,
        "{T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life.",
    )],
    ..oracle::TAVERN_SWINDLER
};
