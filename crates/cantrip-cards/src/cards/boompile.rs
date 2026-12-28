use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Flip a coin. If you win the flip, destroy all nonland permanents." (CR 705.1, 701.8a). Boompile is a nonland
/// permanent too, so it is destroyed with the rest.
fn flip_coin_if_win_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        g.end_sentence();
        effects::destroy_all_permanents_not_of_type::<{ CardType::Land as u8 }>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, flip_coin_if_win_flip, "{T}: Flip a coin. If you win the flip, destroy all nonland permanents.")],
    ..oracle::BOOMPILE
};
