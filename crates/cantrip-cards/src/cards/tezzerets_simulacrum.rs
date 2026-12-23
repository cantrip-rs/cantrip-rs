use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

/// "{T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker, that player loses 3 life instead." (CR 119.3,
/// 608.2c): the number is read as the ability resolves - 3 if its controller controls a Tezzeret planeswalker then, else 1 - and
/// the target loses nothing if it is no longer a legal target (CR 608.2b).
fn target_opponent_loses_1_or_3_if_you_control_tezzeret(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let controls_tezzeret = statics::you_control_a::<{ lands::sub(Subtype::Tezzeret) }>(g, &g.item_asker(item, item.controller));
    g.lose_life(player, if controls_tezzeret { 3 } else { 1 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        target_opponent_loses_1_or_3_if_you_control_tezzeret,
        "{T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker, that player loses 3 life instead.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::TEZZERETS_SIMULACRUM
};
